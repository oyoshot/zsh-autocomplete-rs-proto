use crate::candidate::{Candidate, SourceGroup};
use crate::domain::{
    CommandPosition, ContextSupport, DialogueAction, EncodedSpan, EngineInstruction,
    FallbackSymbol, InsertionPayload, LexicalFacts, OffsetEncoding, PayloadSpelling, QuoteState,
    SpanError, SpanNormalizer, TokenTopology,
};
use crate::filesystem::{FilesystemOptions, FilesystemQuery};
use std::io::{self, BufRead, Read, Write};
use std::sync::Arc;

// Command bytes
const CMD_RENDER: u8 = 0x01;
const CMD_CLEAR: u8 = 0x02;
const CMD_PING: u8 = 0x03;
const CMD_SHUTDOWN: u8 = 0x04;
const CMD_RENDER_V2: u8 = 0x05;

// Response status bytes
const STATUS_SUCCESS: u8 = 0x00;
const STATUS_EMPTY: u8 = 0x01;
const STATUS_ERROR: u8 = 0xFF;

/// Maximum binary protocol payload size (2MB).
const MAX_PAYLOAD_SIZE: usize = 2 * 1024 * 1024;

#[derive(Debug)]
pub enum Request {
    Render {
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        candidates_tsv: Vec<u8>,
        /// Pre-select the N-th filtered candidate before rendering.
        selected: Option<u16>,
        command_position: bool,
        command_context: Option<String>,
    },
    Clear {
        popup_row: u16,
        popup_height: u16,
        cursor_row: u16,
    },
    Ping,
    Shutdown,
}

#[derive(Debug)]
pub enum Response {
    Success {
        tty_bytes: Vec<u8>,
        metadata: Option<String>,
    },
    Empty,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRenderRequest {
    pub filesystem: bool,
    pub filesystem_options: FilesystemOptions,
    pub cursor_row: u16,
    pub cursor_col: u16,
    pub term_cols: u16,
    pub term_rows: u16,
    pub selected: Option<usize>,
    pub context_key: Option<String>,
    pub snapshot: bool,
    pub popup_key: Option<String>,
    pub command_position: bool,
    pub command_context: Option<String>,
    pub candidates_present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextCompleteRequest {
    pub literal_paths: bool,
    pub filesystem: bool,
    pub filesystem_options: FilesystemOptions,
    pub cursor_row: u16,
    pub cursor_col: u16,
    pub term_cols: u16,
    pub term_rows: u16,
    pub prev_popup: Option<(u16, u16)>,
    pub command_position: bool,
    pub command_context: Option<String>,
    pub accept_single: bool,
    pub candidates_present: bool,
    pub reuse_token: Option<String>,
    pub shift_tab_sequence: Option<Vec<u8>>,
    pub context_key: Option<String>,
    pub snapshot: bool,
    pub popup_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextClearRequest {
    pub popup_row: u16,
    pub popup_height: u16,
    pub cursor_row: u16,
}

/// Stage 1 (`ask`) request header: Engine-led dialogue entry point.
/// Body consists of length-framed `Snapshot` (7 fields) + `LexicalFacts` (9 fields).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextAskRequest {
    pub session_id: String,
    pub seq: u64,
    pub session_epoch: u64,
    pub action: DialogueAction,
    pub encoding: OffsetEncoding,
    pub cursor_row: u16,
    pub cursor_col: u16,
    pub term_cols: u16,
    pub term_rows: u16,
    pub accept_single: bool,
    pub filesystem_options: FilesystemOptions,
}

/// Stage 2 (`supply`) request header after adapter finishes native completion.
/// Body consists of length-framed `post_snapshot` (7 fields) +
/// `cand_count * WIRE_CANDIDATE_FIELDS` + `fallback_count * 2` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextSupplyRequest {
    pub session_id: String,
    pub seq: u64,
    pub cand_count: usize,
    pub fallback_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextRequest {
    Render(TextRenderRequest),
    Complete(TextCompleteRequest),
    Clear(TextClearRequest),
    Ask(TextAskRequest),
    Supply(TextSupplyRequest),
    Cancel {
        session_id: String,
        seq: u64,
    },
    SessionClose {
        session_id: String,
    },
    Ping,
    ShellPing,
    Abbreviation {
        key: String,
        operation: String,
        fields: usize,
    },
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFrameHeader {
    pub popup_row: u16,
    pub popup_height: u16,
    pub cursor_row: u16,
    pub common_prefix: Option<String>,
    pub tty_len: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextCompleteResult {
    pub literal_path: Option<String>,
    pub literal_suffix: String,
    pub code: u8,
    pub text: String,
    pub chain: bool,
    pub execute: bool,
    /// The returned text came from an actual candidate, not the typed filter.
    pub selection_applied: bool,
    pub restore_text: String,
    pub cursor_offset: Option<usize>,
    /// Delegate the triggering separator to the shell insertion widget.
    pub insert_trigger: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextSessionRequest {
    Key {
        byte_count: usize,
    },
    Resize {
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
    },
}

fn write_u32(buf: &mut Vec<u8>, val: u32) {
    buf.extend_from_slice(&val.to_be_bytes());
}

fn write_u16(buf: &mut Vec<u8>, val: u16) {
    buf.extend_from_slice(&val.to_be_bytes());
}

fn read_u32(stream: &mut impl Read) -> io::Result<u32> {
    let mut buf = [0u8; 4];
    stream.read_exact(&mut buf)?;
    Ok(u32::from_be_bytes(buf))
}

fn read_u16(stream: &mut impl Read) -> io::Result<u16> {
    let mut buf = [0u8; 2];
    stream.read_exact(&mut buf)?;
    Ok(u16::from_be_bytes(buf))
}

fn trim_line_end(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}

fn parse_u16_token(token: &str) -> Option<u16> {
    token.parse().ok()
}

fn encode_hex_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut encoded, "{byte:02x}");
    }
    encoded
}

impl Request {
    pub fn serialize(&self) -> Vec<u8> {
        let mut payload = Vec::new();
        match self {
            Request::Render {
                prefix,
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                candidates_tsv,
                selected,
                command_position,
                command_context,
            } => {
                payload.push(CMD_RENDER_V2);
                let prefix_bytes = prefix.as_bytes();
                write_u16(&mut payload, prefix_bytes.len() as u16);
                payload.extend_from_slice(prefix_bytes);
                write_u16(&mut payload, *cursor_row);
                write_u16(&mut payload, *cursor_col);
                write_u16(&mut payload, *term_cols);
                write_u16(&mut payload, *term_rows);
                // Flags byte: bit 0 = has_selected
                let flags: u8 = if selected.is_some() { 0x01 } else { 0x00 }
                    | if *command_position { 0x02 } else { 0x00 };
                payload.push(flags);
                if let Some(sel) = selected {
                    write_u16(&mut payload, *sel);
                }
                let context = command_context.as_deref().unwrap_or("").as_bytes();
                write_u32(&mut payload, context.len() as u32);
                payload.extend_from_slice(context);
                payload.extend_from_slice(candidates_tsv);
            }
            Request::Clear {
                popup_row,
                popup_height,
                cursor_row,
            } => {
                payload.push(CMD_CLEAR);
                write_u16(&mut payload, *popup_row);
                write_u16(&mut payload, *popup_height);
                write_u16(&mut payload, *cursor_row);
            }
            Request::Ping => {
                payload.push(CMD_PING);
            }
            Request::Shutdown => {
                payload.push(CMD_SHUTDOWN);
            }
        }
        let mut msg = Vec::with_capacity(4 + payload.len());
        write_u32(&mut msg, payload.len() as u32);
        msg.extend_from_slice(&payload);
        msg
    }

    pub fn deserialize(stream: &mut impl Read) -> io::Result<Self> {
        let len = read_u32(stream)? as usize;
        if len > MAX_PAYLOAD_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("payload too large: {} bytes", len),
            ));
        }
        let mut buf = vec![0u8; len];
        stream.read_exact(&mut buf)?;

        if buf.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "empty request"));
        }

        let cmd = buf[0];
        let mut cursor = &buf[1..];

        match cmd {
            CMD_RENDER | CMD_RENDER_V2 => {
                let prefix_len = read_u16(&mut cursor)? as usize;
                if cursor.len() < prefix_len {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "prefix length exceeds payload",
                    ));
                }
                let (prefix_bytes, rest) = cursor.split_at(prefix_len);
                cursor = rest;
                let prefix = String::from_utf8(prefix_bytes.to_vec())
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                let cursor_row = read_u16(&mut cursor)?;
                let cursor_col = read_u16(&mut cursor)?;
                let term_cols = read_u16(&mut cursor)?;
                let term_rows = read_u16(&mut cursor)?;
                // Flags byte: bit 0 = has_selected
                if cursor.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "missing flags byte",
                    ));
                }
                let flags = cursor[0];
                cursor = &cursor[1..];
                let selected = if flags & 0x01 != 0 {
                    Some(read_u16(&mut cursor)?)
                } else {
                    None
                };
                let command_position = flags & 0x02 != 0;
                let command_context = if cmd == CMD_RENDER_V2 {
                    let context_len = read_u32(&mut cursor)? as usize;
                    if cursor.len() < context_len {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "command context length exceeds payload",
                        ));
                    }
                    let (context_bytes, rest) = cursor.split_at(context_len);
                    cursor = rest;
                    if context_bytes.is_empty() {
                        None
                    } else {
                        Some(
                            String::from_utf8(context_bytes.to_vec())
                                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
                        )
                    }
                } else {
                    None
                };
                let candidates_tsv = cursor.to_vec();
                Ok(Request::Render {
                    prefix,
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                    candidates_tsv,
                    selected,
                    command_position,
                    command_context,
                })
            }
            CMD_CLEAR => {
                let popup_row = read_u16(&mut cursor)?;
                let popup_height = read_u16(&mut cursor)?;
                let cursor_row = read_u16(&mut cursor)?;
                Ok(Request::Clear {
                    popup_row,
                    popup_height,
                    cursor_row,
                })
            }
            CMD_PING => Ok(Request::Ping),
            CMD_SHUTDOWN => Ok(Request::Shutdown),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unknown command: 0x{:02x}", cmd),
            )),
        }
    }
}

impl Response {
    pub fn serialize(&self) -> Vec<u8> {
        let mut payload = Vec::new();
        match self {
            Response::Success {
                tty_bytes,
                metadata,
            } => {
                payload.push(STATUS_SUCCESS);
                write_u32(&mut payload, tty_bytes.len() as u32);
                payload.extend_from_slice(tty_bytes);
                if let Some(meta) = metadata {
                    payload.extend_from_slice(meta.as_bytes());
                }
            }
            Response::Empty => {
                payload.push(STATUS_EMPTY);
            }
            Response::Error(msg) => {
                payload.push(STATUS_ERROR);
                payload.extend_from_slice(msg.as_bytes());
            }
        }
        let mut msg = Vec::with_capacity(4 + payload.len());
        write_u32(&mut msg, payload.len() as u32);
        msg.extend_from_slice(&payload);
        msg
    }

    pub fn deserialize(stream: &mut impl Read) -> io::Result<Self> {
        let len = read_u32(stream)? as usize;
        if len > MAX_PAYLOAD_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("payload too large: {} bytes", len),
            ));
        }
        let mut buf = vec![0u8; len];
        stream.read_exact(&mut buf)?;

        if buf.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "empty response"));
        }

        let status = buf[0];
        let data = &buf[1..];

        match status {
            STATUS_SUCCESS => {
                let mut cursor = data;
                let tty_len = read_u32(&mut cursor)? as usize;
                if cursor.len() < tty_len {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "tty_bytes length exceeds payload",
                    ));
                }
                let tty_bytes = cursor[..tty_len].to_vec();
                let rest = &cursor[tty_len..];
                let metadata = if rest.is_empty() {
                    None
                } else {
                    Some(
                        String::from_utf8(rest.to_vec())
                            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
                    )
                };
                Ok(Response::Success {
                    tty_bytes,
                    metadata,
                })
            }
            STATUS_EMPTY => Ok(Response::Empty),
            STATUS_ERROR => {
                let msg = String::from_utf8_lossy(data).to_string();
                Ok(Response::Error(msg))
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unknown status: 0x{:02x}", status),
            )),
        }
    }

    pub fn write_to(&self, stream: &mut impl Write) -> io::Result<()> {
        stream.write_all(&self.serialize())?;
        stream.flush()
    }
}

/// Shell-neutral facts supplied by a native shell adapter. No grammar tokens or
/// reserved words are interpreted by the daemon.
pub enum AbbreviationObservation<'a> {
    Reset,
    Select {
        edit_start: usize,
        applied: bool,
        head: Option<&'a str>,
        head_start: usize,
    },
    Space {
        buffer: &'a str,
        head: Option<&'a str>,
        target: Option<crate::abbreviation::CommandTarget>,
    },
    Accept {
        buffer: &'a str,
        head: Option<&'a str>,
        target: Option<crate::abbreviation::CommandTarget>,
    },
}

impl<'a> AbbreviationObservation<'a> {
    pub fn decode(operation: &str, fields: &'a [String]) -> io::Result<Self> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid abbreviation observation",
            )
        };
        let number = |s: &str| s.parse::<usize>().map_err(|_| invalid());
        let flag = |s: &str| match s {
            "0" => Ok(false),
            "1" => Ok(true),
            _ => Err(invalid()),
        };
        match (operation, fields) {
            ("reset", []) => Ok(Self::Reset),
            ("select", [start, applied, known, head, head_start]) => Ok(Self::Select {
                edit_start: number(start)?,
                applied: flag(applied)?,
                head: flag(known)?.then_some(head),
                head_start: number(head_start)?,
            }),
            ("accept" | "space", [buffer, known, head, start, end, eligible, context]) => {
                let known = flag(known)?;
                let target = if flag(eligible)? {
                    if !known {
                        return Err(invalid());
                    }
                    Some(crate::abbreviation::CommandTarget {
                        trigger: head.clone(),
                        start: number(start)?,
                        end: number(end)?,
                        command_context: context.clone(),
                    })
                } else {
                    None
                };
                Ok(if operation == "space" {
                    Self::Space {
                        buffer,
                        head: known.then_some(head),
                        target,
                    }
                } else {
                    Self::Accept {
                        buffer,
                        head: known.then_some(head),
                        target,
                    }
                })
            }
            _ => Err(invalid()),
        }
    }
}

/// Byte-length framing preserves newlines and UTF-8 in ZLE observations.
pub fn read_abbreviation_fields(
    reader: &mut impl BufRead,
    count: usize,
) -> io::Result<Vec<String>> {
    if count > 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "too many fields",
        ));
    }
    let mut fields = Vec::new();
    let mut total = 0usize;
    for _ in 0..count {
        let mut length = String::new();
        reader.read_line(&mut length)?;
        let size = length
            .trim()
            .parse::<usize>()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid field size"))?;
        total = total
            .checked_add(size)
            .filter(|n| *n <= 1_048_576)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "fields too large"))?;
        let mut bytes = vec![0; size];
        reader.read_exact(&mut bytes)?;
        let mut newline = [0];
        reader.read_exact(&mut newline)?;
        if newline != *b"\n" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing field terminator",
            ));
        }
        fields.push(
            String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
        );
    }
    Ok(fields)
}

fn filesystem_options_from_header(tokens: &[&str]) -> FilesystemOptions {
    FilesystemOptions {
        ignore_case: tokens.contains(&"filesystem_ignore_case=1"),
        ignore_parent_case: tokens.contains(&"filesystem_ignore_parent_case=1"),
        include_hidden: tokens.contains(&"filesystem_include_hidden=1"),
        absolute_insertion: tokens.contains(&"filesystem_absolute_insertion=1"),
    }
}

