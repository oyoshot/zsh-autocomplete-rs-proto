//! Shell-independent completion domain types.
//!
//! Normalized UTF-8 byte spans, coordinate conversions, insertion payloads,
//! and adapter-reported lexical facts shared across shell adapters.

use std::fmt;

/// Coordinate system used by a shell adapter when reporting buffer offsets and
/// receiving edit spans:
/// - `Utf8Bytes`: raw byte editors (e.g. Nushell)
/// - `UnicodeScalars`: Unicode scalar editors (e.g. Zsh `$#LBUFFER`, fish `commandline -C`, Bash)
/// - `Utf16CodeUnits`: UTF-16 editors (e.g. PowerShell `PSConsoleReadLine`)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum OffsetEncoding {
    #[default]
    Utf8Bytes,
    UnicodeScalars,
    Utf16CodeUnits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanError {
    Inverted {
        start: usize,
        end: usize,
    },
    OutOfBounds {
        offset: usize,
        limit: usize,
    },
    NotCharBoundary {
        offset: usize,
    },
    SurrogateBoundary {
        offset: usize,
    },
    CursorOutsideWord {
        cursor: usize,
        word_start: usize,
        word_end: usize,
    },
}

impl fmt::Display for SpanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inverted { start, end } => write!(f, "inverted edit span {start}..{end}"),
            Self::OutOfBounds { offset, limit } => {
                write!(f, "offset {offset} exceeds buffer limit {limit}")
            }
            Self::NotCharBoundary { offset } => {
                write!(f, "byte offset {offset} is not a UTF-8 character boundary")
            }
            Self::SurrogateBoundary { offset } => {
                write!(f, "UTF-16 offset {offset} splits a surrogate pair")
            }
            Self::CursorOutsideWord {
                cursor,
                word_start,
                word_end,
            } => write!(
                f,
                "cursor offset {cursor} is outside word span {word_start}..{word_end}"
            ),
        }
    }
}

impl std::error::Error for SpanError {}

impl OffsetEncoding {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Utf8Bytes => "utf8",
            Self::UnicodeScalars => "scalar",
            Self::Utf16CodeUnits => "utf16",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "utf8" => Some(Self::Utf8Bytes),
            "scalar" => Some(Self::UnicodeScalars),
            "utf16" => Some(Self::Utf16CodeUnits),
            _ => None,
        }
    }

    pub fn to_utf8_byte_offset(self, text: &str, offset: usize) -> Result<usize, SpanError> {
        match self {
            Self::Utf8Bytes => {
                if offset > text.len() {
                    return Err(SpanError::OutOfBounds {
                        offset,
                        limit: text.len(),
                    });
                }
                if !text.is_char_boundary(offset) {
                    return Err(SpanError::NotCharBoundary { offset });
                }
                Ok(offset)
            }
            Self::UnicodeScalars => text
                .char_indices()
                .map(|(byte_idx, _)| byte_idx)
                .chain(std::iter::once(text.len()))
                .nth(offset)
                .ok_or_else(|| SpanError::OutOfBounds {
                    offset,
                    limit: text.chars().count(),
                }),
            Self::Utf16CodeUnits => {
                if offset == 0 {
                    return Ok(0);
                }
                let mut units = 0usize;
                for (byte_idx, ch) in text.char_indices() {
                    let next_units = units + ch.len_utf16();
                    if offset < next_units {
                        return Err(SpanError::SurrogateBoundary { offset });
                    }
                    units = next_units;
                    if units == offset {
                        return Ok(byte_idx + ch.len_utf8());
                    }
                }
                Err(SpanError::OutOfBounds {
                    offset,
                    limit: units,
                })
            }
        }
    }

    pub fn from_utf8_byte_offset(self, text: &str, byte_offset: usize) -> Result<usize, SpanError> {
        if byte_offset > text.len() {
            return Err(SpanError::OutOfBounds {
                offset: byte_offset,
                limit: text.len(),
            });
        }
        if !text.is_char_boundary(byte_offset) {
            return Err(SpanError::NotCharBoundary {
                offset: byte_offset,
            });
        }
        let prefix = &text[..byte_offset];
        Ok(match self {
            Self::Utf8Bytes => byte_offset,
            Self::UnicodeScalars => prefix.chars().count(),
            Self::Utf16CodeUnits => prefix.encode_utf16().count(),
        })
    }

    pub fn normalize_span(
        self,
        text: &str,
        start: usize,
        end: usize,
    ) -> Result<EditSpan, SpanError> {
        if start > end {
            return Err(SpanError::Inverted { start, end });
        }
        let byte_start = self.to_utf8_byte_offset(text, start)?;
        let byte_end = self.to_utf8_byte_offset(text, end)?;
        Ok(EditSpan {
            start: byte_start,
            end: byte_end,
        })
    }

    pub fn denormalize_span(self, text: &str, span: EditSpan) -> Result<(usize, usize), SpanError> {
        span.validate_in(text)?;
        let start = self.from_utf8_byte_offset(text, span.start)?;
        let end = self.from_utf8_byte_offset(text, span.end)?;
        Ok((start, end))
    }

    pub fn encode_span(self, text: &str, span: EditSpan) -> Result<EncodedSpan, SpanError> {
        let (start, end) = self.denormalize_span(text, span)?;
        Ok(EncodedSpan {
            start,
            end,
            encoding: self,
        })
    }

    /// Convert a Unicode scalar offset within `text` into this encoding's units.
    pub fn from_scalar_offset(self, text: &str, scalar_offset: usize) -> Option<usize> {
        let byte_offset = Self::UnicodeScalars
            .to_utf8_byte_offset(text, scalar_offset)
            .ok()?;
        self.from_utf8_byte_offset(text, byte_offset).ok()
    }
}