impl TextRequest {
    pub fn parse_header(line: &str) -> Option<Self> {
        // Dedicated verbs make older daemons reject structured bodies safely.
        // A structured body is announced by the verb, never by a token: a
        // token is ignored by a daemon that does not know it.
        let expanded;
        let (mut filesystem, mut snapshot) = (false, false);
        let line = match line.split_once(' ') {
            Some((verb, rest))
                if verb.ends_with(SNAPSHOT_VERB_SUFFIX) || verb.ends_with("-files") =>
            {
                let verb = match verb.strip_suffix(SNAPSHOT_VERB_SUFFIX) {
                    Some(verb) => {
                        snapshot = true;
                        verb
                    }
                    None => verb,
                };
                let verb = match verb.strip_suffix("-files") {
                    Some(verb) => {
                        filesystem = true;
                        verb
                    }
                    None => verb,
                };
                if !matches!(verb, "render" | "complete") {
                    return None;
                }
                expanded = format!("{verb} {rest}");
                &expanded
            }
            _ => line,
        };
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["ping", "shell"] => Some(Self::ShellPing),
            ["abbreviation", key, operation, fields] => {
                let fields = fields.parse::<usize>().ok()?;
                (fields <= 1024 && key.len() <= 128).then(|| Self::Abbreviation {
                    key: key.to_string(),
                    operation: operation.to_string(),
                    fields,
                })
            }
            [
                "render",
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                rest @ ..,
            ] => {
                let mut selected = None;
                let mut context_key = None;
                let mut popup_key = None;
                let mut command_position = false;
                let mut command_context = None;
                let mut candidates_present = false;
                for token in rest {
                    if let Some(value) = token.strip_prefix("selected=") {
                        selected = value.parse().ok();
                    } else if let Some(value) = token.strip_prefix("context_key=") {
                        context_key = Some(value.to_string());
                    } else if let Some(value) = token.strip_prefix("popup_key=") {
                        popup_key = Some(value.to_string());
                    } else if let Some(value) = token.strip_prefix("command_position=") {
                        command_position = value == "1";
                    } else if let Some(value) = token.strip_prefix("command_context_hex=") {
                        command_context =
                            decode_hex_bytes(value).and_then(|bytes| String::from_utf8(bytes).ok());
                    } else if let Some(value) = token.strip_prefix("candidates_present=") {
                        candidates_present = value == "1";
                    }
                }
                Some(Self::Render(TextRenderRequest {
                    filesystem,
                    snapshot,
                    filesystem_options: filesystem_options_from_header(rest),
                    cursor_row: parse_u16_token(cursor_row)?,
                    cursor_col: parse_u16_token(cursor_col)?,
                    term_cols: parse_u16_token(term_cols)?,
                    term_rows: parse_u16_token(term_rows)?,
                    selected,
                    context_key,
                    popup_key,
                    command_position,
                    command_context,
                    candidates_present,
                }))
            }
            [
                "complete",
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                rest @ ..,
            ] => {
                let mut prev_popup_row = None;
                let mut prev_popup_height = None;
                let mut command_position = false;
                let mut command_context = None;
                let mut accept_single = false;
                let mut candidates_present = false;
                let mut reuse_token = None;
                let mut shift_tab_sequence = None;
                let mut context_key = None;
                let mut popup_key = None;
                for token in rest {
                    if let Some(value) = token.strip_prefix("prev_popup_row=") {
                        prev_popup_row = value.parse().ok();
                    } else if let Some(value) = token.strip_prefix("prev_popup_height=") {
                        prev_popup_height = value.parse().ok();
                    } else if let Some(value) = token.strip_prefix("reuse_token=") {
                        reuse_token = Some(value.to_string());
                    } else if let Some(value) = token.strip_prefix("shift_tab_hex=") {
                        shift_tab_sequence = decode_hex_bytes(value);
                    } else if let Some(value) = token.strip_prefix("context_key=") {
                        context_key = Some(value.to_string());
                    } else if let Some(value) = token.strip_prefix("popup_key=") {
                        popup_key = Some(value.to_string());
                    } else if let Some(value) = token.strip_prefix("command_position=") {
                        command_position = value == "1";
                    } else if let Some(value) = token.strip_prefix("command_context_hex=") {
                        command_context =
                            decode_hex_bytes(value).and_then(|bytes| String::from_utf8(bytes).ok());
                    } else if let Some(value) = token.strip_prefix("accept_single=") {
                        accept_single = value == "1";
                    } else if let Some(value) = token.strip_prefix("candidates_present=") {
                        candidates_present = value == "1";
                    }
                }
                Some(Self::Complete(TextCompleteRequest {
                    literal_paths: rest.contains(&"literal_paths=1"),
                    filesystem,
                    snapshot,
                    filesystem_options: filesystem_options_from_header(rest),
                    cursor_row: parse_u16_token(cursor_row)?,
                    cursor_col: parse_u16_token(cursor_col)?,
                    term_cols: parse_u16_token(term_cols)?,
                    term_rows: parse_u16_token(term_rows)?,
                    prev_popup: prev_popup_row.zip(prev_popup_height),
                    command_position,
                    command_context,
                    accept_single,
                    candidates_present,
                    reuse_token,
                    shift_tab_sequence,
                    context_key,
                    popup_key,
                }))
            }
            ["clear", popup_row, popup_height, cursor_row] => Some(Self::Clear(TextClearRequest {
                popup_row: parse_u16_token(popup_row)?,
                popup_height: parse_u16_token(popup_height)?,
                cursor_row: parse_u16_token(cursor_row)?,
            })),
            [
                "ask",
                session_id,
                seq,
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                rest @ ..,
            ] => {
                if !is_valid_session_id(session_id) {
                    return None;
                }
                let seq = seq.parse::<u64>().ok()?;
                let mut session_epoch = 0u64;
                let mut action = DialogueAction::Popup;
                let mut encoding = OffsetEncoding::Utf8Bytes;
                let mut accept_single = false;
                for token in rest {
                    if let Some(v) = token.strip_prefix("epoch=") {
                        session_epoch = v.parse().ok()?;
                    } else if let Some(v) = token.strip_prefix("action=") {
                        action = DialogueAction::parse_wire(v)?;
                    } else if let Some(v) = token.strip_prefix("encoding=") {
                        encoding = OffsetEncoding::parse_wire(v)?;
                    } else if let Some(v) = token.strip_prefix("accept_single=") {
                        accept_single = match v {
                            "1" => true,
                            "0" => false,
                            _ => return None,
                        };
                    }
                }
                Some(Self::Ask(TextAskRequest {
                    session_id: (*session_id).to_string(),
                    seq,
                    session_epoch,
                    action,
                    encoding,
                    cursor_row: parse_u16_token(cursor_row)?,
                    cursor_col: parse_u16_token(cursor_col)?,
                    term_cols: parse_u16_token(term_cols)?,
                    term_rows: parse_u16_token(term_rows)?,
                    accept_single,
                    filesystem_options: filesystem_options_from_header(rest),
                }))
            }
            ["supply", session_id, seq, cand_count, fallback_count, ..] => {
                if !is_valid_session_id(session_id) {
                    return None;
                }
                let seq = seq.parse::<u64>().ok()?;
                let cand_count = cand_count.parse::<usize>().ok()?;
                let fallback_count = fallback_count.parse::<usize>().ok()?;
                if cand_count > MAX_SUPPLY_CANDIDATES || fallback_count > MAX_SUPPLY_CANDIDATES {
                    return None;
                }
                Some(Self::Supply(TextSupplyRequest {
                    session_id: (*session_id).to_string(),
                    seq,
                    cand_count,
                    fallback_count,
                }))
            }
            ["cancel", session_id, seq, ..] => {
                if !is_valid_session_id(session_id) {
                    return None;
                }
                Some(Self::Cancel {
                    session_id: (*session_id).to_string(),
                    seq: seq.parse().ok()?,
                })
            }
            ["session-close", session_id, ..] => {
                if !is_valid_session_id(session_id) {
                    return None;
                }
                Some(Self::SessionClose {
                    session_id: (*session_id).to_string(),
                })
            }
            ["ping"] => Some(Self::Ping),
            ["shutdown"] => Some(Self::Shutdown),
            _ => None,
        }
    }
}

impl TextSessionRequest {
    pub fn parse(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["KEY", byte_count] => Some(Self::Key {
                byte_count: byte_count.parse().ok()?,
            }),
            ["RESIZE", cursor_row, cursor_col, term_cols, term_rows] => Some(Self::Resize {
                cursor_row: parse_u16_token(cursor_row)?,
                cursor_col: parse_u16_token(cursor_col)?,
                term_cols: parse_u16_token(term_cols)?,
                term_rows: parse_u16_token(term_rows)?,
            }),
            _ => None,
        }
    }

    pub fn header_line(&self) -> String {
        match self {
            Self::Key { byte_count } => format!("KEY {byte_count}"),
            Self::Resize {
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
            } => format!("RESIZE {cursor_row} {cursor_col} {term_cols} {term_rows}"),
        }
    }
}

fn push_filesystem_option_tokens(line: &mut String, options: FilesystemOptions) {
    for (enabled, flag) in [
        (options.ignore_case, " filesystem_ignore_case=1"),
        (
            options.ignore_parent_case,
            " filesystem_ignore_parent_case=1",
        ),
        (options.include_hidden, " filesystem_include_hidden=1"),
        (
            options.absolute_insertion,
            " filesystem_absolute_insertion=1",
        ),
    ] {
        if enabled {
            line.push_str(flag);
        }
    }
}

impl TextCompleteRequest {
    pub fn header_line(&self) -> String {
        let mut line = format!(
            "{}{} {} {} {} {}",
            if self.filesystem {
                "complete-files"
            } else {
                "complete"
            },
            if self.snapshot {
                SNAPSHOT_VERB_SUFFIX
            } else {
                ""
            },
            self.cursor_row,
            self.cursor_col,
            self.term_cols,
            self.term_rows
        );
        if self.filesystem {
            push_filesystem_option_tokens(&mut line, self.filesystem_options);
        }
        if self.literal_paths {
            line.push_str(" literal_paths=1");
        }
        if let Some((row, height)) = self.prev_popup {
            line.push_str(&format!(" prev_popup_row={row} prev_popup_height={height}"));
        }
        if self.command_position {
            line.push_str(" command_position=1");
        }
        if let Some(context) = &self.command_context {
            line.push_str(&format!(
                " command_context_hex={}",
                encode_hex_bytes(context.as_bytes())
            ));
        }
        if self.accept_single {
            line.push_str(" accept_single=1");
        }
        if self.candidates_present {
            line.push_str(" candidates_present=1");
        }
        if let Some(token) = &self.reuse_token {
            line.push_str(&format!(" reuse_token={token}"));
        }
        if let Some(key) = &self.context_key {
            line.push_str(&format!(" context_key={key}"));
        }
        if let Some(key) = &self.popup_key {
            line.push_str(&format!(" popup_key={key}"));
        }
        if let Some(shift_tab_sequence) = self.shift_tab_sequence.as_deref() {
            line.push_str(&format!(
                " shift_tab_hex={}",
                encode_hex_bytes(shift_tab_sequence)
            ));
        }
        line
    }

    pub fn reuse_popup(&self) -> bool {
        self.reuse_token.is_some()
    }
}

impl TextFrameHeader {
    pub fn parse(header: &str) -> Option<Self> {
        let mut tokens = header.split_whitespace();
        if tokens.next()? != "FRAME" {
            return None;
        }

        let mut popup_row = None;
        let mut popup_height = None;
        let mut cursor_row = None;
        let mut common_prefix = None;
        let mut tty_len = None;

        for token in tokens {
            if let Some(value) = token.strip_prefix("popup_row=") {
                popup_row = value.parse().ok();
            } else if let Some(value) = token.strip_prefix("popup_height=") {
                popup_height = value.parse().ok();
            } else if let Some(value) = token.strip_prefix("cursor_row=") {
                cursor_row = value.parse().ok();
            } else if let Some(value) = token.strip_prefix("common_prefix=") {
                common_prefix = Some(value.to_string());
            } else if !token.contains('=') {
                tty_len = token.parse().ok();
            }
        }

        Some(Self {
            popup_row: popup_row?,
            popup_height: popup_height?,
            cursor_row: cursor_row?,
            common_prefix,
            tty_len: tty_len?,
        })
    }

    pub fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        write!(
            writer,
            "FRAME popup_row={} popup_height={} cursor_row={}",
            self.popup_row, self.popup_height, self.cursor_row
        )?;
        if let Some(common_prefix) = &self.common_prefix {
            write!(writer, " common_prefix={common_prefix}")?;
        }
        writeln!(writer, " {}", self.tty_len)
    }
}

/// Tells the shell which typed-ahead bytes no popup session consumed, so it
/// can queue them as input again. Writes nothing when there are none.
pub fn write_unread_input(mut writer: impl Write, unread: &[u8]) -> io::Result<()> {
    if unread.is_empty() {
        return Ok(());
    }
    writeln!(writer, "UNREAD {}", encode_hex_bytes(unread))?;
    writer.flush()
}

impl TextCompleteResult {
    /// Nothing to offer here; the shell continues with its own completion.
    pub fn no_candidates() -> Self {
        Self {
            code: 4,
            ..Self::rejected_edit()
        }
    }

    /// A rejected edit must not be retried through another completion source.
    pub fn rejected_edit() -> Self {
        Self {
            literal_path: None,
            literal_suffix: String::new(),
            code: 5,
            text: String::new(),
            chain: false,
            execute: false,
            selection_applied: false,
            restore_text: String::new(),
            cursor_offset: None,
            insert_trigger: false,
        }
    }

    pub fn write_to(&self, mut writer: impl Write) -> io::Result<()> {
        let encode_text = self.text.contains(['\r', '\n']);
        if encode_text {
            writeln!(writer, "DONE {}", self.code)?;
        } else {
            writeln!(writer, "DONE {} {}", self.code, self.text)?;
        }
        write!(
            writer,
            "APPLY chain={} execute={}",
            if self.chain { 1 } else { 0 },
            if self.execute { 1 } else { 0 },
        )?;
        if let Some(path) = &self.literal_path {
            write!(
                writer,
                " path_hex={} suffix_hex={}",
                encode_hex_bytes(path.as_bytes()),
                encode_hex_bytes(self.literal_suffix.as_bytes())
            )?;
        }
        if self.insert_trigger {
            write!(writer, " insert_trigger=1")?;
        }
        if self.selection_applied {
            write!(writer, " selection_applied=1")?;
        }
        if let Some(cursor_offset) = self.cursor_offset {
            write!(writer, " cursor_offset={cursor_offset}")?;
        }
        if encode_text {
            write!(
                writer,
                " text_hex={}",
                encode_hex_bytes(self.text.as_bytes())
            )?;
        }
        writeln!(
            writer,
            " restore_hex={}",
            encode_hex_bytes(self.restore_text.as_bytes())
        )?;
        writer.flush()
    }