#[derive(Debug)]
enum NormalizerState {
    Identity,
    Scalar(Option<Vec<usize>>),
    Utf16(Option<Vec<usize>>),
}

/// Amortizes `OffsetEncoding::normalize_span` across many candidate spans on
/// the same edit buffer: zero allocation for `Utf8Bytes`, pure-ASCII buffers,
/// or unused tables, and O(1) per span after a single lazy O(L) table build
/// for non-ASCII scalar/UTF-16 buffers.
#[derive(Debug)]
pub struct SpanNormalizer<'a> {
    text: &'a str,
    state: NormalizerState,
}

impl<'a> SpanNormalizer<'a> {
    pub fn new(text: &'a str, encoding: OffsetEncoding) -> Self {
        let state = if encoding == OffsetEncoding::Utf8Bytes || text.is_ascii() {
            NormalizerState::Identity
        } else if encoding == OffsetEncoding::UnicodeScalars {
            NormalizerState::Scalar(None)
        } else {
            NormalizerState::Utf16(None)
        };
        Self { text, state }
    }

    pub fn normalize_span(&mut self, start: usize, end: usize) -> Result<EditSpan, SpanError> {
        if start > end {
            return Err(SpanError::Inverted { start, end });
        }
        match &mut self.state {
            NormalizerState::Identity => {
                OffsetEncoding::Utf8Bytes.normalize_span(self.text, start, end)
            }
            NormalizerState::Scalar(map_opt) => {
                let map = map_opt.get_or_insert_with(|| {
                    self.text
                        .char_indices()
                        .map(|(byte_idx, _)| byte_idx)
                        .chain(std::iter::once(self.text.len()))
                        .collect()
                });
                let limit = map.len() - 1;
                let byte_start = *map.get(start).ok_or(SpanError::OutOfBounds {
                    offset: start,
                    limit,
                })?;
                let byte_end = *map
                    .get(end)
                    .ok_or(SpanError::OutOfBounds { offset: end, limit })?;
                Ok(EditSpan {
                    start: byte_start,
                    end: byte_end,
                })
            }
            NormalizerState::Utf16(map_opt) => {
                // `usize::MAX` marks the trailing half of a UTF-16 surrogate pair.
                let map = map_opt.get_or_insert_with(|| {
                    let mut out = Vec::new();
                    for (byte_idx, ch) in self.text.char_indices() {
                        out.push(byte_idx);
                        if ch.len_utf16() == 2 {
                            out.push(usize::MAX);
                        }
                    }
                    out.push(self.text.len());
                    out
                });
                let limit = map.len() - 1;
                let lookup = |offset: usize| match map.get(offset).copied() {
                    Some(usize::MAX) => Err(SpanError::SurrogateBoundary { offset }),
                    Some(byte_idx) => Ok(byte_idx),
                    None => Err(SpanError::OutOfBounds { offset, limit }),
                };
                let byte_start = lookup(start)?;
                let byte_end = lookup(end)?;
                Ok(EditSpan {
                    start: byte_start,
                    end: byte_end,
                })
            }
        }
    }
}

/// Normalized UTF-8 byte span `[start, end)` within the edit buffer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct EditSpan {
    pub start: usize,
    pub end: usize,
}

/// Edit span `[start, end)` already converted into an adapter's `encoding`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct EncodedSpan {
    pub start: usize,
    pub end: usize,
    pub encoding: OffsetEncoding,
}

impl EditSpan {
    pub fn validate_in(self, buffer: &str) -> Result<(), SpanError> {
        if self.start > self.end {
            return Err(SpanError::Inverted {
                start: self.start,
                end: self.end,
            });
        }
        if self.end > buffer.len() {
            return Err(SpanError::OutOfBounds {
                offset: self.end,
                limit: buffer.len(),
            });
        }
        if !buffer.is_char_boundary(self.start) {
            return Err(SpanError::NotCharBoundary { offset: self.start });
        }
        if !buffer.is_char_boundary(self.end) {
            return Err(SpanError::NotCharBoundary { offset: self.end });
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn slice(self, buffer: &str) -> Option<&str> {
        self.validate_in(buffer).ok()?;
        Some(&buffer[self.start..self.end])
    }
}

/// How an adapter must spell a candidate when applying it to the edit buffer.
///
/// The engine decides which text and suffix are inserted; the adapter owns
/// quoting/escaping in its shell's native syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsertionPayload {
    /// Unquoted literal text or path that the adapter must escape/quote in its
    /// shell syntax, followed by an unquoted separator/suffix (e.g. `/` or ` `).
    UnquotedLiteral { text: String, suffix: String },
    /// Text already formatted and quoted by the shell's native completer.
    PreQuotedNative { text: String },
    /// Literal text inserted verbatim with an optional cursor offset (counted
    /// in Unicode scalars from the start of the edit span, as in abbreviations).
    LiteralWithCursor {
        text: String,
        cursor_offset: Option<usize>,
    },
}

/// Normalized syntactic position of the word being completed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum CommandPosition {
    CommandWord,
    Argument,
    #[default]
    Unknown,
}

impl CommandPosition {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::CommandWord => "command",
            Self::Argument => "argument",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "command" => Some(Self::CommandWord),
            "argument" => Some(Self::Argument),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    pub fn is_command_word(self) -> bool {
        matches!(self, Self::CommandWord)
    }
}

/// Normalized quoting state of the token being completed.
/// Defaults to `Other` (fail-closed) when quoting cannot be established.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum QuoteState {
    Unquoted,
    Single,
    Double,
    #[default]
    Other,
}

impl QuoteState {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Unquoted => "unquoted",
            Self::Single => "single",
            Self::Double => "double",
            Self::Other => "other",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "unquoted" => Some(Self::Unquoted),
            "single" => Some(Self::Single),
            "double" => Some(Self::Double),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

/// Normalized path/namespace classification reported by the adapter so the
/// engine never hardcodes POSIX `/` assumptions or probes virtual drives
/// (such as PowerShell `HKLM:\` or `Env:\`) against the host OS filesystem.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TokenTopology {
    #[default]
    BareWord,
    OsPath,
    ShellVirtualNamespace,
}

impl TokenTopology {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::BareWord => "bare",
            Self::OsPath => "os_path",
            Self::ShellVirtualNamespace => "virtual_ns",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "bare" => Some(Self::BareWord),
            "os_path" => Some(Self::OsPath),
            "virtual_ns" => Some(Self::ShellVirtualNamespace),
            _ => None,
        }
    }
}

/// Whether the adapter could establish structured lexical context or must
/// delegate straight to native completion (e.g. Zsh `QIPREFIX`/`vared`,
/// Elvish non-argument contexts, or unverified syntax).
/// Defaults to `NativeOnly` (fail-closed) when context is unverified.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ContextSupport {
    Verified,
    #[default]
    NativeOnly,
}