    pub fn read_from(reader: &mut impl BufRead, done_header: &str) -> io::Result<Self> {
        let mut parts = done_header.splitn(3, ' ');
        if parts.next() != Some("DONE") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid DONE header: {done_header}"),
            ));
        }

        let code = parts
            .next()
            .and_then(|value| value.parse().ok())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing DONE code"))?;
        let mut text = parts.next().unwrap_or_default().to_string();

        let mut apply = String::new();
        reader.read_line(&mut apply)?;
        if !apply.ends_with('\n') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "incomplete APPLY line",
            ));
        }
        let apply = trim_line_end(&apply);

        if !apply.starts_with("APPLY ") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid APPLY line: {apply}"),
            ));
        }

        let apply_fields = apply.strip_prefix("APPLY ").unwrap_or_default();
        let (flag_fields, restore_text) =
            if let Some((prefix, value)) = apply_fields.split_once(" restore_hex=") {
                (prefix, decode_text_hex(value, "restore_hex")?)
            } else if let Some((prefix, value)) = apply_fields.split_once(" restore=") {
                (prefix, value.to_string())
            } else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing terminal restore field",
                ));
            };

        let mut literal_path = None;
        let mut literal_suffix = None;
        let mut chain = false;
        let mut execute = false;
        let mut selection_applied = false;
        let mut cursor_offset = None;
        let mut insert_trigger = false;
        for token in flag_fields.split_whitespace() {
            if let Some(value) = token.strip_prefix("path_hex=") {
                let path = decode_text_hex(value, "path_hex")?;
                if literal_path.is_some() || path.is_empty() || path.contains('\0') {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid path_hex",
                    ));
                }
                literal_path = Some(path);
            } else if let Some(value) = token.strip_prefix("suffix_hex=") {
                let suffix = decode_text_hex(value, "suffix_hex")?;
                if literal_suffix.is_some() || suffix.contains('\0') {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid suffix_hex",
                    ));
                }
                literal_suffix = Some(suffix);
            } else if let Some(value) = token.strip_prefix("chain=") {
                chain = value == "1";
            } else if let Some(value) = token.strip_prefix("execute=") {
                execute = value == "1";
            } else if let Some(value) = token.strip_prefix("selection_applied=") {
                selection_applied = value == "1";
            } else if let Some(value) = token.strip_prefix("insert_trigger=") {
                insert_trigger = value == "1";
            } else if let Some(value) = token.strip_prefix("cursor_offset=") {
                cursor_offset = value.parse().ok();
            } else if let Some(value) = token.strip_prefix("text_hex=") {
                text = decode_text_hex(value, "text_hex")?;
            }
        }

        if literal_path.is_some() != literal_suffix.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "literal path and suffix metadata must be paired",
            ));
        }
        Ok(Self {
            literal_path,
            literal_suffix: literal_suffix.unwrap_or_default(),
            code,
            text,
            chain,
            execute,
            selection_applied,
            restore_text,
            cursor_offset,
            insert_trigger,
        })
    }
}

fn decode_text_hex(hex: &str, field: &str) -> io::Result<String> {
    if hex.is_empty() {
        return Ok(String::new());
    }

    let bytes = decode_hex_bytes(hex)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("invalid {field}")))?;
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, format!("invalid {field} utf-8")))
}

pub fn write_text_ok(writer: &mut impl Write, metadata: &str, tty_len: usize) -> io::Result<()> {
    if metadata.is_empty() {
        writeln!(writer, "OK tty_len={tty_len}")
    } else {
        writeln!(writer, "OK {metadata} tty_len={tty_len}")
    }
}

pub fn decode_hex_bytes(hex: &str) -> Option<Vec<u8>> {
    decode_hex(hex.as_bytes())
}

/// Decodes on bytes so multi-byte UTF-8 input is rejected instead of being
/// sliced inside a character.
fn decode_hex(hex: &[u8]) -> Option<Vec<u8>> {
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return None;
    }

    let (pairs, _) = hex.as_chunks::<2>();
    pairs
        .iter()
        .map(|&[high, low]| Some((hex_digit(high)? << 4) | hex_digit(low)?))
        .collect()
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn socket_path() -> std::path::PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        std::path::PathBuf::from(dir).join("zacrs.sock")
    } else {
        let user = std::env::var("USER").unwrap_or_else(|_| "unknown".to_string());
        std::path::PathBuf::from(format!("/tmp/zacrs-{}.sock", user))
    }
}

/// Length-framed UTF-8 fields keep paths independent of line/TSV delimiters.
/// Marks a request whose body starts with a [`Snapshot`]. It is part of the
/// verb so that a daemon without the capability refuses the request rather
/// than reading the fields as a filter and candidates.
pub const SNAPSHOT_VERB_SUFFIX: &str = "+snapshot";

/// What the adapter observed when it made a request: which shell and editing
/// session, the lookup environment, and the text around the cursor. The engine
/// compares these; it does not interpret the shell, session or option values.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot {
    pub shell: Vec<u8>,
    pub session: Vec<u8>,
    pub cwd: Vec<u8>,
    pub home: Vec<u8>,
    pub options: Vec<u8>,
    pub before_cursor: Vec<u8>,
    pub after_cursor: Vec<u8>,
}

impl Snapshot {
    pub const FIELDS: usize = 7;
    /// A longer field is still read, so the request is served, but its
    /// snapshot names no cache entry.
    pub(crate) const MAX_KEYED_FIELD_BYTES: usize = 65536;
    /// A length beyond this is not a field the adapter sent.
    const MAX_FIELD_BYTES: usize = 1024 * 1024;

    pub fn from_fields(fields: [Vec<u8>; Self::FIELDS]) -> Self {
        let [
            shell,
            session,
            cwd,
            home,
            options,
            before_cursor,
            after_cursor,
        ] = fields;
        Self {
            shell,
            session,
            cwd,
            home,
            options,
            before_cursor,
            after_cursor,
        }
    }

    fn fields(&self) -> [&[u8]; Self::FIELDS] {
        [
            &self.shell,
            &self.session,
            &self.cwd,
            &self.home,
            &self.options,
            &self.before_cursor,
            &self.after_cursor,
        ]
    }

    /// The text after the last space before the cursor: what is typed of the
    /// word when the word starts there.
    pub fn last_word(&self) -> &[u8] {
        match self.before_cursor.iter().rposition(|&byte| byte == b' ') {
            Some(space) => &self.before_cursor[space + 1..],
            None => &self.before_cursor,
        }
    }

    /// Names the word position for the candidate cache: everything but how
    /// much of the last word is typed. There is none on the first word.
    pub fn cache_key(&self) -> Option<String> {
        let space = self.before_cursor.iter().rposition(|&byte| byte == b' ')?;
        if self.before_cursor.len() > Self::MAX_KEYED_FIELD_BYTES {
            return None;
        }
        encode_length_prefixed_key(&[
            &self.shell,
            &self.session,
            &self.cwd,
            &self.before_cursor[..=space],
            &self.after_cursor,
            &self.home,
            &self.options,
        ])
    }

    pub fn write_to(&self, mut writer: impl Write) -> io::Result<()> {
        for field in self.fields() {
            writeln!(writer, "{}", field.len())?;
            writer.write_all(field)?;
            writer.write_all(b"\n")?;
        }
        Ok(())
    }

    pub fn read_from(reader: &mut impl BufRead) -> io::Result<Self> {
        let invalid = |message| io::Error::new(io::ErrorKind::InvalidData, message);
        let mut fields: [Vec<u8>; Self::FIELDS] = Default::default();
        let mut len_buf = Vec::new();
        for field in &mut fields {
            let length = read_canonical_len_line(reader, &mut len_buf)
                .ok_or_else(|| invalid("invalid snapshot field length"))??;
            if length > Self::MAX_FIELD_BYTES {
                return Err(invalid("snapshot field too long"));
            }
            field.resize(length, 0);
            reader.read_exact(field)?;
            let mut separator = [0];
            reader.read_exact(&mut separator)?;
            if separator != *b"\n" {
                return Err(invalid("invalid snapshot field"));
            }
        }
        Ok(Self::from_fields(fields))
    }
}

/// Encode an ordered slice of raw byte fields into a collision-free cache key.
/// Returns `None` if any field exceeds `Snapshot::MAX_KEYED_FIELD_BYTES`.
pub fn encode_length_prefixed_key(fields: &[&[u8]]) -> Option<String> {
    use std::fmt::Write as _;

    if fields
        .iter()
        .any(|field| field.len() > Snapshot::MAX_KEYED_FIELD_BYTES)
    {
        return None;
    }
    let mut key = String::new();
    for field in fields {
        // Lengths keep the fields apart; one char per byte keeps any bytes,
        // valid UTF-8 or not, distinct.
        let _ = write!(key, "{}:", field.len());
        key.extend(field.iter().map(|&byte| char::from(byte)));
    }
    Some(key)
}

pub fn write_filesystem_query(mut writer: impl Write, query: &FilesystemQuery) -> io::Result<()> {
    let cwd = query
        .cwd
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "non-UTF-8 cwd"))?;
    for field in [
        cwd,
        query.path_prefix.as_str(),
        query.insertion_prefix.as_str(),
    ] {
        writeln!(writer, "{}", field.len())?;
        writer.write_all(field.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    Ok(())
}
pub fn read_filesystem_query(
    reader: &mut impl BufRead,
    options: FilesystemOptions,
) -> io::Result<FilesystemQuery> {
    let mut fields = Vec::new();
    for _ in 0..3 {
        let mut length = String::new();
        reader.read_line(&mut length)?;
        let length: usize = length.trim_end().parse().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid filesystem field length",
            )
        })?;
        if length > 65536 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "filesystem field too long",
            ));
        }
        let mut bytes = vec![0; length];
        reader.read_exact(&mut bytes)?;
        let mut separator = [0];
        reader.read_exact(&mut separator)?;
        if separator != *b"\n" || bytes.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid filesystem field",
            ));
        }
        fields.push(
            String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
        );
    }
    let insertion_prefix = fields.pop().unwrap();
    let path_prefix = fields.pop().unwrap();
    let cwd = fields.pop().unwrap().into();
    let query = FilesystemQuery {
        cwd,
        path_prefix,
        insertion_prefix,
        options,
    };
    if !query.cwd.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "relative filesystem cwd",
        ));
    }
    Ok(query)
}

pub const LEXICAL_FIELDS: usize = 9;
pub const WIRE_CANDIDATE_FIELDS: usize = 8;
pub const MAX_SUPPLY_CANDIDATES: usize = 16_384;
pub const MAX_DIALOGUE_BODY_BYTES: usize = 1_048_576;
const MAX_LENGTH_LINE_BYTES: u64 = 32;
// 2 * MAX_PAYLOAD_SIZE + 4 KiB
const MAX_DIALOGUE_REPLY_HEADER_BYTES: u64 = 4_198_400;

/// Session IDs appear as a whitespace-delimited header token, so they must be
/// non-empty, bounded, and strictly printable ASCII without whitespace or
/// control characters.
pub fn is_valid_session_id(session_id: &str) -> bool {
    !session_id.is_empty()
        && session_id.len() <= 128
        && session_id.bytes().all(|b| b.is_ascii_graphic())
}

/// Parse a canonical decimal length line (`0\n` or `[1-9][0-9]*\n`, no sign/CR/padding).
pub(crate) fn parse_canonical_len(line: &[u8]) -> Option<usize> {
    let digits = line.strip_suffix(b"\n")?;
    if digits.is_empty()
        || !digits.iter().all(u8::is_ascii_digit)
        || (digits.len() > 1 && digits[0] == b'0')
    {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

fn write_length_field(writer: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    writeln!(writer, "{}", bytes.len())?;
    writer.write_all(bytes)?;
    writer.write_all(b"\n")
}

fn read_canonical_len_line(
    reader: &mut impl BufRead,
    len_buf: &mut Vec<u8>,
) -> Option<io::Result<usize>> {
    len_buf.clear();
    if let Err(err) = reader
        .by_ref()
        .take(MAX_LENGTH_LINE_BYTES)
        .read_until(b'\n', len_buf)
    {
        return Some(Err(err));
    }
    parse_canonical_len(len_buf).map(Ok)
}

fn read_length_utf8_into<'a>(
    reader: &mut impl BufRead,
    remaining_bytes: &mut usize,
    len_buf: &mut Vec<u8>,
    field_buf: &'a mut Vec<u8>,
) -> io::Result<&'a str> {
    let invalid = |msg| io::Error::new(io::ErrorKind::InvalidData, msg);
    let len = read_canonical_len_line(reader, len_buf)
        .ok_or_else(|| invalid("invalid framed field length"))??;
    let framed_bytes = len_buf.len().saturating_add(len).saturating_add(1);
    *remaining_bytes = remaining_bytes
        .checked_sub(framed_bytes)
        .ok_or_else(|| invalid("dialogue payload too large"))?;
    field_buf.resize(len, 0);
    reader.read_exact(field_buf)?;
    let mut sep = [0u8; 1];
    reader.read_exact(&mut sep)?;
    if sep != *b"\n" {
        return Err(invalid("missing framed field terminator"));
    }
    std::str::from_utf8(field_buf).map_err(|_| invalid("invalid utf-8 in framed field"))
}

fn read_length_utf8_field(
    reader: &mut impl BufRead,
    remaining_bytes: &mut usize,
    len_buf: &mut Vec<u8>,
) -> io::Result<String> {
    let invalid = |msg| io::Error::new(io::ErrorKind::InvalidData, msg);
    let len = read_canonical_len_line(reader, len_buf)
        .ok_or_else(|| invalid("invalid framed field length"))??;
    let framed_bytes = len_buf.len().saturating_add(len).saturating_add(1);
    *remaining_bytes = remaining_bytes
        .checked_sub(framed_bytes)
        .ok_or_else(|| invalid("dialogue payload too large"))?;
    let mut bytes = vec![0u8; len];
    reader.read_exact(&mut bytes)?;
    let mut sep = [0u8; 1];
    reader.read_exact(&mut sep)?;
    if sep != *b"\n" {
        return Err(invalid("missing framed field terminator"));
    }
    String::from_utf8(bytes).map_err(|_| invalid("invalid utf-8 in framed field"))
}

impl TextAskRequest {
    pub fn header_line(&self) -> io::Result<String> {
        if !is_valid_session_id(&self.session_id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid session_id",
            ));
        }
        let mut line = format!(
            "ask {} {} {} {} {} {} action={} encoding={} epoch={}",
            self.session_id,
            self.seq,
            self.cursor_row,
            self.cursor_col,
            self.term_cols,
            self.term_rows,
            self.action.as_wire_str(),
            self.encoding.as_wire_str(),
            self.session_epoch,
        );
        if self.accept_single {
            line.push_str(" accept_single=1");
        }
        push_filesystem_option_tokens(&mut line, self.filesystem_options);
        Ok(line)
    }
}

impl TextSupplyRequest {
    pub fn header_line(&self) -> io::Result<String> {
        if !is_valid_session_id(&self.session_id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid session_id",
            ));
        }
        Ok(format!(
            "supply {} {} {} {}",
            self.session_id, self.seq, self.cand_count, self.fallback_count
        ))
    }
}

/// Write `LexicalFacts` as 9 length-framed UTF-8 fields in `lexical.offset_encoding`.
pub fn write_lexical_facts(mut writer: impl Write, lexical: &LexicalFacts) -> io::Result<()> {
    let enc = lexical.offset_encoding;
    let cursor = enc
        .from_utf8_byte_offset(&lexical.buffer, lexical.cursor_byte)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    let (word_start, word_end) = enc
        .denormalize_span(&lexical.buffer, lexical.word_span)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    let cursor_s = cursor.to_string();
    let start_s = word_start.to_string();
    let end_s = word_end.to_string();
    let cmd_ctx = lexical.command_context.as_deref().unwrap_or("");
    for field in [
        lexical.buffer.as_str(),
        cursor_s.as_str(),
        start_s.as_str(),
        end_s.as_str(),
        lexical.command_position.as_wire_str(),
        cmd_ctx,
        lexical.quote_state.as_wire_str(),
        lexical.token_topology.as_wire_str(),
        lexical.context_support.as_wire_str(),
    ] {
        write_length_field(&mut writer, field.as_bytes())?;
    }
    Ok(())
}

/// Read 9 length-framed fields and validate/normalize spans in `encoding`.
pub fn read_lexical_facts(
    reader: &mut impl BufRead,
    encoding: OffsetEncoding,
) -> io::Result<LexicalFacts> {
    let invalid = |msg| io::Error::new(io::ErrorKind::InvalidData, msg);
    let mut budget = MAX_DIALOGUE_BODY_BYTES;
    let mut len_buf = Vec::new();
    let mut scratch = Vec::new();
    let buffer = read_length_utf8_field(reader, &mut budget, &mut len_buf)?;
    let cursor: usize = read_length_utf8_into(reader, &mut budget, &mut len_buf, &mut scratch)?
        .parse()
        .map_err(|_| invalid("invalid lexical cursor"))?;
    let word_start: usize = read_length_utf8_into(reader, &mut budget, &mut len_buf, &mut scratch)?
        .parse()
        .map_err(|_| invalid("invalid lexical word_start"))?;
    let word_end: usize = read_length_utf8_into(reader, &mut budget, &mut len_buf, &mut scratch)?
        .parse()
        .map_err(|_| invalid("invalid lexical word_end"))?;
    let command_position = CommandPosition::parse_wire(read_length_utf8_into(
        reader,
        &mut budget,
        &mut len_buf,
        &mut scratch,
    )?)
    .ok_or_else(|| invalid("invalid command_position"))?;
    let cmd_ctx = read_length_utf8_field(reader, &mut budget, &mut len_buf)?;
    let command_context = (!cmd_ctx.is_empty()).then_some(cmd_ctx);
    let quote_state = QuoteState::parse_wire(read_length_utf8_into(
        reader,
        &mut budget,
        &mut len_buf,
        &mut scratch,
    )?)
    .ok_or_else(|| invalid("invalid quote_state"))?;
    let token_topology = TokenTopology::parse_wire(read_length_utf8_into(
        reader,
        &mut budget,
        &mut len_buf,
        &mut scratch,
    )?)
    .ok_or_else(|| invalid("invalid token_topology"))?;
    let context_support = ContextSupport::parse_wire(read_length_utf8_into(
        reader,
        &mut budget,
        &mut len_buf,
        &mut scratch,
    )?)
    .ok_or_else(|| invalid("invalid context_support"))?;

    LexicalFacts::from_encoded(
        buffer,
        cursor,
        encoding,
        word_start,
        word_end,
        command_position,
        command_context,
        quote_state,
        token_topology,
        context_support,
    )
    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

/// Wire representation of one structured candidate in `supply`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireCandidate {
    pub text: String,
    pub description: String,
    pub kind: String,
    pub group_index: u32,
    pub group_order: String,
    /// Optional per-candidate replacement span in the session's `OffsetEncoding`.
    pub raw_replace_span: Option<(usize, usize)>,
    pub prematched: bool,
    pub payload_kind: Option<PayloadSpelling>,
    pub suffix: String,
}

impl WireCandidate {
    /// Convert a single wire candidate using a shared `SpanNormalizer` (amortized
    /// O(1) span normalization after at most one O(L) pass over the edit buffer).
    pub fn into_candidate_with(
        self,
        normalizer: &mut SpanNormalizer<'_>,
        shared_query: &Arc<str>,
    ) -> Result<Candidate, SpanError> {
        let replace_span = match self.raw_replace_span {
            Some((s, e)) => Some(normalizer.normalize_span(s, e)?),
            None => None,
        };
        let group = SourceGroup::from_index_and_order(self.group_index, &self.group_order);
        let extras = crate::candidate::CandidateExtras {
            replace_span,
            spelling: self.payload_kind,
            explicit_suffix: (!self.suffix.is_empty()).then_some(self.suffix),
            prematched_for_query: self.prematched.then(|| Arc::clone(shared_query)),
        };
        Ok(Candidate {
            text: self.text,
            description: self.description,
            kind: self.kind,
            insert_text: None,
            cursor_offset: None,
            literal_path: None,
            source_group: group,
            extras: (!extras.is_empty()).then(|| Box::new(extras)),
        })
    }

    /// Batch-convert wire candidates into normalized domain `Candidate`s in O(L + N).
    pub fn into_candidates(
        candidates: Vec<Self>,
        lexical: &LexicalFacts,
        shared_query: &Arc<str>,
    ) -> Result<Vec<Candidate>, SpanError> {
        let mut normalizer = SpanNormalizer::new(&lexical.buffer, lexical.offset_encoding);
        let mut out = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            out.push(candidate.into_candidate_with(&mut normalizer, shared_query)?);
        }
        Ok(out)
    }
}

pub fn write_wire_candidates(
    mut writer: impl Write,
    candidates: &[WireCandidate],
) -> io::Result<()> {
    use std::fmt::Write as _;

    let mut idx = String::new();
    let mut span = String::new();
    let mut flags = String::new();
    for c in candidates {
        idx.clear();
        let _ = write!(&mut idx, "{}", c.group_index);
        span.clear();
        if let Some((s, e)) = c.raw_replace_span {
            let _ = write!(&mut span, "{s}:{e}");
        }
        flags.clear();
        if c.prematched {
            flags.push('p');
        }
        match c.payload_kind {
            Some(PayloadSpelling::Unquoted) => flags.push('u'),
            Some(PayloadSpelling::PreQuoted) => flags.push('q'),
            Some(PayloadSpelling::Literal) => flags.push('l'),
            None => {}
        }
        for field in [
            c.text.as_str(),
            c.description.as_str(),
            c.kind.as_str(),
            idx.as_str(),
            c.group_order.as_str(),
            span.as_str(),
            flags.as_str(),
            c.suffix.as_str(),
        ] {
            write_length_field(&mut writer, field.as_bytes())?;
        }
    }
    Ok(())
}

pub fn read_wire_candidates(
    reader: &mut impl BufRead,
    count: usize,
    budget: &mut usize,
) -> io::Result<Vec<WireCandidate>> {
    let invalid = |msg| io::Error::new(io::ErrorKind::InvalidData, msg);
    if count > MAX_SUPPLY_CANDIDATES {
        return Err(invalid("too many supply candidates"));
    }
    let mut out = Vec::new();
    let mut len_buf = Vec::new();
    let mut scratch = Vec::new();
    for _ in 0..count {
        let text = read_length_utf8_field(reader, budget, &mut len_buf)?;
        let description = read_length_utf8_field(reader, budget, &mut len_buf)?;
        let kind = read_length_utf8_field(reader, budget, &mut len_buf)?;
        let group_idx_str = read_length_utf8_into(reader, budget, &mut len_buf, &mut scratch)?;
        let group_index = if group_idx_str.is_empty() {
            0
        } else {
            group_idx_str
                .parse::<u32>()
                .map_err(|_| invalid("invalid candidate group_index"))?
        };
        let group_order = read_length_utf8_field(reader, budget, &mut len_buf)?;
        let span_str = read_length_utf8_into(reader, budget, &mut len_buf, &mut scratch)?;
        let raw_replace_span = if span_str.is_empty() {
            None
        } else {
            let (s, e) = span_str
                .split_once(':')
                .ok_or_else(|| invalid("invalid candidate replace_span"))?;
            let s: usize = s
                .parse()
                .map_err(|_| invalid("invalid replace_span start"))?;
            let e: usize = e.parse().map_err(|_| invalid("invalid replace_span end"))?;
            Some((s, e))
        };
        let flags = read_length_utf8_into(reader, budget, &mut len_buf, &mut scratch)?;
        let mut prematched = false;
        let mut payload_kind = None;
        for flag in flags.bytes() {
            let spelling = match flag {
                b'p' => {
                    prematched = true;
                    continue;
                }
                b'u' => PayloadSpelling::Unquoted,
                b'q' => PayloadSpelling::PreQuoted,
                b'l' => PayloadSpelling::Literal,
                _ => continue,
            };
            if payload_kind.is_some() {
                return Err(invalid("conflicting candidate payload_kind flags"));
            }
            payload_kind = Some(spelling);
        }
        let suffix = read_length_utf8_field(reader, budget, &mut len_buf)?;
        out.push(WireCandidate {
            text,
            description,
            kind,
            group_index,
            group_order,
            raw_replace_span,
            prematched,
            payload_kind,
            suffix,
        });
    }
    Ok(out)
}

pub fn write_fallback_symbols(
    mut writer: impl Write,
    symbols: &[FallbackSymbol],
) -> io::Result<()> {
    for sym in symbols {
        write_length_field(&mut writer, sym.name.as_bytes())?;
        write_length_field(&mut writer, sym.kind.as_bytes())?;
    }
    Ok(())
}

pub fn read_fallback_symbols(
    reader: &mut impl BufRead,
    count: usize,
    budget: &mut usize,
) -> io::Result<Vec<FallbackSymbol>> {
    if count > MAX_SUPPLY_CANDIDATES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "too many fallback symbols",
        ));
    }
    let mut out = Vec::new();
    let mut len_buf = Vec::new();
    for _ in 0..count {
        let name = read_length_utf8_field(reader, budget, &mut len_buf)?;
        let kind = read_length_utf8_field(reader, budget, &mut len_buf)?;
        out.push(FallbackSymbol { name, kind });
    }
    Ok(out)
}

fn format_gather_line(seq: u64, fallback_cmd_prefix: Option<&str>) -> String {
    match fallback_cmd_prefix {
        Some(prefix) => format!(
            "GATHER seq={seq} fallback_cmd_hex={}",
            encode_hex_bytes(prefix.as_bytes())
        ),
        None => format!("GATHER seq={seq}"),
    }
}

fn encode_edit_line(
    span: EncodedSpan,
    payload: &InsertionPayload,
    chain: bool,
    execute: bool,
) -> io::Result<String> {
    use std::fmt::Write as _;

    let encoded_cursor_offset = match payload {
        InsertionPayload::LiteralWithCursor {
            text,
            cursor_offset: Some(scalar),
        } => Some(
            span.encoding
                .from_scalar_offset(text, *scalar)
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "invalid EDIT cursor_offset")
                })?,
        ),
        _ => None,
    };
    let (kind, text, suffix) = match payload {
        InsertionPayload::UnquotedLiteral { text, suffix } => {
            ("unquoted", text.as_str(), suffix.as_str())
        }
        InsertionPayload::PreQuotedNative { text } => ("prequoted", text.as_str(), ""),
        InsertionPayload::LiteralWithCursor { text, .. } => ("literal", text.as_str(), ""),
    };
    let mut line = format!(
        "EDIT start={} end={} encoding={} payload={kind} chain={} execute={}",
        span.start,
        span.end,
        span.encoding.as_wire_str(),
        u8::from(chain),
        u8::from(execute),
    );
    if let Some(offset) = encoded_cursor_offset {
        let _ = write!(&mut line, " cursor_offset={offset}");
    }
    let _ = write!(
        &mut line,
        " text_hex={} suffix_hex={}",
        encode_hex_bytes(text.as_bytes()),
        encode_hex_bytes(suffix.as_bytes()),
    );
    Ok(line)
}

fn validate_single_line(text: &str, field: &str) -> io::Result<()> {
    if text.contains(['\r', '\n']) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{field} must not contain newlines"),
        ));
    }
    Ok(())
}

/// Encode one of the finite six `EngineInstruction` responses on the wire.
/// For `Edit`, `span` is already encoded in the adapter's `OffsetEncoding`, and
/// any scalar `cursor_offset` is converted into the same `OffsetEncoding`.
pub fn write_engine_instruction(
    mut writer: impl Write,
    instruction: &EngineInstruction,
) -> io::Result<()> {
    match instruction {
        EngineInstruction::Draw {
            tty_bytes,
            metadata,
        } => {
            validate_single_line(metadata, "metadata")?;
            write_text_ok(&mut writer, metadata, tty_bytes.len())?;
            writer.write_all(tty_bytes)?;
            writer.flush()
        }
        EngineInstruction::Clear => {
            writeln!(writer, "CLEAR")?;
            writer.flush()
        }
        EngineInstruction::Nothing => {
            writeln!(writer, "NOTHING")?;
            writer.flush()
        }
        EngineInstruction::UseNative => {
            writeln!(writer, "USE_NATIVE")?;
            writer.flush()
        }
        EngineInstruction::Gather {
            seq,
            fallback_cmd_prefix,
        } => {
            writeln!(
                writer,
                "{}",
                format_gather_line(*seq, fallback_cmd_prefix.as_deref())
            )?;
            writer.flush()
        }
        EngineInstruction::Edit {
            span,
            payload,
            chain,
            execute,
        } => {
            let line = encode_edit_line(*span, payload, *chain, *execute)?;
            writeln!(writer, "{line}")?;
            writer.flush()
        }
    }
}

/// Decoded wire response from an `ask` or `supply` request.
///
/// `Edit.payload` follows the domain invariant: any `LiteralWithCursor.cursor_offset`
/// is normalized to Unicode scalars and validated against `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireDialogueReply {
    Draw {
        metadata: String,
        tty_bytes: Vec<u8>,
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
    Error(String),
}

impl WireDialogueReply {
    /// Format the single-line wire/CLI representation of this reply.
    pub fn format_header_line(&self) -> io::Result<String> {
        match self {
            Self::Draw {
                metadata,
                tty_bytes,
            } => {
                validate_single_line(metadata, "metadata")?;
                if metadata.is_empty() {
                    Ok(format!("OK tty_len={}", tty_bytes.len()))
                } else {
                    Ok(format!("OK {metadata} tty_len={}", tty_bytes.len()))
                }
            }
            Self::Clear => Ok("CLEAR".to_string()),
            Self::Nothing => Ok("NOTHING".to_string()),
            Self::UseNative => Ok("USE_NATIVE".to_string()),
            Self::Gather {
                seq,
                fallback_cmd_prefix,
            } => Ok(format_gather_line(*seq, fallback_cmd_prefix.as_deref())),
            Self::Edit {
                span,
                payload,
                chain,
                execute,
            } => encode_edit_line(*span, payload, *chain, *execute),
            Self::Error(msg) => {
                validate_single_line(msg, "error message")?;
                Ok(format!("ERROR {msg}"))
            }
        }
    }
}

fn parse_wire_bool(value: &str, field: &str) -> io::Result<bool> {
    match value {
        "1" => Ok(true),
        "0" => Ok(false),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid {field} flag"),
        )),
    }
}

fn set_once<T>(slot: &mut Option<T>, value: T, field: &str) -> io::Result<()> {
    if slot.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("duplicate {field}"),
        ));
    }
    *slot = Some(value);
    Ok(())
}