impl ContextSupport {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::NativeOnly => "native_only",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "verified" => Some(Self::Verified),
            "native_only" => Some(Self::NativeOnly),
            _ => None,
        }
    }
}

/// Normalized lexical facts observed by the shell adapter for one completion
/// request. All spans and cursor offsets stored here are validated UTF-8 byte
/// offsets into `buffer`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalFacts {
    pub buffer: String,
    pub cursor_byte: usize,
    pub offset_encoding: OffsetEncoding,
    pub word_span: EditSpan,
    pub prefix_to_cursor: String,
    pub command_position: CommandPosition,
    pub command_context: Option<String>,
    pub quote_state: QuoteState,
    pub token_topology: TokenTopology,
    pub context_support: ContextSupport,
}

impl LexicalFacts {
    /// Construct normalized `LexicalFacts` from raw adapter coordinates in
    /// `offset_encoding`, rejecting invalid or out-of-bounds spans at the boundary.
    #[allow(clippy::too_many_arguments)]
    pub fn from_encoded(
        buffer: String,
        cursor: usize,
        offset_encoding: OffsetEncoding,
        word_start: usize,
        word_end: usize,
        command_position: CommandPosition,
        command_context: Option<String>,
        quote_state: QuoteState,
        token_topology: TokenTopology,
        context_support: ContextSupport,
    ) -> Result<Self, SpanError> {
        let cursor_byte = offset_encoding.to_utf8_byte_offset(&buffer, cursor)?;
        let word_span = offset_encoding.normalize_span(&buffer, word_start, word_end)?;
        if cursor_byte < word_span.start || cursor_byte > word_span.end {
            return Err(SpanError::CursorOutsideWord {
                cursor,
                word_start,
                word_end,
            });
        }
        let prefix_to_cursor = buffer[word_span.start..cursor_byte].to_string();
        Ok(Self {
            buffer,
            cursor_byte,
            offset_encoding,
            word_span,
            prefix_to_cursor,
            command_position,
            command_context,
            quote_state,
            token_topology,
            context_support,
        })
    }

    pub fn is_blank_before_cursor(&self) -> bool {
        self.buffer
            .get(..self.cursor_byte)
            .is_some_and(|before| before.chars().all(char::is_whitespace))
    }

    pub fn cursor_at_word_end(&self) -> bool {
        self.cursor_byte == self.word_span.end
    }
}

/// How a supplied native candidate's text should be spelled by the adapter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum PayloadSpelling {
    #[default]
    PreQuoted,
    Unquoted,
    Literal,
}

impl PayloadSpelling {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::PreQuoted => "prequoted",
            Self::Unquoted => "unquoted",
            Self::Literal => "literal",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "prequoted" => Some(Self::PreQuoted),
            "unquoted" => Some(Self::Unquoted),
            "literal" => Some(Self::Literal),
            _ => None,
        }
    }
}

/// Stage 1 dialogue trigger kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum DialogueAction {
    #[default]
    Popup,
    Tab,
}

impl DialogueAction {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Popup => "popup",
            Self::Tab => "tab",
        }
    }

    pub fn parse_wire(token: &str) -> Option<Self> {
        match token {
            "popup" => Some(Self::Popup),
            "tab" => Some(Self::Tab),
            _ => None,
        }
    }
}

/// Raw shell symbol returned when `Gather { fallback_cmd_prefix: Some(..) }`
/// is fulfilled after native completion yielded zero candidates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallbackSymbol {
    pub name: String,
    pub kind: String,
}

/// Engine instructions returned to an adapter from a dialogue request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineInstruction {
    Draw {
        tty_bytes: Vec<u8>,
        metadata: String,
    },
    Clear,
    Nothing,
    UseNative,
    Gather {
        seq: u64,
        fallback_cmd_prefix: Option<String>,
    },
    Edit {
        span: EncodedSpan,
        payload: InsertionPayload,
        chain: bool,
        execute: bool,
    },
}