pub fn read_dialogue_reply(reader: &mut impl BufRead) -> io::Result<WireDialogueReply> {
    let invalid = |msg| io::Error::new(io::ErrorKind::InvalidData, msg);
    let mut line = String::new();
    let n = reader
        .by_ref()
        .take(MAX_DIALOGUE_REPLY_HEADER_BYTES)
        .read_line(&mut line)?;
    if n == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "empty reply"));
    }
    if !line.ends_with('\n') {
        if n as u64 == MAX_DIALOGUE_REPLY_HEADER_BYTES {
            return Err(invalid("dialogue reply header too long"));
        }
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated reply line",
        ));
    }
    let header = trim_line_end(&line);
    let (verb, rest) = header.split_once(' ').unwrap_or((header, ""));
    match verb {
        "CLEAR" => Ok(WireDialogueReply::Clear),
        "NOTHING" => Ok(WireDialogueReply::Nothing),
        "USE_NATIVE" => Ok(WireDialogueReply::UseNative),
        "ERROR" => Ok(WireDialogueReply::Error(rest.to_string())),
        "OK" => {
            let mut tty_len = None;
            let mut meta_tokens = Vec::new();
            for tok in rest.split_whitespace() {
                if let Some(v) = tok.strip_prefix("tty_len=") {
                    let parsed = v
                        .parse::<usize>()
                        .map_err(|_| invalid("invalid tty_len in OK"))?;
                    set_once(&mut tty_len, parsed, "tty_len")?;
                } else {
                    meta_tokens.push(tok);
                }
            }
            let tty_len = tty_len.ok_or_else(|| invalid("missing tty_len in OK"))?;
            if tty_len > MAX_PAYLOAD_SIZE {
                return Err(invalid("tty_len too large"));
            }
            let mut tty_bytes = Vec::new();
            let read = reader
                .by_ref()
                .take(tty_len as u64)
                .read_to_end(&mut tty_bytes)?;
            if read != tty_len {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated tty payload",
                ));
            }
            Ok(WireDialogueReply::Draw {
                metadata: meta_tokens.join(" "),
                tty_bytes,
            })
        }
        "GATHER" => {
            let mut seq = None;
            let mut fallback_cmd_prefix = None;
            for tok in rest.split_whitespace() {
                if let Some(v) = tok.strip_prefix("seq=") {
                    let parsed = v.parse().map_err(|_| invalid("invalid seq in GATHER"))?;
                    set_once(&mut seq, parsed, "seq")?;
                } else if let Some(v) = tok.strip_prefix("fallback_cmd_hex=") {
                    let parsed = decode_text_hex(v, "fallback_cmd_hex")?;
                    set_once(&mut fallback_cmd_prefix, parsed, "fallback_cmd_hex")?;
                }
            }
            Ok(WireDialogueReply::Gather {
                seq: seq.ok_or_else(|| invalid("missing seq in GATHER"))?,
                fallback_cmd_prefix,
            })
        }
        "EDIT" => {
            let mut start = None;
            let mut end = None;
            let mut encoding = None;
            let mut payload_kind = None;
            let mut chain = None;
            let mut execute = None;
            let mut raw_cursor_offset = None;
            let mut text = None;
            let mut suffix = None;
            for tok in rest.split_whitespace() {
                if let Some(v) = tok.strip_prefix("start=") {
                    let parsed = v.parse().map_err(|_| invalid("invalid start in EDIT"))?;
                    set_once(&mut start, parsed, "start")?;
                } else if let Some(v) = tok.strip_prefix("end=") {
                    let parsed = v.parse().map_err(|_| invalid("invalid end in EDIT"))?;
                    set_once(&mut end, parsed, "end")?;
                } else if let Some(v) = tok.strip_prefix("encoding=") {
                    let parsed = OffsetEncoding::parse_wire(v)
                        .ok_or_else(|| invalid("invalid EDIT encoding"))?;
                    set_once(&mut encoding, parsed, "encoding")?;
                } else if let Some(v) = tok.strip_prefix("payload=") {
                    set_once(&mut payload_kind, v, "payload")?;
                } else if let Some(v) = tok.strip_prefix("chain=") {
                    set_once(&mut chain, parse_wire_bool(v, "chain")?, "chain")?;
                } else if let Some(v) = tok.strip_prefix("execute=") {
                    set_once(&mut execute, parse_wire_bool(v, "execute")?, "execute")?;
                } else if let Some(v) = tok.strip_prefix("cursor_offset=") {
                    let parsed = v
                        .parse()
                        .map_err(|_| invalid("invalid cursor_offset in EDIT"))?;
                    set_once(&mut raw_cursor_offset, parsed, "cursor_offset")?;
                } else if let Some(v) = tok.strip_prefix("text_hex=") {
                    set_once(&mut text, decode_text_hex(v, "text_hex")?, "text_hex")?;
                } else if let Some(v) = tok.strip_prefix("suffix_hex=") {
                    set_once(&mut suffix, decode_text_hex(v, "suffix_hex")?, "suffix_hex")?;
                }
            }
            let start = start.ok_or_else(|| invalid("missing start in EDIT"))?;
            let end = end.ok_or_else(|| invalid("missing end in EDIT"))?;
            if start > end {
                return Err(invalid("inverted span in EDIT"));
            }
            let text = text.ok_or_else(|| invalid("missing text_hex in EDIT"))?;
            let encoding = encoding.ok_or_else(|| invalid("missing encoding in EDIT"))?;
            let suffix = suffix.unwrap_or_default();
            let payload = match payload_kind {
                Some("unquoted") => {
                    if raw_cursor_offset.is_some() {
                        return Err(invalid("cursor_offset only valid for literal payload"));
                    }
                    InsertionPayload::UnquotedLiteral { text, suffix }
                }
                Some("prequoted") => {
                    if raw_cursor_offset.is_some() || !suffix.is_empty() {
                        return Err(invalid(
                            "prequoted payload cannot carry suffix or cursor_offset",
                        ));
                    }
                    InsertionPayload::PreQuotedNative { text }
                }
                Some("literal") => {
                    if !suffix.is_empty() {
                        return Err(invalid("literal payload cannot carry suffix"));
                    }
                    let cursor_offset = match raw_cursor_offset {
                        Some(encoded_off) => {
                            let byte_off = encoding
                                .to_utf8_byte_offset(&text, encoded_off)
                                .map_err(|_| invalid("invalid EDIT cursor_offset boundary"))?;
                            Some(
                                OffsetEncoding::UnicodeScalars
                                    .from_utf8_byte_offset(&text, byte_off)
                                    .map_err(|_| invalid("invalid EDIT cursor_offset scalar"))?,
                            )
                        }
                        None => None,
                    };
                    InsertionPayload::LiteralWithCursor {
                        text,
                        cursor_offset,
                    }
                }
                _ => return Err(invalid("invalid payload in EDIT")),
            };
            Ok(WireDialogueReply::Edit {
                span: EncodedSpan {
                    start,
                    end,
                    encoding,
                },
                payload,
                chain: chain.unwrap_or(false),
                execute: execute.unwrap_or(false),
            })
        }
        _ => Err(invalid("unknown dialogue reply")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(before_cursor: &str) -> Snapshot {
        Snapshot::from_fields(
            [
                "7",
                "3",
                "/work",
                "/home/u",
                "on:off",
                before_cursor,
                " tail",
            ]
            .map(|field| field.as_bytes().to_vec()),
        )
    }

    #[test]
    fn snapshot_fields_round_trip_whatever_bytes_they_hold() {
        let mut sent = snapshot("git add fi");
        sent.after_cursor = b"12\nEND\n \t\x0b\xff\0 \xc2\xa0".to_vec();
        sent.home = Vec::new();
        let mut frame = Vec::new();
        sent.write_to(&mut frame).unwrap();
        frame.extend_from_slice(b"rest");
        let mut reader = frame.as_slice();
        assert_eq!(Snapshot::read_from(&mut reader).unwrap(), sent);
        assert_eq!(reader, b"rest");

        // Each is a whole frame with one defect, so nothing but the defect
        // can be what the reader refuses.
        let frame = |first: &[u8]| {
            let mut bytes = first.to_vec();
            bytes.extend_from_slice(&b"0\n\n".repeat(Snapshot::FIELDS - 1));
            bytes
        };
        assert!(Snapshot::read_from(&mut frame(b"1\na\n").as_slice()).is_ok());
        for defect in [
            b"+1\na\n".as_slice(),
            b"01\na\n",
            b"1 \na\n",
            b"1\r\na\n",
            b"\na\n",
            b"x\na\n",
            b"1\na!",
            b"1048577\n",
        ] {
            assert!(
                Snapshot::read_from(&mut frame(defect).as_slice()).is_err(),
                "{defect:?}"
            );
        }
        assert!(
            Snapshot::read_from(&mut &b"1\na\n"[..]).is_err(),
            "too few fields"
        );
    }

    #[test]
    fn snapshot_cache_key_names_the_word_position_not_the_typed_word() {
        let key = snapshot("git add fi").cache_key().unwrap();
        assert_eq!(snapshot("git add file").cache_key().unwrap(), key);
        assert_eq!(snapshot("git add ").cache_key().unwrap(), key);
        assert_eq!(snapshot("git add fi").last_word(), b"fi");

        // The first word has no position to cache under.
        assert_eq!(snapshot("gi").cache_key(), None);
        assert_eq!(snapshot("gi").last_word(), b"gi");

        for other in [
            Snapshot {
                shell: b"8".to_vec(),
                ..snapshot("git add fi")
            },
            Snapshot {
                session: b"4".to_vec(),
                ..snapshot("git add fi")
            },
            Snapshot {
                cwd: b"/other".to_vec(),
                ..snapshot("git add fi")
            },
            Snapshot {
                home: b"/home/v".to_vec(),
                ..snapshot("git add fi")
            },
            Snapshot {
                options: b"off:off".to_vec(),
                ..snapshot("git add fi")
            },
            Snapshot {
                after_cursor: b"tail".to_vec(),
                ..snapshot("git add fi")
            },
            snapshot("git rm fi"),
        ] {
            assert_ne!(other.cache_key().unwrap(), key, "{other:?}");
        }
    }

    #[test]
    fn snapshot_fields_cannot_be_shifted_into_the_same_cache_key() {
        let split = |cwd: &str, before: &str| Snapshot {
            cwd: cwd.as_bytes().to_vec(),
            ..snapshot(before)
        };
        // A separator inside a value must not read as a field boundary.
        assert_ne!(
            split("/a", "9:x ").cache_key(),
            split("/a9:x", " ").cache_key()
        );
        // Bytes that are not UTF-8 stay distinct from each other.
        assert_ne!(
            split("/\u{e9}", "x ").cache_key(),
            Snapshot {
                cwd: vec![b'/', 0xe9],
                ..snapshot("x ")
            }
            .cache_key()
        );
    }

    #[test]
    fn snapshot_with_an_oversized_field_is_read_and_names_no_cache_entry() {
        let mut sent = snapshot("git add fi");
        sent.after_cursor = vec![b'x'; 70_000];
        let mut frame = Vec::new();
        sent.write_to(&mut frame).unwrap();
        let read = Snapshot::read_from(&mut frame.as_slice()).unwrap();
        assert_eq!(read, sent);
        assert_eq!(read.cache_key(), None);
    }

    #[test]
    fn snapshot_verbs_announce_the_body_and_older_parsers_refuse_them() {
        for (line, filesystem) in [
            ("render+snapshot 2 1 80 24 popup_key=7", false),
            ("render-files+snapshot 2 1 80 24 popup_key=7", true),
        ] {
            let Some(TextRequest::Render(request)) = TextRequest::parse_header(line) else {
                panic!("{line}");
            };
            assert!(request.snapshot, "{line}");
            assert_eq!(request.filesystem, filesystem, "{line}");
        }
        let Some(TextRequest::Complete(request)) =
            TextRequest::parse_header("complete-files+snapshot 2 1 80 24")
        else {
            panic!();
        };
        assert!(request.snapshot && request.filesystem);
        assert_eq!(
            TextRequest::parse_header(&request.header_line()),
            Some(TextRequest::Complete(request))
        );
        let Some(TextRequest::Render(plain)) = TextRequest::parse_header("render 2 1 80 24") else {
            panic!();
        };
        assert!(!plain.snapshot);
        // A token cannot announce a body.
        for token in [
            "render 2 1 80 24 snapshot=1",
            "render 2 1 80 24 filesystem=1",
        ] {
            let Some(TextRequest::Render(request)) = TextRequest::parse_header(token) else {
                panic!("{token}");
            };
            assert!(!request.snapshot && !request.filesystem, "{token}");
        }
        for unknown in [
            "ping+snapshot 1",
            "render+other 2 1 80 24",
            "clear-files 1 2 3",
        ] {
            assert_eq!(TextRequest::parse_header(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn filesystem_fields_preserve_delimiters_and_reject_invalid_frames() {
        let query = crate::filesystem::FilesystemQuery {
            cwd: "/tmp/with\nnewline".into(),
            path_prefix: "tab\tand\nline".into(),
            insertion_prefix: "literal\nname".into(),
            options: FilesystemOptions::default(),
        };
        let mut bytes = Vec::new();
        write_filesystem_query(&mut bytes, &query).unwrap();
        assert_eq!(
            read_filesystem_query(&mut std::io::Cursor::new(bytes), query.options).unwrap(),
            query
        );
        for invalid in [
            b"65537\n".as_slice(),
            b"bad\n",
            b"3\nabc!",
            b"1\n\xff\n",
            b"1\n\0\n",
        ] {
            assert!(
                read_filesystem_query(
                    &mut std::io::Cursor::new(invalid),
                    FilesystemOptions::default()
                )
                .is_err()
            );
        }
        assert!(matches!(
            TextRequest::parse_header("render-files 2 1 80 24"),
            Some(TextRequest::Render(TextRenderRequest {
                filesystem: true,
                ..
            }))
        ));
        assert!(matches!(
            TextRequest::parse_header("complete-files 2 1 80 24"),
            Some(TextRequest::Complete(TextCompleteRequest {
                filesystem: true,
                ..
            }))
        ));
    }

    #[test]
    fn edit_context_contract_validates_capability_and_ranges() {
        use super::AbbreviationObservation;
        let mut fields = ["gs -sb", "1", "gs", "0", "2", "1", "gs -sb"].map(str::to_owned);
        match AbbreviationObservation::decode("accept", &fields).unwrap() {
            AbbreviationObservation::Accept {
                target: Some(target),
                ..
            } => {
                assert_eq!(target.trigger, "gs");
                assert_eq!((target.start, target.end), (0, 2));
            }
            _ => panic!("missing verified target"),
        }
        assert!(AbbreviationObservation::decode("observe", &["1".into(), "gs".into()]).is_err());
        fields[1] = "0".into();
        assert!(AbbreviationObservation::decode("accept", &fields).is_err());
        fields[5] = "0".into();
        assert!(matches!(
            AbbreviationObservation::decode("accept", &fields).unwrap(),
            AbbreviationObservation::Accept {
                head: None,
                target: None,
                ..
            }
        ));
        assert!(
            AbbreviationObservation::decode(
                "select",
                &["0", "yes", "1", "gs", "0"].map(str::to_owned)
            )
            .is_err()
        );
    }

    #[test]
    fn abbreviation_fields_preserve_utf8_and_reject_bad_frames() {
        let text = "gs\n日本語 ";
        let wire = format!("{}\n{}\n0\n\n", text.len(), text);
        assert_eq!(
            super::read_abbreviation_fields(&mut std::io::Cursor::new(wire), 2).unwrap(),
            vec![text, ""]
        );
        for wire in ["1048577\n", "nope\n", "3\nxy", "1\nx!"] {
            assert!(super::read_abbreviation_fields(&mut std::io::Cursor::new(wire), 1).is_err());
        }
        assert!(super::read_abbreviation_fields(&mut std::io::Cursor::new(""), 1025).is_err());
        assert!(matches!(
            super::TextRequest::parse_header("ping shell"),
            Some(super::TextRequest::ShellPing)
        ));
        assert!(super::TextRequest::parse_header("abbreviation shell accept 1025").is_none());
    }

    #[test]
    fn render_request_roundtrip() {
        let req = Request::Render {
            prefix: "gi".to_string(),
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            candidates_tsv: b"git\tcommand\tcommand\ngrep\tcommand\tcommand\n".to_vec(),
            selected: None,
            command_position: false,
            command_context: Some("cargo test gi".to_string()),
        };
        let bytes = req.serialize();
        assert_eq!(bytes[4], CMD_RENDER_V2);
        let parsed = Request::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Request::Render {
                prefix,
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                candidates_tsv,
                selected,
                command_position,
                command_context,
            } => {
                assert_eq!(prefix, "gi");
                assert_eq!(cursor_row, 5);
                assert_eq!(cursor_col, 2);
                assert_eq!(term_cols, 80);
                assert_eq!(term_rows, 24);
                assert!(candidates_tsv.starts_with(b"git\t"));
                assert_eq!(selected, None);
                assert!(!command_position);
                assert_eq!(command_context.as_deref(), Some("cargo test gi"));
            }
            _ => panic!("expected Render"),
        }
    }

    #[test]
    fn legacy_render_request_keeps_candidate_payload_intact() {
        let mut payload = vec![CMD_RENDER];
        write_u16(&mut payload, 2);
        payload.extend_from_slice(b"gi");
        write_u16(&mut payload, 5);
        write_u16(&mut payload, 2);
        write_u16(&mut payload, 80);
        write_u16(&mut payload, 24);
        payload.push(0);
        payload.extend_from_slice(b"git\tcommand\tcommand\n");
        let mut bytes = Vec::new();
        write_u32(&mut bytes, payload.len() as u32);
        bytes.extend_from_slice(&payload);

        match Request::deserialize(&mut &bytes[..]).unwrap() {
            Request::Render {
                command_context,
                candidates_tsv,
                ..
            } => {
                assert_eq!(command_context, None);
                assert_eq!(candidates_tsv, b"git\tcommand\tcommand\n");
            }
            _ => panic!("expected Render"),
        }
    }

    #[test]
    fn render_request_with_selected_roundtrip() {
        let req = Request::Render {
            prefix: "gi".to_string(),
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            candidates_tsv: b"git\tcommand\tcommand\ngrep\tcommand\tcommand\n".to_vec(),
            selected: Some(1),
            command_position: true,
            command_context: None,
        };
        let bytes = req.serialize();
        let parsed = Request::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Request::Render {
                selected,
                candidates_tsv,
                command_position,
                command_context,
                ..
            } => {
                assert_eq!(selected, Some(1));
                assert!(command_position);
                assert_eq!(command_context, None);
                assert!(candidates_tsv.starts_with(b"git\t"));
            }
            _ => panic!("expected Render"),
        }
    }

    #[test]
    fn clear_request_roundtrip() {
        let req = Request::Clear {
            popup_row: 6,
            popup_height: 12,
            cursor_row: 5,
        };
        let bytes = req.serialize();
        let parsed = Request::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Request::Clear {
                popup_row,
                popup_height,
                cursor_row,
            } => {
                assert_eq!(popup_row, 6);
                assert_eq!(popup_height, 12);
                assert_eq!(cursor_row, 5);
            }
            _ => panic!("expected Clear"),
        }
    }

    #[test]
    fn ping_roundtrip() {
        let bytes = Request::Ping.serialize();
        let parsed = Request::deserialize(&mut &bytes[..]).unwrap();
        assert!(matches!(parsed, Request::Ping));
    }

    #[test]
    fn shutdown_roundtrip() {
        let bytes = Request::Shutdown.serialize();
        let parsed = Request::deserialize(&mut &bytes[..]).unwrap();
        assert!(matches!(parsed, Request::Shutdown));
    }

    #[test]
    fn success_response_with_metadata() {
        let resp = Response::Success {
            tty_bytes: vec![0x1b, 0x5b, 0x48],
            metadata: Some("popup_row=6 popup_height=12 cursor_row=5".to_string()),
        };
        let bytes = resp.serialize();
        let parsed = Response::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Response::Success {
                tty_bytes,
                metadata,
            } => {
                assert_eq!(tty_bytes, vec![0x1b, 0x5b, 0x48]);
                assert_eq!(
                    metadata.unwrap(),
                    "popup_row=6 popup_height=12 cursor_row=5"
                );
            }
            _ => panic!("expected Success"),
        }
    }

    #[test]
    fn success_response_without_metadata() {
        let resp = Response::Success {
            tty_bytes: vec![0x1b, 0x5b, 0x48],
            metadata: None,
        };
        let bytes = resp.serialize();
        let parsed = Response::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Response::Success {
                tty_bytes,
                metadata,
            } => {
                assert_eq!(tty_bytes, vec![0x1b, 0x5b, 0x48]);
                assert!(metadata.is_none());
            }
            _ => panic!("expected Success"),
        }
    }

    #[test]
    fn success_response_with_null_in_tty_bytes() {
        let resp = Response::Success {
            tty_bytes: vec![0x1b, 0x00, 0x5b, 0x00, 0x48],
            metadata: Some("popup_row=6".to_string()),
        };
        let bytes = resp.serialize();
        let parsed = Response::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Response::Success {
                tty_bytes,
                metadata,
            } => {
                assert_eq!(tty_bytes, vec![0x1b, 0x00, 0x5b, 0x00, 0x48]);
                assert_eq!(metadata.unwrap(), "popup_row=6");
            }
            _ => panic!("expected Success"),
        }
    }

    #[test]
    fn success_response_null_bytes_no_metadata() {
        let resp = Response::Success {
            tty_bytes: vec![0x00, 0x00, 0x00],
            metadata: None,
        };
        let bytes = resp.serialize();
        let parsed = Response::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Response::Success {
                tty_bytes,
                metadata,
            } => {
                assert_eq!(tty_bytes, vec![0x00, 0x00, 0x00]);
                assert!(metadata.is_none());
            }
            _ => panic!("expected Success"),
        }
    }

    #[test]
    fn empty_response_roundtrip() {
        let bytes = Response::Empty.serialize();
        let parsed = Response::deserialize(&mut &bytes[..]).unwrap();
        assert!(matches!(parsed, Response::Empty));
    }

    #[test]
    fn error_response_roundtrip() {
        let resp = Response::Error("something went wrong".to_string());
        let bytes = resp.serialize();
        let parsed = Response::deserialize(&mut &bytes[..]).unwrap();
        match parsed {
            Response::Error(msg) => assert_eq!(msg, "something went wrong"),
            _ => panic!("expected Error"),
        }
    }

    #[test]
    fn request_deserialize_rejects_oversized_payload() {
        let fake_len = (MAX_PAYLOAD_SIZE as u32 + 1).to_be_bytes();
        let err = Request::deserialize(&mut &fake_len[..]).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("payload too large"));
    }

    #[test]
    fn render_request_rejects_truncated_prefix_payload() {
        let mut bytes = Vec::new();
        write_u32(&mut bytes, 5);
        bytes.push(CMD_RENDER);
        write_u16(&mut bytes, 4);
        bytes.extend_from_slice(b"ab");

        let err = Request::deserialize(&mut &bytes[..]).unwrap_err();

        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("prefix length exceeds payload"));
    }

    #[test]
    fn response_deserialize_rejects_oversized_payload() {
        let fake_len = (MAX_PAYLOAD_SIZE as u32 + 1).to_be_bytes();
        let err = Response::deserialize(&mut &fake_len[..]).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("payload too large"));
    }

    type SnapshotFields = [Vec<u8>; Snapshot::FIELDS];

    /// Randomized only: the fields are heap bytes of arbitrary length.
    #[test]
    fn snapshot_fields_survive_the_frame_for_any_bytes() {
        bolero::check!()
            .with_type::<(SnapshotFields, Vec<u8>)>()
            .cloned()
            .for_each(|(fields, rest)| {
                let sent = Snapshot::from_fields(fields);
                let mut bytes = Vec::new();
                sent.write_to(&mut bytes).unwrap();
                bytes.extend_from_slice(&rest);
                let mut reader = bytes.as_slice();
                // The frame says where it ends: what follows is left unread,
                // whatever the fields and the following bytes hold.
                assert_eq!(Snapshot::read_from(&mut reader).unwrap(), sent);
                assert_eq!(reader, rest.as_slice());
            });
    }

    /// Randomized only. A frame has one spelling: whatever one byte of a
    /// well-formed frame is changed to, the reader either refuses the result
    /// or has read exactly the bytes that frame what it returns.
    #[test]
    fn snapshot_reader_accepts_only_the_bytes_that_frame_what_it_returns() {
        bolero::check!()
            .with_type::<(SnapshotFields, usize, u8)>()
            .cloned()
            .for_each(|(fields, at, byte)| {
                let mut bytes = Vec::new();
                Snapshot::from_fields(fields).write_to(&mut bytes).unwrap();
                let at = at % bytes.len();
                bytes[at] = byte;
                let mut reader = bytes.as_slice();
                if let Ok(read) = Snapshot::read_from(&mut reader) {
                    let consumed = &bytes[..bytes.len() - reader.len()];
                    let mut framed = Vec::new();
                    read.write_to(&mut framed).unwrap();
                    assert_eq!(framed, consumed);
                }
            });
    }

    /// Randomized only. Two snapshots share a cache entry exactly when they
    /// agree on everything but how much of the last word is typed. The bytes
    /// come from the few that the key's own layout uses, so that a field
    /// reading as a boundary of another would show.
    #[test]
    fn snapshot_cache_keys_are_equal_exactly_for_the_same_word_position() {
        fn squeeze(fields: SnapshotFields) -> Snapshot {
            Snapshot::from_fields(fields.map(|field| {
                field
                    .into_iter()
                    .take(3)
                    .map(|byte| b"1: a\xff\xfe"[usize::from(byte) % 6])
                    .collect()
            }))
        }
        fn position(snapshot: &Snapshot) -> Option<[&[u8]; 7]> {
            let space = snapshot.before_cursor.iter().rposition(|&b| b == b' ')?;
            Some([
                &snapshot.shell,
                &snapshot.session,
                &snapshot.cwd,
                &snapshot.home,
                &snapshot.options,
                &snapshot.before_cursor[..=space],
                &snapshot.after_cursor,
            ])
        }
        let check = |left: &Snapshot, right: &Snapshot| {
            assert_eq!(left.cache_key().is_some(), position(left).is_some());
            if let (Some(left_key), Some(right_key)) = (left.cache_key(), right.cache_key()) {
                assert_eq!(
                    left_key == right_key,
                    position(left) == position(right),
                    "{left:?} {right:?}"
                );
            }
        };
        bolero::check!()
            .with_type::<(SnapshotFields, SnapshotFields, u8, u8, u8)>()
            .cloned()
            .for_each(|(left, right, from, to, count)| {
                let (left, right) = (squeeze(left), squeeze(right));
                check(&left, &right);

                // The same position with another word typed.
                let typed = right.before_cursor.iter().filter(|&&b| b != b' ');
                let mut other = left.clone();
                let word = other.last_word().len();
                other
                    .before_cursor
                    .truncate(other.before_cursor.len() - word);
                other.before_cursor.extend(typed);
                check(&left, &other);
                assert_eq!(left.cache_key(), other.cache_key());

                // The same bytes with a boundary moved: the end of one field
                // becomes the start of another.
                let mut fields = left.fields().map(<[u8]>::to_vec);
                let (from, to) = (
                    usize::from(from) % Snapshot::FIELDS,
                    usize::from(to) % Snapshot::FIELDS,
                );
                let keep = fields[from].len().saturating_sub(usize::from(count) % 4);
                let moved = fields[from].split_off(keep);
                fields[to].splice(0..0, moved);
                check(&left, &Snapshot::from_fields(fields));
            });
    }

    /// Randomized only: the fields are heap strings of arbitrary length.
    #[test]
    fn filesystem_query_fields_survive_the_frame_for_any_text() {
        bolero::check!()
            .with_type::<(String, String, String)>()
            .for_each(|(cwd, path_prefix, insertion_prefix)| {
                let query = FilesystemQuery {
                    cwd: format!("/{cwd}").into(),
                    path_prefix: path_prefix.clone(),
                    insertion_prefix: insertion_prefix.clone(),
                    options: FilesystemOptions::default(),
                };
                let mut bytes = Vec::new();
                write_filesystem_query(&mut bytes, &query).unwrap();
                let mut reader = bytes.as_slice();
                let decoded = read_filesystem_query(&mut reader, query.options);

                // NUL cannot occur in a path, so the reader refuses the frame.
                let has_nul = [cwd, path_prefix, insertion_prefix]
                    .iter()
                    .any(|field| field.contains('\0'));
                if has_nul {
                    assert!(decoded.is_err());
                } else {
                    assert_eq!(decoded.unwrap(), query);
                    assert!(reader.is_empty());
                }
            });
    }

    /// Randomized only. Frames are well formed; their contents are arbitrary.
    #[test]
    fn filesystem_query_reader_accepts_exactly_absolute_nul_free_utf8_fields() {
        bolero::check!()
            .with_type::<[Vec<u8>; 3]>()
            .for_each(|fields| {
                let mut frame = Vec::new();
                for field in fields {
                    frame.extend_from_slice(format!("{}\n", field.len()).as_bytes());
                    frame.extend_from_slice(field);
                    frame.push(b'\n');
                }
                let decoded =
                    read_filesystem_query(&mut frame.as_slice(), FilesystemOptions::default());

                let text: Option<Vec<&str>> = fields
                    .iter()
                    .map(|field| std::str::from_utf8(field).ok())
                    .collect();
                let expected = text.filter(|text| {
                    text.iter().all(|field| !field.contains('\0'))
                        && std::path::Path::new(text[0]).is_absolute()
                });
                match expected {
                    Some(text) => {
                        let query = decoded.unwrap();
                        assert_eq!(query.cwd, std::path::Path::new(text[0]));
                        assert_eq!(query.path_prefix, text[1]);
                        assert_eq!(query.insertion_prefix, text[2]);
                    }
                    None => assert!(decoded.is_err()),
                }
            });
    }

    #[test]
    fn decode_hex_bytes_parses_escape_sequences() {
        assert_eq!(decode_hex_bytes("1b5b5a"), Some(b"\x1b[Z".to_vec()));
        assert_eq!(
            decode_hex_bytes("1b5b32373b323b397e"),
            Some(b"\x1b[27;2;9~".to_vec())
        );
        assert_eq!(decode_hex_bytes("1b5"), None);
    }

    #[test]
    fn decode_hex_bytes_rejects_non_hex_input_without_panicking() {
        // An even byte length whose pair boundary falls inside a character.
        assert_eq!(decode_hex_bytes("a\u{e9}1"), None);
        assert_eq!(decode_hex_bytes("+f"), None);
        assert_eq!(decode_hex_bytes("1B5b"), Some(b"\x1b[".to_vec()));
    }

    const HEX_PROOF_MAX_LEN: usize = 6;

    /// Runs as a randomized test under `cargo test` and as a proof over every
    /// input of up to `HEX_PROOF_MAX_LEN` bytes under `cargo kani --tests`.
    /// The unwind bound must stay above `HEX_PROOF_MAX_LEN`.
    #[test]
    #[cfg_attr(kani, kani::proof, kani::unwind(8))]
    fn decode_hex_decodes_exactly_nonempty_even_hex_digits() {
        bolero::check!()
            .with_type::<([u8; HEX_PROOF_MAX_LEN], u8)>()
            .cloned()
            .for_each(|(bytes, len)| {
                let input = &bytes[..usize::from(len) % (HEX_PROOF_MAX_LEN + 1)];
                let well_formed = !input.is_empty()
                    && input.len().is_multiple_of(2)
                    && input.iter().all(u8::is_ascii_hexdigit);

                match decode_hex(input) {
                    Some(decoded) => {
                        assert!(well_formed);
                        assert_eq!(decoded.len(), input.len() / 2);
                        let digit = |byte: u8| char::from(byte).to_digit(16).unwrap();
                        for (i, &value) in decoded.iter().enumerate() {
                            let expected = digit(input[2 * i]) * 16 + digit(input[2 * i + 1]);
                            assert_eq!(u32::from(value), expected);
                        }
                    }
                    None => assert!(!well_formed),
                }
            });
    }

    #[test]
    #[cfg_attr(kani, kani::proof)]
    fn hex_digit_matches_char_to_digit() {
        bolero::check!()
            .with_type::<u8>()
            .cloned()
            .for_each(|byte| {
                let expected = char::from(byte)
                    .to_digit(16)
                    .and_then(|d| u8::try_from(d).ok());
                assert_eq!(hex_digit(byte), expected);
            });
    }

    /// Randomized only: Kani runs out of memory on the `String` round trip.
    #[test]
    fn decode_hex_inverts_encode_hex_bytes() {
        bolero::check!().with_type::<Vec<u8>>().for_each(|input| {
            let decoded = decode_hex_bytes(&encode_hex_bytes(input));
            if input.is_empty() {
                assert_eq!(decoded, None);
            } else {
                assert_eq!(decoded.as_deref(), Some(input.as_slice()));
            }
        });
    }

    #[test]
    fn text_complete_request_header_roundtrip() {
        let request = TextCompleteRequest {
            literal_paths: true,
            filesystem: true,
            filesystem_options: FilesystemOptions {
                ignore_case: true,
                ignore_parent_case: true,
                include_hidden: true,
                absolute_insertion: true,
            },
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            prev_popup: Some((6, 12)),
            command_position: true,
            command_context: Some("cargo test null".to_string()),
            accept_single: true,
            candidates_present: true,
            reuse_token: Some("123".to_string()),
            shift_tab_sequence: Some(b"\x1b[Z".to_vec()),
            context_key: Some("ctx".to_string()),
            snapshot: false,
            popup_key: Some("popup".to_string()),
        };

        let parsed = TextRequest::parse_header(&request.header_line()).unwrap();
        assert_eq!(parsed, TextRequest::Complete(request));
    }

    #[test]
    fn text_render_request_header_parses_popup_key() {
        let parsed = TextRequest::parse_header(
            "render 5 2 80 24 selected=1 context_key=ctx popup_key=popup command_position=1 candidates_present=1",
        )
        .unwrap();
        assert_eq!(
            parsed,
            TextRequest::Render(TextRenderRequest {
                filesystem: false,
                filesystem_options: FilesystemOptions::default(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                selected: Some(1),
                context_key: Some("ctx".to_string()),
                snapshot: false,
                popup_key: Some("popup".to_string()),
                command_position: true,
                command_context: None,
                candidates_present: true,
            })
        );
    }

    #[test]
    fn text_session_resize_header_roundtrip() {
        let request = TextSessionRequest::Resize {
            cursor_row: 8,
            cursor_col: 14,
            term_cols: 120,
            term_rows: 40,
        };

        let parsed = TextSessionRequest::parse(&request.header_line()).unwrap();
        assert_eq!(parsed, request);
    }

    #[test]
    fn text_frame_header_roundtrip() {
        let frame = TextFrameHeader {
            popup_row: 6,
            popup_height: 12,
            cursor_row: 5,
            common_prefix: Some("git-".to_string()),
            tty_len: 128,
        };

        let mut buf = Vec::new();
        frame.write_to(&mut buf).unwrap();
        let header = String::from_utf8(buf).unwrap();

        assert_eq!(TextFrameHeader::parse(header.trim_end()), Some(frame));
    }

    #[test]
    fn unread_input_is_written_as_hex_only_when_present() {
        let mut out = Vec::new();
        write_unread_input(&mut out, b"").unwrap();
        assert!(out.is_empty());

        write_unread_input(&mut out, b"x\x1b[D").unwrap();
        assert_eq!(out, b"UNREAD 781b5b44\n");
    }

    #[test]
    fn text_complete_result_roundtrip() {
        let result = TextCompleteResult {
            literal_path: None,
            literal_suffix: String::new(),
            insert_trigger: true,
            code: 2,
            text: "cargo ".to_string(),
            chain: true,
            execute: false,
            selection_applied: true,
            restore_text: "cargo ".to_string(),
            cursor_offset: None,
        };

        let mut buf = Vec::new();
        result.write_to(&mut buf).unwrap();
        let payload = String::from_utf8(buf).unwrap();
        let mut lines = payload.lines();
        let done = lines.next().unwrap();
        let apply = format!("{}\n", lines.next().unwrap());
        let mut reader = io::BufReader::new(apply.as_bytes());

        assert_eq!(
            TextCompleteResult::read_from(&mut reader, done).unwrap(),
            result
        );
    }

    #[test]
    fn text_complete_result_requires_unique_paired_literal_metadata() {
        for fields in [
            "path_hex=61",
            "suffix_hex=20",
            "path_hex=61 path_hex=62 suffix_hex=20",
            "path_hex=61 suffix_hex= suffix_hex=20",
            "path_hex= suffix_hex=20",
            "path_hex=00 suffix_hex=20",
            "path_hex=61 suffix_hex=00",
            "path_hex=ff suffix_hex=20",
            "path_hex=61 suffix_hex=ff",
            "path_hex=a€ suffix_hex=20",
            "path_hex=61 suffix_hex=a€",
        ] {
            let apply = format!("APPLY chain=0 {fields} restore_hex=\n");
            let error =
                TextCompleteResult::read_from(&mut apply.as_bytes(), "DONE 0 display").unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{fields}");
        }
        let result = TextCompleteResult::read_from(
            &mut b"APPLY path_hex=61 suffix_hex= restore_hex=\n".as_slice(),
            "DONE 0 display",
        )
        .unwrap();
        assert_eq!(result.literal_path.as_deref(), Some("a"));
        assert!(result.literal_suffix.is_empty());
    }

    #[test]
    fn text_complete_result_roundtrip_preserves_multiline_text() {
        let result = TextCompleteResult {
            literal_path: None,
            literal_suffix: String::new(),
            insert_trigger: false,
            code: 0,
            text: "printf 'first\nsecond'\n".to_string(),
            chain: false,
            execute: true,
            selection_applied: true,
            restore_text: String::new(),
            cursor_offset: Some(7),
        };

        let mut buf = Vec::new();
        result.write_to(&mut buf).unwrap();
        let payload = String::from_utf8(buf).unwrap();
        let mut lines = payload.lines();
        let done = lines.next().unwrap();
        let apply = format!("{}\n", lines.next().unwrap());
        let mut reader = io::BufReader::new(apply.as_bytes());

        assert_eq!(done, "DONE 0");
        assert!(apply.contains(" text_hex="));
        assert_eq!(
            TextCompleteResult::read_from(&mut reader, done).unwrap(),
            result
        );
    }

    #[test]
    fn text_complete_result_write_to_hex_encodes_restore_text() {
        let result = TextCompleteResult {
            literal_path: None,
            literal_suffix: String::new(),
            insert_trigger: false,
            code: 1,
            text: String::new(),
            chain: false,
            execute: false,
            selection_applied: false,
            restore_text: "--foo=chain=1 execute=0".to_string(),
            cursor_offset: None,
        };

        let mut buf = Vec::new();
        result.write_to(&mut buf).unwrap();
        let payload = String::from_utf8(buf).unwrap();

        assert!(payload.contains("restore_hex=2d2d666f6f3d636861696e3d3120657865637574653d30"));
        assert!(!payload.contains("restore=--foo=chain=1 execute=0"));
    }

    #[test]
    fn text_complete_result_read_from_legacy_restore_does_not_set_flags_from_payload() {
        let mut reader =
            io::BufReader::new("APPLY execute=0 restore=--foo=chain=1 execute=1\n".as_bytes());

        let result = TextCompleteResult::read_from(&mut reader, "DONE 1 ").unwrap();

        assert!(!result.chain);
        assert!(!result.execute);
        assert!(!result.selection_applied);
        assert_eq!(result.restore_text, "--foo=chain=1 execute=1");
    }

    #[test]
    fn encode_length_prefixed_key_and_snapshot_cache_key_enforce_exact_field_limit() {
        let exact = vec![b'a'; Snapshot::MAX_KEYED_FIELD_BYTES];
        let over_one = vec![b'a'; Snapshot::MAX_KEYED_FIELD_BYTES + 1];
        assert!(encode_length_prefixed_key(&[&exact]).is_some());
        assert!(encode_length_prefixed_key(&[&over_one]).is_none());

        // Short prefix before the last space, long final word pushing before_cursor to exact/over limit.
        let make_snap = |total_len: usize| {
            let mut before = b"git ".to_vec();
            before.resize(total_len, b'x');
            Snapshot::from_fields([
                b"zsh".to_vec(),
                b"1".to_vec(),
                b"/tmp".to_vec(),
                b"/home/u".to_vec(),
                b"on".to_vec(),
                before,
                Vec::new(),
            ])
        };
        assert!(
            make_snap(Snapshot::MAX_KEYED_FIELD_BYTES)
                .cache_key()
                .is_some()
        );
        assert!(
            make_snap(Snapshot::MAX_KEYED_FIELD_BYTES + 1)
                .cache_key()
                .is_none()
        );
        assert!(
            make_snap(Snapshot::MAX_KEYED_FIELD_BYTES + 2)
                .cache_key()
                .is_none()
        );
    }

    #[test]
    fn dialogue_protocol_validates_session_ids_and_ignores_unknown_tail_tokens() {
        assert!(!is_valid_session_id(""));
        assert!(!is_valid_session_id("sess 1"));
        assert!(!is_valid_session_id("sess\nshutdown"));
        assert!(!is_valid_session_id("sess\r"));
        assert!(!is_valid_session_id(&"a".repeat(129)));
        assert!(is_valid_session_id(&"a".repeat(128)));
        assert!(is_valid_session_id("fish-12345"));

        // Rule 6: unknown trailing tokens on ask, supply, cancel, and session-close are ignored.
        assert_eq!(
            TextRequest::parse_header("ask s1 1 2 3 80 24 future_flag=1 accept_single=0"),
            Some(TextRequest::Ask(TextAskRequest {
                session_id: "s1".into(),
                seq: 1,
                session_epoch: 0,
                action: DialogueAction::Popup,
                encoding: OffsetEncoding::Utf8Bytes,
                cursor_row: 2,
                cursor_col: 3,
                term_cols: 80,
                term_rows: 24,
                accept_single: false,
                filesystem_options: FilesystemOptions::default(),
            }))
        );
        assert_eq!(
            TextRequest::parse_header("ask s1 1 2 3 80 24 accept_single=1 accept_single=0"),
            Some(TextRequest::Ask(TextAskRequest {
                session_id: "s1".into(),
                seq: 1,
                session_epoch: 0,
                action: DialogueAction::Popup,
                encoding: OffsetEncoding::Utf8Bytes,
                cursor_row: 2,
                cursor_col: 3,
                term_cols: 80,
                term_rows: 24,
                accept_single: false,
                filesystem_options: FilesystemOptions::default(),
            }))
        );
        assert_eq!(
            TextRequest::parse_header("ask s1 1 2 3 80 24 accept_single=bad"),
            None
        );
        assert_eq!(
            TextRequest::parse_header("ask s1 1 2 3 80 24 action=bad"),
            None
        );
        assert_eq!(
            TextRequest::parse_header("ask s1 1 2 3 80 24 encoding=bad"),
            None
        );
        assert_eq!(
            TextRequest::parse_header("ask s1 1 2 3 80 24 epoch=bad"),
            None
        );
        assert_eq!(
            TextRequest::parse_header("supply s1 42 1 2 extra=1"),
            Some(TextRequest::Supply(TextSupplyRequest {
                session_id: "s1".into(),
                seq: 42,
                cand_count: 1,
                fallback_count: 2,
            }))
        );
        assert_eq!(
            TextRequest::parse_header("cancel s1 42 future_flag=1"),
            Some(TextRequest::Cancel {
                session_id: "s1".into(),
                seq: 42,
            })
        );
        assert_eq!(
            TextRequest::parse_header("session-close s1 extra=1"),
            Some(TextRequest::SessionClose {
                session_id: "s1".into(),
            })
        );
        assert_eq!(TextRequest::parse_header("cancel bad\x01id 1"), None);
        assert_eq!(TextRequest::parse_header("session-close bad\x01id"), None);
        // Structured verb suffixes are only valid on render/complete, never on dialogue verbs.
        assert_eq!(TextRequest::parse_header("ask-files s1 1 0 0 80 24"), None);
        assert_eq!(
            TextRequest::parse_header("ask+snapshot s1 1 0 0 80 24"),
            None
        );

        // Header serializers reject invalid session IDs to prevent newline injection.
        let bad_ask = TextAskRequest {
            session_id: "s1\nshutdown".into(),
            seq: 1,
            session_epoch: 0,
            action: DialogueAction::Popup,
            encoding: OffsetEncoding::Utf8Bytes,
            cursor_row: 0,
            cursor_col: 0,
            term_cols: 80,
            term_rows: 24,
            accept_single: false,
            filesystem_options: FilesystemOptions::default(),
        };
        assert_eq!(
            bad_ask.header_line().unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        let bad_supply = TextSupplyRequest {
            session_id: "s1\nshutdown".into(),
            seq: 1,
            cand_count: 0,
            fallback_count: 0,
        };
        assert_eq!(
            bad_supply.header_line().unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn write_engine_instruction_round_trips_all_six_variants_and_multibyte_cursor_offsets() {
        // "echo 🦀a" -> scalar offset 6 ("echo 🦀") is 9 UTF-8 bytes, 6 scalars, 7 UTF-16 units.
        for (encoding, expected_wire_offset) in [
            (OffsetEncoding::Utf8Bytes, "cursor_offset=9"),
            (OffsetEncoding::UnicodeScalars, "cursor_offset=6"),
            (OffsetEncoding::Utf16CodeUnits, "cursor_offset=7"),
        ] {
            let instr = EngineInstruction::Edit {
                span: EncodedSpan {
                    start: 0,
                    end: 2,
                    encoding,
                },
                payload: InsertionPayload::LiteralWithCursor {
                    text: "echo 🦀a".into(),
                    cursor_offset: Some(6),
                },
                chain: false,
                execute: false,
            };
            let mut out = Vec::new();
            write_engine_instruction(&mut out, &instr).unwrap();
            let line = String::from_utf8(out.clone()).unwrap();
            assert!(line.contains(expected_wire_offset), "got: {line}");
            // Round-trip restores the domain scalar cursor_offset == Some(6).
            assert_eq!(
                read_dialogue_reply(&mut out.as_slice()).unwrap(),
                WireDialogueReply::Edit {
                    span: EncodedSpan {
                        start: 0,
                        end: 2,
                        encoding,
                    },
                    payload: InsertionPayload::LiteralWithCursor {
                        text: "echo 🦀a".into(),
                        cursor_offset: Some(6),
                    },
                    chain: false,
                    execute: false,
                }
            );
        }

        // Out-of-bounds scalar cursor_offset and newline in Draw metadata are rejected.
        let bad_cursor = EngineInstruction::Edit {
            span: EncodedSpan {
                start: 0,
                end: 2,
                encoding: OffsetEncoding::Utf8Bytes,
            },
            payload: InsertionPayload::LiteralWithCursor {
                text: "hi".into(),
                cursor_offset: Some(99),
            },
            chain: false,
            execute: false,
        };
        assert!(write_engine_instruction(&mut Vec::new(), &bad_cursor).is_err());

        let bad_meta = EngineInstruction::Draw {
            tty_bytes: Vec::new(),
            metadata: "popup_row=1\nCLEAR".into(),
        };
        assert_eq!(
            write_engine_instruction(&mut Vec::new(), &bad_meta)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );

        // Round-trip all six EngineInstruction variants through read_dialogue_reply.
        let cases = [
            (
                EngineInstruction::Draw {
                    tty_bytes: b"xyz".to_vec(),
                    metadata: "popup_row=3".into(),
                },
                WireDialogueReply::Draw {
                    metadata: "popup_row=3".into(),
                    tty_bytes: b"xyz".to_vec(),
                },
            ),
            (EngineInstruction::Clear, WireDialogueReply::Clear),
            (EngineInstruction::Nothing, WireDialogueReply::Nothing),
            (EngineInstruction::UseNative, WireDialogueReply::UseNative),
            (
                EngineInstruction::Gather {
                    seq: 9,
                    fallback_cmd_prefix: Some("g".into()),
                },
                WireDialogueReply::Gather {
                    seq: 9,
                    fallback_cmd_prefix: Some("g".into()),
                },
            ),
            (
                EngineInstruction::Edit {
                    span: EncodedSpan {
                        start: 2,
                        end: 2,
                        encoding: OffsetEncoding::UnicodeScalars,
                    },
                    payload: InsertionPayload::UnquotedLiteral {
                        text: "hello".into(),
                        suffix: " ".into(),
                    },
                    chain: true,
                    execute: false,
                },
                WireDialogueReply::Edit {
                    span: EncodedSpan {
                        start: 2,
                        end: 2,
                        encoding: OffsetEncoding::UnicodeScalars,
                    },
                    payload: InsertionPayload::UnquotedLiteral {
                        text: "hello".into(),
                        suffix: " ".into(),
                    },
                    chain: true,
                    execute: false,
                },
            ),
        ];
        for (instr, expected) in cases {
            let mut buf = Vec::new();
            write_engine_instruction(&mut buf, &instr).unwrap();
            assert_eq!(read_dialogue_reply(&mut buf.as_slice()).unwrap(), expected);
        }
    }

    #[test]
    fn dialogue_headers_and_framed_payloads_round_trip_and_enforce_bounds() {
        let ask = TextAskRequest {
            session_id: "sess-1".into(),
            seq: 7,
            session_epoch: 3,
            action: DialogueAction::Tab,
            encoding: OffsetEncoding::Utf16CodeUnits,
            cursor_row: 4,
            cursor_col: 9,
            term_cols: 120,
            term_rows: 40,
            accept_single: true,
            filesystem_options: FilesystemOptions {
                ignore_case: true,
                ignore_parent_case: false,
                include_hidden: true,
                absolute_insertion: false,
            },
        };
        assert_eq!(
            TextRequest::parse_header(&ask.header_line().unwrap()),
            Some(TextRequest::Ask(ask.clone()))
        );
        let mut ask_no_single = ask;
        ask_no_single.accept_single = false;
        let line_no_single = ask_no_single.header_line().unwrap();
        assert!(!line_no_single.contains("accept_single=1"));
        assert_eq!(
            TextRequest::parse_header(&line_no_single),
            Some(TextRequest::Ask(ask_no_single))
        );
        assert_eq!(
            TextRequest::parse_header("ask bad\x01id 1 0 0 80 24 action=tab encoding=utf8 epoch=1"),
            None
        );

        let supply_ok = TextSupplyRequest {
            session_id: "sess-1".into(),
            seq: 7,
            cand_count: MAX_SUPPLY_CANDIDATES,
            fallback_count: MAX_SUPPLY_CANDIDATES,
        };
        assert_eq!(
            TextRequest::parse_header(&supply_ok.header_line().unwrap()),
            Some(TextRequest::Supply(supply_ok))
        );
        assert_eq!(
            TextRequest::parse_header(&format!("supply sess-1 7 {} 0", MAX_SUPPLY_CANDIDATES + 1)),
            None
        );
        assert_eq!(
            TextRequest::parse_header(&format!("supply sess-1 7 0 {}", MAX_SUPPLY_CANDIDATES + 1)),
            None
        );
        assert_eq!(TextRequest::parse_header("supply bad\x01id 7 1 0"), None);

        // LexicalFacts length-framed round-trip with and without command_context.
        let lex = LexicalFacts::from_encoded(
            "echo 🦀 st".into(),
            10,
            OffsetEncoding::Utf16CodeUnits,
            8,
            10,
            CommandPosition::Argument,
            Some("echo".into()),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        let mut buf = Vec::new();
        write_lexical_facts(&mut buf, &lex).unwrap();
        let decoded_lex =
            read_lexical_facts(&mut buf.as_slice(), OffsetEncoding::Utf16CodeUnits).unwrap();
        assert_eq!(decoded_lex, lex);

        let lex_no_ctx = LexicalFacts::from_encoded(
            "git".into(),
            3,
            OffsetEncoding::Utf8Bytes,
            0,
            3,
            CommandPosition::CommandWord,
            None,
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        let mut buf_no_ctx = Vec::new();
        write_lexical_facts(&mut buf_no_ctx, &lex_no_ctx).unwrap();
        assert_eq!(
            read_lexical_facts(&mut buf_no_ctx.as_slice(), OffsetEncoding::Utf8Bytes).unwrap(),
            lex_no_ctx
        );

        // Missing trailing newline, invalid UTF-8, oversized length line, and budget exhaustion.
        let mut len_buf = Vec::new();
        let mut rem = 100;
        assert!(read_length_utf8_field(&mut &b"3\nabc!"[..], &mut rem, &mut len_buf).is_err());
        let mut rem_utf8 = 100;
        assert!(
            read_length_utf8_field(&mut &b"2\n\xff\xfe\n"[..], &mut rem_utf8, &mut len_buf)
                .is_err()
        );
        let mut huge_len = vec![b'9'; 64];
        huge_len.push(b'\n');
        let mut rem2 = 100;
        assert!(read_length_utf8_field(&mut huge_len.as_slice(), &mut rem2, &mut len_buf).is_err());
        // Budget enforces total framed bytes (including empty fields "0\n\n" = 3 bytes).
        let mut tight_budget = 5;
        assert_eq!(
            read_length_utf8_field(&mut &b"0\n\n"[..], &mut tight_budget, &mut len_buf).unwrap(),
            ""
        );
        assert_eq!(tight_budget, 2);
        assert!(
            read_length_utf8_field(&mut &b"0\n\n"[..], &mut tight_budget, &mut len_buf).is_err()
        );

        // WireCandidate round-trip + batch into_candidates (UTF-16 spans) + count cap.
        let wc_rich = WireCandidate {
            text: "status".into(),
            description: "show tree".into(),
            kind: "command".into(),
            group_index: 2,
            group_order: "keep".into(),
            raw_replace_span: Some((8, 10)),
            prematched: true,
            payload_kind: Some(PayloadSpelling::Unquoted),
            suffix: " ".into(),
        };
        let wc_prequoted = WireCandidate {
            text: "stash".into(),
            description: String::new(),
            kind: String::new(),
            group_index: 0,
            group_order: String::new(),
            raw_replace_span: None,
            prematched: false,
            payload_kind: Some(PayloadSpelling::PreQuoted),
            suffix: String::new(),
        };
        let wc_literal = WireCandidate {
            text: "abbr".into(),
            description: String::new(),
            kind: String::new(),
            group_index: 0,
            group_order: String::new(),
            raw_replace_span: None,
            prematched: false,
            payload_kind: Some(PayloadSpelling::Literal),
            suffix: String::new(),
        };
        let wc_plain = WireCandidate {
            text: "plain".into(),
            description: String::new(),
            kind: String::new(),
            group_index: 0,
            group_order: String::new(),
            raw_replace_span: None,
            prematched: false,
            payload_kind: None,
            suffix: String::new(),
        };
        let all_wc = vec![
            wc_rich.clone(),
            wc_prequoted.clone(),
            wc_literal.clone(),
            wc_plain.clone(),
        ];
        let mut cbuf = Vec::new();
        write_wire_candidates(&mut cbuf, &all_wc).unwrap();
        let mut cbudget = MAX_DIALOGUE_BODY_BYTES;
        let read_cands = read_wire_candidates(&mut cbuf.as_slice(), 4, &mut cbudget).unwrap();
        assert_eq!(read_cands, all_wc);
        assert!(
            read_wire_candidates(&mut &b""[..], MAX_SUPPLY_CANDIDATES + 1, &mut cbudget).is_err()
        );
        let err_at_max =
            read_wire_candidates(&mut &b""[..], MAX_SUPPLY_CANDIDATES, &mut cbudget).unwrap_err();
        assert!(!err_at_max.to_string().contains("too many"));

        // Empty group_index defaults to 0; unknown extension flags are ignored;
        // conflicting spelling flags and malformed spans/group indices are rejected.
        let empty_idx_frame = b"1\na\n0\n\n0\n\n0\n\n0\n\n0\n\n2\npZ\n0\n\n";
        let mut eb = MAX_DIALOGUE_BODY_BYTES;
        let parsed_empty_idx =
            read_wire_candidates(&mut empty_idx_frame.as_slice(), 1, &mut eb).unwrap();
        assert_eq!(parsed_empty_idx[0].group_index, 0);
        assert!(parsed_empty_idx[0].prematched);
        assert_eq!(parsed_empty_idx[0].payload_kind, None);

        let conflicting_flags = b"1\na\n0\n\n0\n\n0\n\n0\n\n0\n\n2\nuq\n0\n\n";
        let mut cb = MAX_DIALOGUE_BODY_BYTES;
        assert!(read_wire_candidates(&mut conflicting_flags.as_slice(), 1, &mut cb).is_err());

        let bad_span_frame = b"1\na\n0\n\n0\n\n0\n\n0\n\n3\n1-2\n0\n\n0\n\n";
        let mut bb = MAX_DIALOGUE_BODY_BYTES;
        assert!(read_wire_candidates(&mut bad_span_frame.as_slice(), 1, &mut bb).is_err());

        let bad_group_frame = b"1\na\n0\n\n0\n\n3\nabc\n0\n\n0\n\n0\n\n0\n\n";
        let mut gb = MAX_DIALOGUE_BODY_BYTES;
        assert!(read_wire_candidates(&mut bad_group_frame.as_slice(), 1, &mut gb).is_err());

        let shared_q: Arc<str> = Arc::from("st");
        let converted = WireCandidate::into_candidates(read_cands, &lex, &shared_q).unwrap();
        assert_eq!(converted.len(), 4);
        assert_eq!(
            converted[0].replace_span(),
            Some(crate::domain::EditSpan { start: 10, end: 12 })
        );
        assert_eq!(converted[0].source_group.index, 2);
        assert!(converted[0].source_group.keep_order);
        assert_eq!(converted[0].prematched_for_query(), Some("st"));
        assert_eq!(
            converted[0].extras.as_deref().and_then(|e| e.spelling),
            Some(PayloadSpelling::Unquoted)
        );
        assert_eq!(
            converted[0]
                .extras
                .as_deref()
                .and_then(|e| e.explicit_suffix.as_deref()),
            Some(" ")
        );
        assert_eq!(
            converted[1].extras.as_deref().and_then(|e| e.spelling),
            Some(PayloadSpelling::PreQuoted)
        );
        assert_eq!(
            converted[2].extras.as_deref().and_then(|e| e.spelling),
            Some(PayloadSpelling::Literal)
        );
        assert!(converted[3].extras.is_none());

        // Invalid UTF-16 surrogate-splitting span in WireCandidate is rejected.
        let mut bad_wc = wc_rich;
        bad_wc.raw_replace_span = Some((5, 6));
        assert!(matches!(
            WireCandidate::into_candidates(vec![bad_wc], &lex, &shared_q),
            Err(SpanError::SurrogateBoundary { offset: 6 })
        ));

        // FallbackSymbol round-trip + count cap.
        let syms = vec![FallbackSymbol {
            name: "git".into(),
            kind: "command".into(),
        }];
        let mut sbuf = Vec::new();
        write_fallback_symbols(&mut sbuf, &syms).unwrap();
        let mut sbudget = MAX_DIALOGUE_BODY_BYTES;
        assert_eq!(
            read_fallback_symbols(&mut sbuf.as_slice(), 1, &mut sbudget).unwrap(),
            syms
        );
        assert!(
            read_fallback_symbols(&mut &b""[..], MAX_SUPPLY_CANDIDATES + 1, &mut sbudget).is_err()
        );
        let sym_err_at_max =
            read_fallback_symbols(&mut &b""[..], MAX_SUPPLY_CANDIDATES, &mut sbudget).unwrap_err();
        assert!(!sym_err_at_max.to_string().contains("too many"));
    }

    #[test]
    fn wire_dialogue_reply_round_trips_and_rejects_malformed_frames() {
        let replies = vec![
            WireDialogueReply::Clear,
            WireDialogueReply::Nothing,
            WireDialogueReply::UseNative,
            WireDialogueReply::Error("boom".into()),
            WireDialogueReply::Gather {
                seq: 3,
                fallback_cmd_prefix: None,
            },
            WireDialogueReply::Gather {
                seq: 4,
                fallback_cmd_prefix: Some("g".into()),
            },
            WireDialogueReply::Draw {
                metadata: String::new(),
                tty_bytes: b"abc".to_vec(),
            },
            WireDialogueReply::Draw {
                metadata: "popup_row=3".into(),
                tty_bytes: b"xyz".to_vec(),
            },
            WireDialogueReply::Edit {
                span: EncodedSpan {
                    start: 1,
                    end: 4,
                    encoding: OffsetEncoding::UnicodeScalars,
                },
                payload: InsertionPayload::UnquotedLiteral {
                    text: "hello".into(),
                    suffix: " ".into(),
                },
                chain: true,
                execute: false,
            },
            WireDialogueReply::Edit {
                span: EncodedSpan {
                    start: 0,
                    end: 2,
                    encoding: OffsetEncoding::Utf8Bytes,
                },
                payload: InsertionPayload::PreQuotedNative {
                    text: "'hi'".into(),
                },
                chain: false,
                execute: true,
            },
            WireDialogueReply::Edit {
                span: EncodedSpan {
                    start: 0,
                    end: 0,
                    encoding: OffsetEncoding::Utf16CodeUnits,
                },
                payload: InsertionPayload::LiteralWithCursor {
                    text: "🦀ab".into(),
                    cursor_offset: Some(1),
                },
                chain: false,
                execute: false,
            },
        ];
        for reply in replies {
            let mut wire = format!("{}\n", reply.format_header_line().unwrap()).into_bytes();
            if let WireDialogueReply::Draw { ref tty_bytes, .. } = reply {
                wire.extend_from_slice(tty_bytes);
            }
            assert_eq!(read_dialogue_reply(&mut wire.as_slice()).unwrap(), reply);
        }

        // Rule 6: unknown trailing tokens on CLEAR/NOTHING/USE_NATIVE and bare ERROR are accepted.
        assert_eq!(
            read_dialogue_reply(&mut &b"CLEAR reason=stale\n"[..]).unwrap(),
            WireDialogueReply::Clear
        );
        assert_eq!(
            read_dialogue_reply(&mut &b"NOTHING extra=1\n"[..]).unwrap(),
            WireDialogueReply::Nothing
        );
        assert_eq!(
            read_dialogue_reply(&mut &b"USE_NATIVE extra=1\n"[..]).unwrap(),
            WireDialogueReply::UseNative
        );
        assert_eq!(
            read_dialogue_reply(&mut &b"ERROR\n"[..]).unwrap(),
            WireDialogueReply::Error(String::new())
        );

        // Newline injection in Draw metadata or Error message is rejected by format_header_line.
        assert!(
            WireDialogueReply::Error("bad\nCLEAR".into())
                .format_header_line()
                .is_err()
        );
        assert!(
            WireDialogueReply::Draw {
                metadata: "row=1\rCLEAR".into(),
                tty_bytes: Vec::new(),
            }
            .format_header_line()
            .is_err()
        );

        for bad in [
            b"".as_slice(),
            b"CLEAR",
            b"UNKNOWN\n",
            b"OK tty_len=abc\n",
            b"OK tty_len=1 tty_len=1\n",
            b"OK popup_row=1\n",
            b"GATHER\n",
            b"GATHER seq=abc\n",
            b"GATHER seq=1 seq=2\n",
            b"EDIT start=5 end=2 encoding=utf8 payload=prequoted chain=0 execute=0 text_hex=61\n",
            b"EDIT start=0 end=2 encoding=utf8 payload=prequoted chain=2 execute=0 text_hex=61\n",
            b"EDIT start=0 end=2 encoding=utf8 payload=prequoted chain=0 execute=0 execute=1 text_hex=61\n",
            b"EDIT start=0 end=2 encoding=utf8 payload=prequoted chain=0 execute=0 text_hex=61 suffix_hex=20\n",
            b"EDIT start=0 end=2 encoding=utf8 payload=unquoted chain=0 execute=0 cursor_offset=1 text_hex=61\n",
            b"EDIT start=0 end=2 encoding=utf8 payload=literal chain=0 execute=0 cursor_offset=bad text_hex=61\n",
            b"EDIT start=0 end=2 encoding=utf8 payload=literal chain=0 execute=0 text_hex=61 suffix_hex=20\n",
            // UTF-16 offset 1 splits 🦀 (f09f9680 -> f09fa680 = 🦀)
            b"EDIT start=0 end=2 encoding=utf16 payload=literal chain=0 execute=0 cursor_offset=1 text_hex=f09fa680\n",
        ] {
            assert!(
                read_dialogue_reply(&mut &bad[..]).is_err(),
                "should reject: {:?}",
                String::from_utf8_lossy(bad)
            );
        }
        let oversized_ok = format!("OK tty_len={}\n", MAX_PAYLOAD_SIZE + 1);
        assert!(read_dialogue_reply(&mut oversized_ok.as_bytes()).is_err());
        let exact_max_ok = format!("OK tty_len={MAX_PAYLOAD_SIZE}\n");
        let max_err = read_dialogue_reply(&mut exact_max_ok.as_bytes()).unwrap_err();
        assert_eq!(max_err.kind(), io::ErrorKind::UnexpectedEof);
        assert_eq!(
            read_dialogue_reply(&mut &b"CLEAR"[..]).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        let oversized_header = vec![b'a'; MAX_DIALOGUE_REPLY_HEADER_BYTES as usize];
        assert_eq!(
            read_dialogue_reply(&mut oversized_header.as_slice())
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }
}