macro_rules! impl_wire_from_str {
    ($($ty:ty => $label:literal),+ $(,)?) => {
        $(
            impl std::str::FromStr for $ty {
                type Err = String;

                fn from_str(s: &str) -> Result<Self, Self::Err> {
                    Self::parse_wire(s).ok_or_else(|| format!("invalid {}: {s}", $label))
                }
            }
        )+
    };
}

impl_wire_from_str!(
    OffsetEncoding => "encoding",
    CommandPosition => "command_position",
    QuoteState => "quote_state",
    TokenTopology => "token_topology",
    ContextSupport => "context_support",
    PayloadSpelling => "payload_kind",
    DialogueAction => "action",
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_encoding_converts_ascii_cjk_and_surrogate_emoji_correctly() {
        // "echo 🦀日本 "
        // bytes:  "echo " (5) + "🦀" (4 -> 9) + "日" (3 -> 12) + "本" (3 -> 15) + " " (1 -> 16)
        // scalar: 5 + 1 (6) + 1 (7) + 1 (8) + 1 (9)
        // utf16:  5 + 2 (7) + 1 (8) + 1 (9) + 1 (10)
        let buf = "echo 🦀日本 ";

        let utf8 = OffsetEncoding::Utf8Bytes
            .normalize_span(buf, 5, 15)
            .unwrap();
        let scalar = OffsetEncoding::UnicodeScalars
            .normalize_span(buf, 5, 8)
            .unwrap();
        let utf16 = OffsetEncoding::Utf16CodeUnits
            .normalize_span(buf, 5, 9)
            .unwrap();

        assert_eq!(utf8, EditSpan { start: 5, end: 15 });
        assert_eq!(scalar, utf8);
        assert_eq!(utf16, utf8);
        assert_eq!(utf8.slice(buf), Some("🦀日本"));

        assert_eq!(
            OffsetEncoding::Utf8Bytes
                .denormalize_span(buf, utf8)
                .unwrap(),
            (5, 15)
        );
        assert_eq!(
            OffsetEncoding::UnicodeScalars
                .denormalize_span(buf, utf8)
                .unwrap(),
            (5, 8)
        );
        assert_eq!(
            OffsetEncoding::Utf16CodeUnits
                .denormalize_span(buf, utf8)
                .unwrap(),
            (5, 9)
        );
        assert_eq!(
            OffsetEncoding::Utf16CodeUnits
                .encode_span(buf, utf8)
                .unwrap(),
            EncodedSpan {
                start: 5,
                end: 9,
                encoding: OffsetEncoding::Utf16CodeUnits,
            }
        );

        // from_scalar_offset converts scalar index 6 ("echo 🦀") across all encodings.
        assert_eq!(
            OffsetEncoding::Utf8Bytes.from_scalar_offset(buf, 6),
            Some(9)
        );
        assert_eq!(
            OffsetEncoding::UnicodeScalars.from_scalar_offset(buf, 6),
            Some(6)
        );
        assert_eq!(
            OffsetEncoding::Utf16CodeUnits.from_scalar_offset(buf, 6),
            Some(7)
        );
        assert_eq!(OffsetEncoding::Utf8Bytes.from_scalar_offset(buf, 99), None);
    }

    #[test]
    fn span_normalizer_matches_offset_encoding_across_valid_and_invalid_spans() {
        for buf in ["git status", "a🦀日本z"] {
            for enc in [
                OffsetEncoding::Utf8Bytes,
                OffsetEncoding::UnicodeScalars,
                OffsetEncoding::Utf16CodeUnits,
            ] {
                let mut norm = SpanNormalizer::new(buf, enc);
                for start in 0..=buf.len() + 1 {
                    for end in 0..=buf.len() + 1 {
                        assert_eq!(
                            norm.normalize_span(start, end),
                            enc.normalize_span(buf, start, end),
                            "mismatch for {buf:?} {enc:?} {start}..{end}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn offset_encoding_rejects_inverted_out_of_bounds_and_mid_character_spans() {
        let buf = "a🦀b";
        let inv = OffsetEncoding::Utf8Bytes
            .normalize_span(buf, 5, 1)
            .unwrap_err();
        assert_eq!(inv, SpanError::Inverted { start: 5, end: 1 });
        assert!(inv.to_string().contains("5..1"));

        // Byte 2 is inside 🦀 (bytes 1..5).
        let mid_utf8 = OffsetEncoding::Utf8Bytes
            .normalize_span(buf, 2, 5)
            .unwrap_err();
        assert_eq!(mid_utf8, SpanError::NotCharBoundary { offset: 2 });
        assert!(mid_utf8.to_string().contains("UTF-8"));

        // Unit 2 splits 🦀 (UTF-16 units 1..3).
        let mid_utf16 = OffsetEncoding::Utf16CodeUnits
            .normalize_span(buf, 1, 2)
            .unwrap_err();
        assert_eq!(mid_utf16, SpanError::SurrogateBoundary { offset: 2 });
        assert!(mid_utf16.to_string().contains("surrogate"));

        let oob = OffsetEncoding::UnicodeScalars
            .normalize_span(buf, 0, 4)
            .unwrap_err();
        assert_eq!(
            oob,
            SpanError::OutOfBounds {
                offset: 4,
                limit: 3
            }
        );
        assert!(oob.to_string().contains("exceeds buffer limit 3"));

        assert_eq!(
            OffsetEncoding::Utf8Bytes.from_utf8_byte_offset(buf, buf.len() + 1),
            Err(SpanError::OutOfBounds {
                offset: buf.len() + 1,
                limit: buf.len()
            })
        );
        assert_eq!(
            OffsetEncoding::Utf8Bytes.from_utf8_byte_offset(buf, 2),
            Err(SpanError::NotCharBoundary { offset: 2 })
        );
        assert_eq!(
            EditSpan { start: 2, end: 5 }.validate_in(buf),
            Err(SpanError::NotCharBoundary { offset: 2 })
        );
        assert_eq!(
            EditSpan { start: 1, end: 3 }.validate_in(buf),
            Err(SpanError::NotCharBoundary { offset: 3 })
        );
    }

    #[test]
    fn lexical_facts_rejects_cursor_outside_word_span() {
        let before = LexicalFacts::from_encoded(
            "git status".into(),
            2,
            OffsetEncoding::Utf8Bytes,
            4,
            10,
            CommandPosition::Argument,
            Some("git".into()),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap_err();
        assert_eq!(
            before,
            SpanError::CursorOutsideWord {
                cursor: 2,
                word_start: 4,
                word_end: 10
            }
        );
        assert!(before.to_string().contains("outside word span 4..10"));
    }

    #[test]
    fn offset_encoding_round_trips_for_arbitrary_valid_char_boundaries() {
        bolero::check!().with_type::<String>().for_each(|s| {
            for (byte_idx, _) in s.char_indices().chain(std::iter::once((s.len(), '\0'))) {
                for enc in [
                    OffsetEncoding::Utf8Bytes,
                    OffsetEncoding::UnicodeScalars,
                    OffsetEncoding::Utf16CodeUnits,
                ] {
                    let encoded = enc.from_utf8_byte_offset(s, byte_idx).unwrap();
                    let decoded = enc.to_utf8_byte_offset(s, encoded).unwrap();
                    assert_eq!(decoded, byte_idx);
                }
            }
        });
    }

    #[test]
    fn wire_enums_round_trip_and_fail_closed_defaults_hold() {
        assert_eq!(QuoteState::default(), QuoteState::Other);
        assert_eq!(ContextSupport::default(), ContextSupport::NativeOnly);
        assert_eq!(CommandPosition::default(), CommandPosition::Unknown);

        for (v, s) in [
            (OffsetEncoding::Utf8Bytes, "utf8"),
            (OffsetEncoding::UnicodeScalars, "scalar"),
            (OffsetEncoding::Utf16CodeUnits, "utf16"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(OffsetEncoding::parse_wire(s), Some(v));
            assert_eq!(s.parse::<OffsetEncoding>(), Ok(v));
        }
        assert_eq!(OffsetEncoding::parse_wire("unknown"), None);
        assert!("unknown".parse::<OffsetEncoding>().is_err());

        for (v, s) in [
            (CommandPosition::CommandWord, "command"),
            (CommandPosition::Argument, "argument"),
            (CommandPosition::Unknown, "unknown"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(CommandPosition::parse_wire(s), Some(v));
            assert_eq!(s.parse::<CommandPosition>(), Ok(v));
        }
        assert!(CommandPosition::CommandWord.is_command_word());
        assert!(!CommandPosition::Argument.is_command_word());
        assert_eq!(CommandPosition::parse_wire("bad"), None);
        assert!("bad".parse::<CommandPosition>().is_err());

        for (v, s) in [
            (QuoteState::Unquoted, "unquoted"),
            (QuoteState::Single, "single"),
            (QuoteState::Double, "double"),
            (QuoteState::Other, "other"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(QuoteState::parse_wire(s), Some(v));
            assert_eq!(s.parse::<QuoteState>(), Ok(v));
        }
        assert_eq!(QuoteState::parse_wire("bad"), None);
        assert!("bad".parse::<QuoteState>().is_err());

        for (v, s) in [
            (TokenTopology::BareWord, "bare"),
            (TokenTopology::OsPath, "os_path"),
            (TokenTopology::ShellVirtualNamespace, "virtual_ns"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(TokenTopology::parse_wire(s), Some(v));
            assert_eq!(s.parse::<TokenTopology>(), Ok(v));
        }
        assert_eq!(TokenTopology::parse_wire("bad"), None);
        assert!("bad".parse::<TokenTopology>().is_err());

        for (v, s) in [
            (ContextSupport::Verified, "verified"),
            (ContextSupport::NativeOnly, "native_only"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(ContextSupport::parse_wire(s), Some(v));
            assert_eq!(s.parse::<ContextSupport>(), Ok(v));
        }
        assert_eq!(ContextSupport::parse_wire("bad"), None);
        assert!("bad".parse::<ContextSupport>().is_err());

        for (v, s) in [
            (PayloadSpelling::PreQuoted, "prequoted"),
            (PayloadSpelling::Unquoted, "unquoted"),
            (PayloadSpelling::Literal, "literal"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(PayloadSpelling::parse_wire(s), Some(v));
            assert_eq!(s.parse::<PayloadSpelling>(), Ok(v));
        }
        assert_eq!(PayloadSpelling::parse_wire("bad"), None);
        assert!("bad".parse::<PayloadSpelling>().is_err());

        for (v, s) in [
            (DialogueAction::Popup, "popup"),
            (DialogueAction::Tab, "tab"),
        ] {
            assert_eq!(v.as_wire_str(), s);
            assert_eq!(DialogueAction::parse_wire(s), Some(v));
            assert_eq!(s.parse::<DialogueAction>(), Ok(v));
        }
        assert_eq!(DialogueAction::parse_wire("bad"), None);
        assert!("bad".parse::<DialogueAction>().is_err());
    }

    #[test]
    fn edit_span_validation_display_and_lexical_predicates() {
        let buf = "git status";
        assert!(EditSpan { start: 4, end: 4 }.validate_in(buf).is_ok());
        assert!(EditSpan { start: 4, end: 10 }.validate_in(buf).is_ok());
        let inv = EditSpan { start: 6, end: 4 }.validate_in(buf).unwrap_err();
        assert!(!inv.to_string().is_empty());
        assert!(EditSpan { start: 0, end: 11 }.validate_in(buf).is_err());

        let past_end = LexicalFacts::from_encoded(
            "git status".into(),
            10,
            OffsetEncoding::Utf8Bytes,
            4,
            8,
            CommandPosition::Argument,
            Some("git".into()),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap_err();
        assert_eq!(
            past_end,
            SpanError::CursorOutsideWord {
                cursor: 10,
                word_start: 4,
                word_end: 8
            }
        );

        let blank = LexicalFacts::from_encoded(
            "   ".into(),
            3,
            OffsetEncoding::Utf8Bytes,
            3,
            3,
            CommandPosition::CommandWord,
            None,
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        assert!(blank.is_blank_before_cursor());
        assert!(blank.cursor_at_word_end());

        let mid = LexicalFacts::from_encoded(
            "git status".into(),
            7,
            OffsetEncoding::Utf8Bytes,
            4,
            10,
            CommandPosition::Argument,
            Some("git".into()),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        assert!(!mid.is_blank_before_cursor());
        assert!(!mid.cursor_at_word_end());
    }
}
