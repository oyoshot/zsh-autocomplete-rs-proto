use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use crate::app::{App, CompletionSet};
use crate::cache::{
    ActivePopupCache, CacheStoreEntry, CandidateCache, CandidateCacheEntry, ReuseScope,
};
use crate::candidate::Candidate;
use crate::config::{Config, ConfigReloader, KeyBindings, SuffixConfig, Theme, config_path};
use crate::filesystem::{CollectionError, DirectoryListing, DirectoryListingCache};
use crate::fuzzy::FuzzyMatcher;
use crate::handoff::stable_hash_text;
use crate::input::{self, Action};
use crate::protocol::{
    self, Request, Response, TextAskRequest, TextClearRequest, TextCompleteRequest,
    TextCompleteResult, TextFrameHeader, TextRenderRequest, TextRequest, TextSessionRequest,
    TextSupplyRequest,
};
use crate::resolve::{
    AskInput, DialogueManager, EngineContext, EngineInstruction, PreparedSupply, SupplyInput,
    SupplyPrep, finish_supply, handle_ask, prepare_supply, render_popup_frame,
};
use crate::ui;
use crate::worker::{SubmitError, WakeNotifier, WakePipe, WorkerPool};
use tracing::{debug, error, info, info_span, warn};
use tracing_subscriber::EnvFilter;

const MAX_INLINE_KEY_BYTES: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
struct ApplyResult {
    code: u8,
    text: String,
    chain: bool,
    execute: bool,
    selection_applied: bool,
    restore_text: String,
    cursor_offset: Option<usize>,
    literal_path: Option<String>,
    literal_suffix: String,
}

impl ApplyResult {
    fn with_literal_candidate(
        mut self,
        candidate: &Candidate,
        suffixes: &SuffixConfig,
        dismiss: bool,
    ) -> Self {
        self.cursor_offset = candidate.cursor_offset;
        if let Some((path, suffix)) =
            candidate.literal_insertion(suffixes.suffix_for_kind(candidate.base_kind()), dismiss)
        {
            let Some(text) = path.to_str() else {
                return Self::cancel(String::new());
            };
            self.literal_path = Some(text.to_owned());
            self.literal_suffix = suffix;
            self.chain = should_chain_after_apply(&self.literal_suffix)
                || (candidate.base_kind() == "directory"
                    && path.has_root()
                    && path.parent().is_none()
                    && self.literal_suffix.is_empty());
        }
        self
    }

    fn apply_only(text: String) -> Self {
        Self {
            chain: should_chain_after_apply(&text),
            text,
            code: 0,
            execute: false,
            selection_applied: true,
            restore_text: String::new(),
            cursor_offset: None,
            literal_path: None,
            literal_suffix: String::new(),
        }
    }

    fn confirm(text: String) -> Self {
        Self {
            chain: should_chain_after_apply(&text),
            text,
            code: 0,
            execute: true,
            selection_applied: true,
            restore_text: String::new(),
            cursor_offset: None,
            literal_path: None,
            literal_suffix: String::new(),
        }
    }

    fn cancel(text: String) -> Self {
        Self {
            code: 1,
            text,
            chain: false,
            execute: false,
            selection_applied: false,
            restore_text: String::new(),
            cursor_offset: None,
            literal_path: None,
            literal_suffix: String::new(),
        }
    }

    fn no_candidates() -> Self {
        Self {
            code: 4,
            text: String::new(),
            chain: false,
            execute: false,
            selection_applied: false,
            restore_text: String::new(),
            cursor_offset: None,
            literal_path: None,
            literal_suffix: String::new(),
        }
    }

    fn dismiss_with_space(text: String) -> Self {
        Self {
            chain: should_chain_after_apply(&text),
            text,
            code: 2,
            execute: false,
            selection_applied: false,
            restore_text: String::new(),
            cursor_offset: None,
            literal_path: None,
            literal_suffix: String::new(),
        }
    }
}

fn should_chain_after_apply(text: &str) -> bool {
    text.ends_with(|c| c == ' ' || std::path::is_separator(c))
}

fn encode_hex_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut encoded, "{byte:02x}");
    }
    encoded
}

fn write_apply_result<W: Write>(writer: &mut W, result: &ApplyResult) -> io::Result<()> {
    let mut buf = Vec::with_capacity(128);
    TextCompleteResult {
        insert_trigger: false,
        literal_path: result.literal_path.clone(),
        literal_suffix: result.literal_suffix.clone(),
        code: result.code,
        text: result.text.clone(),
        chain: result.chain,
        execute: result.execute,
        selection_applied: result.selection_applied,
        restore_text: result.restore_text.clone(),
        cursor_offset: result.cursor_offset,
    }
    .write_to(&mut buf)?;
    writer.write_all(&buf)?;
    writer.flush()
}

struct RenderParams {
    filesystem: Arc<[Candidate]>,
    prefix: String,
    cursor_row: u16,
    cursor_col: u16,
    term_cols: u16,
    term_rows: u16,
    selected: Option<usize>,
    command_position: bool,
    command_context: Option<String>,
}

struct CompleteParams {
    filesystem: Arc<[Candidate]>,
    prefix: String,
    cursor_row: u16,
    cursor_col: u16,
    term_cols: u16,
    term_rows: u16,
    prev_popup_row: Option<u16>,
    prev_popup_height: Option<u16>,
    command_position: bool,
    command_context: Option<String>,
    accept_single: bool,
    reuse_popup: bool,
    shift_tab_sequence: Option<Vec<u8>>,
}

/// Maximum number of candidate-set cache entries retained across connections.
/// When this limit is reached the oldest entry is evicted to bound memory use.
/// Largest candidate set, in TSV bytes, that any path offers in a popup.
/// A larger set gets no popup and Tab is left to the shell's own completion,
/// so a popup that is drawn can always be selected from.
pub const MAX_CANDIDATE_BYTES: usize = 1_048_576;
#[cfg(test)]
const CANDIDATE_CACHE_MAX_ENTRIES: usize = crate::cache::DEFAULT_CACHE_MAX_ENTRIES_PER_SESSION;
const ACTIVE_POPUP_MAX_ENTRIES: usize = 16;

const MAX_HEADER_BYTES: usize = 128 * 1024;
const MAX_LENGTH_LINE_BYTES: usize = 64;
const MAX_BINARY_PAYLOAD: usize = 2 * 1024 * 1024;
const MAX_ABBR_TOTAL_BYTES: usize = 1_048_576;
const MAX_SNAPSHOT_FIELD_BYTES: usize = 1_048_576;
const MAX_FS_FIELD_BYTES: usize = 65_536;
const MAX_OVERSIZED_DRAIN_BYTES: usize = 16 * 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_PENDING_CONNS: usize = 128;
const MAX_COMPLETE_WORKERS: usize = 16;
const MAX_ACCEPTS_PER_POLL: usize = 32;
const REUSABLE_BUF_CAP: usize = 8_192;
const REUSABLE_BUF_MAX_RETAIN: usize = 131_072;
const READ_SCRATCH_BYTES: usize = 65_536;
const MAX_END_LINE_BYTES: usize = b"END\r\n".len();
const PAYLOAD_TOO_LARGE_ERROR: &[u8] = b"ERROR payload too large\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MalformedKind {
    Header,
    Prefix,
    Body,
    LengthLine(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrameStatus {
    NeedMore,
    Complete { request_end: usize },
    Malformed(MalformedKind),
    OversizedCandidates { tail_offset: usize, mid_line: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldKind {
    Snapshot {
        filesystem_next: bool,
    },
    Filesystem {
        field_index: u8,
        relative_cwd: bool,
    },
    Abbreviation {
        total_bytes: usize,
    },
    /// Length-framed `Snapshot` followed by `next_fields` UTF-8 dialogue fields
    /// (for `ask` and `supply`).
    DialogueSnapshot {
        next_fields: usize,
    },
    DialogueUtf8 {
        total_bytes: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FramerState {
    Start,
    Binary {
        total_len: usize,
    },
    TextHeader {
        scan_pos: usize,
    },
    Fields {
        kind: FieldKind,
        pos: usize,
        remaining: usize,
        awaiting_end: Option<usize>,
    },
    PrefixLine {
        pos: usize,
        line_start: usize,
    },
    Candidates {
        scan_pos: usize,
        line_start: usize,
        candidate_bytes: usize,
    },
}

#[derive(Debug, Clone)]
struct RequestFramer {
    state: FramerState,
    parsed_header: Option<(TextRequest, usize)>,
}

impl RequestFramer {
    fn new() -> Self {
        Self {
            state: FramerState::Start,
            parsed_header: None,
        }
    }

    fn take_parsed_header(&mut self) -> Option<(TextRequest, usize)> {
        self.parsed_header.take()
    }

    fn abbreviation_key(&self) -> Option<&str> {
        match self.parsed_header.as_ref() {
            Some((TextRequest::Abbreviation { key, .. }, _)) => Some(key.as_str()),
            _ => None,
        }
    }

    fn advance(&mut self, buf: &[u8]) -> FrameStatus {
        loop {
            match self.state {
                FramerState::Start => {
                    if buf.is_empty() {
                        return FrameStatus::NeedMore;
                    }
                    if !buf[0].is_ascii_alphabetic() {
                        if buf.len() < 4 {
                            return FrameStatus::NeedMore;
                        }
                        let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
                        if len > MAX_BINARY_PAYLOAD {
                            return FrameStatus::Malformed(MalformedKind::Body);
                        }
                        self.state = FramerState::Binary { total_len: 4 + len };
                    } else {
                        self.state = FramerState::TextHeader { scan_pos: 0 };
                    }
                }
                FramerState::Binary { total_len } => {
                    if buf.len() >= total_len {
                        return FrameStatus::Complete {
                            request_end: total_len,
                        };
                    }
                    return FrameStatus::NeedMore;
                }
                FramerState::TextHeader { ref mut scan_pos } => {
                    let Some(rel) = buf[*scan_pos..].iter().position(|&b| b == b'\n') else {
                        *scan_pos = buf.len();
                        if buf.len() > MAX_HEADER_BYTES {
                            return FrameStatus::Malformed(MalformedKind::Header);
                        }
                        return FrameStatus::NeedMore;
                    };
                    let header_end = *scan_pos + rel + 1;
                    if header_end > MAX_HEADER_BYTES {
                        return FrameStatus::Malformed(MalformedKind::Header);
                    }
                    let Ok(line) = std::str::from_utf8(&buf[..header_end]) else {
                        return FrameStatus::Malformed(MalformedKind::Header);
                    };
                    match TextRequest::parse_header(line.trim_end()) {
                        None => return FrameStatus::Malformed(MalformedKind::Header),
                        Some(
                            req @ (TextRequest::Ping
                            | TextRequest::ShellPing
                            | TextRequest::Clear(_)
                            | TextRequest::Cancel { .. }
                            | TextRequest::SessionClose { .. }
                            | TextRequest::Shutdown),
                        ) => {
                            self.parsed_header = Some((req, header_end));
                            return FrameStatus::Complete {
                                request_end: header_end,
                            };
                        }
                        Some(req @ TextRequest::Ask(_)) => {
                            self.parsed_header = Some((req, header_end));
                            self.state = FramerState::Fields {
                                kind: FieldKind::DialogueSnapshot {
                                    next_fields: protocol::LEXICAL_FIELDS,
                                },
                                pos: header_end,
                                remaining: protocol::Snapshot::FIELDS,
                                awaiting_end: None,
                            };
                        }
                        Some(
                            req @ TextRequest::Supply(TextSupplyRequest {
                                cand_count,
                                fallback_count,
                                ..
                            }),
                        ) => {
                            let Some(next_fields) = cand_count
                                .checked_mul(protocol::WIRE_CANDIDATE_FIELDS)
                                .and_then(|c| {
                                    fallback_count.checked_mul(2).and_then(|f| c.checked_add(f))
                                })
                            else {
                                return FrameStatus::Malformed(MalformedKind::Header);
                            };
                            self.parsed_header = Some((req, header_end));
                            self.state = FramerState::Fields {
                                kind: FieldKind::DialogueSnapshot { next_fields },
                                pos: header_end,
                                remaining: protocol::Snapshot::FIELDS,
                                awaiting_end: None,
                            };
                        }
                        Some(req @ TextRequest::Abbreviation { fields, .. }) => {
                            self.parsed_header = Some((req, header_end));
                            if fields == 0 {
                                return FrameStatus::Complete {
                                    request_end: header_end,
                                };
                            }
                            self.state = FramerState::Fields {
                                kind: FieldKind::Abbreviation { total_bytes: 0 },
                                pos: header_end,
                                remaining: fields,
                                awaiting_end: None,
                            };
                        }
                        Some(req @ (TextRequest::Render(_) | TextRequest::Complete(_))) => {
                            let (snapshot, filesystem) = match &req {
                                TextRequest::Render(r) => (r.snapshot, r.filesystem),
                                TextRequest::Complete(c) => (c.snapshot, c.filesystem),
                                _ => unreachable!(),
                            };
                            self.parsed_header = Some((req, header_end));
                            if snapshot {
                                self.state = FramerState::Fields {
                                    kind: FieldKind::Snapshot {
                                        filesystem_next: filesystem,
                                    },
                                    pos: header_end,
                                    remaining: protocol::Snapshot::FIELDS,
                                    awaiting_end: None,
                                };
                            } else if filesystem {
                                self.state = FramerState::Fields {
                                    kind: FieldKind::Filesystem {
                                        field_index: 0,
                                        relative_cwd: false,
                                    },
                                    pos: header_end,
                                    remaining: 3,
                                    awaiting_end: None,
                                };
                            } else {
                                self.state = FramerState::PrefixLine {
                                    pos: header_end,
                                    line_start: header_end,
                                };
                            }
                        }
                    }
                }
                FramerState::Fields {
                    ref mut kind,
                    ref mut pos,
                    ref mut remaining,
                    ref mut awaiting_end,
                } => {
                    while *remaining > 0 {
                        let field_end = match *awaiting_end {
                            Some(end) => end,
                            None => {
                                let Some(rel) = buf[*pos..].iter().position(|&b| b == b'\n') else {
                                    if buf.len() - *pos > MAX_LENGTH_LINE_BYTES {
                                        return FrameStatus::Malformed(MalformedKind::LengthLine(
                                            *pos,
                                        ));
                                    }
                                    return FrameStatus::NeedMore;
                                };
                                let line_len = rel + 1;
                                if line_len > MAX_LENGTH_LINE_BYTES {
                                    return FrameStatus::Malformed(MalformedKind::LengthLine(*pos));
                                }
                                let line_bytes = &buf[*pos..*pos + rel];
                                let len_line_end = *pos + line_len;
                                let len_line_with_nl = &buf[*pos..len_line_end];
                                let size = match *kind {
                                    FieldKind::Snapshot { .. }
                                    | FieldKind::DialogueSnapshot { .. } => {
                                        protocol::parse_canonical_len(len_line_with_nl)
                                            .filter(|&n| n <= MAX_SNAPSHOT_FIELD_BYTES)
                                    }
                                    FieldKind::DialogueUtf8 {
                                        ref mut total_bytes,
                                    } => {
                                        let Some(size) =
                                            protocol::parse_canonical_len(len_line_with_nl)
                                        else {
                                            return FrameStatus::Malformed(MalformedKind::Body);
                                        };
                                        let Some(new_total) = total_bytes
                                            .checked_add(size)
                                            .filter(|&n| n <= protocol::MAX_DIALOGUE_BODY_BYTES)
                                        else {
                                            return FrameStatus::Malformed(MalformedKind::Body);
                                        };
                                        *total_bytes = new_total;
                                        Some(size)
                                    }
                                    FieldKind::Filesystem { .. } => std::str::from_utf8(line_bytes)
                                        .ok()
                                        .and_then(|s| s.trim_end().parse::<usize>().ok())
                                        .filter(|&n| n <= MAX_FS_FIELD_BYTES),
                                    FieldKind::Abbreviation {
                                        ref mut total_bytes,
                                    } => {
                                        let Some(size) = std::str::from_utf8(line_bytes)
                                            .ok()
                                            .and_then(|s| s.trim().parse::<usize>().ok())
                                        else {
                                            return FrameStatus::Malformed(MalformedKind::Body);
                                        };
                                        let Some(new_total) = total_bytes
                                            .checked_add(size)
                                            .filter(|&n| n <= MAX_ABBR_TOTAL_BYTES)
                                        else {
                                            return FrameStatus::Malformed(MalformedKind::Body);
                                        };
                                        *total_bytes = new_total;
                                        Some(size)
                                    }
                                };
                                let Some(size) = size else {
                                    return FrameStatus::Malformed(MalformedKind::Body);
                                };
                                let Some(end) = len_line_end
                                    .checked_add(size)
                                    .and_then(|n| n.checked_add(1))
                                else {
                                    return FrameStatus::Malformed(MalformedKind::Body);
                                };
                                *pos = len_line_end;
                                *awaiting_end = Some(end);
                                end
                            }
                        };
                        if field_end > buf.len() {
                            return FrameStatus::NeedMore;
                        }
                        if buf[field_end - 1] != b'\n' {
                            return FrameStatus::Malformed(MalformedKind::Body);
                        }
                        let payload = &buf[*pos..field_end - 1];
                        match *kind {
                            FieldKind::Snapshot { .. } | FieldKind::DialogueSnapshot { .. } => {}
                            FieldKind::Filesystem {
                                ref mut field_index,
                                ref mut relative_cwd,
                            } => {
                                if payload.contains(&0) || std::str::from_utf8(payload).is_err() {
                                    return FrameStatus::Malformed(MalformedKind::Body);
                                }
                                if *field_index == 0 && !payload.starts_with(b"/") {
                                    *relative_cwd = true;
                                }
                                *field_index += 1;
                            }
                            FieldKind::Abbreviation { .. } | FieldKind::DialogueUtf8 { .. } => {
                                if std::str::from_utf8(payload).is_err() {
                                    return FrameStatus::Malformed(MalformedKind::Body);
                                }
                            }
                        }
                        *pos = field_end;
                        *awaiting_end = None;
                        *remaining -= 1;
                    }
                    let next_pos = *pos;
                    match *kind {
                        FieldKind::Abbreviation { .. } | FieldKind::DialogueUtf8 { .. } => {
                            return FrameStatus::Complete {
                                request_end: next_pos,
                            };
                        }
                        FieldKind::DialogueSnapshot { next_fields } => {
                            if next_fields == 0 {
                                return FrameStatus::Complete {
                                    request_end: next_pos,
                                };
                            }
                            self.state = FramerState::Fields {
                                kind: FieldKind::DialogueUtf8 { total_bytes: 0 },
                                pos: next_pos,
                                remaining: next_fields,
                                awaiting_end: None,
                            };
                        }
                        FieldKind::Snapshot {
                            filesystem_next: true,
                        } => {
                            self.state = FramerState::Fields {
                                kind: FieldKind::Filesystem {
                                    field_index: 0,
                                    relative_cwd: false,
                                },
                                pos: next_pos,
                                remaining: 3,
                                awaiting_end: None,
                            };
                        }
                        FieldKind::Snapshot {
                            filesystem_next: false,
                        } => {
                            self.state = FramerState::PrefixLine {
                                pos: next_pos,
                                line_start: next_pos,
                            };
                        }
                        FieldKind::Filesystem { relative_cwd, .. } => {
                            if relative_cwd {
                                return FrameStatus::Malformed(MalformedKind::Body);
                            }
                            self.state = FramerState::PrefixLine {
                                pos: next_pos,
                                line_start: next_pos,
                            };
                        }
                    }
                }
                FramerState::PrefixLine {
                    ref mut pos,
                    line_start,
                } => {
                    let Some(rel) = buf[*pos..].iter().position(|&b| b == b'\n') else {
                        *pos = buf.len();
                        if buf.len() - line_start > MAX_HEADER_BYTES {
                            return FrameStatus::Malformed(MalformedKind::Prefix);
                        }
                        return FrameStatus::NeedMore;
                    };
                    let next_pos = *pos + rel + 1;
                    if next_pos - line_start > MAX_HEADER_BYTES
                        || std::str::from_utf8(&buf[line_start..next_pos]).is_err()
                    {
                        return FrameStatus::Malformed(MalformedKind::Prefix);
                    }
                    self.state = FramerState::Candidates {
                        scan_pos: next_pos,
                        line_start: next_pos,
                        candidate_bytes: 0,
                    };
                }
                FramerState::Candidates {
                    ref mut scan_pos,
                    ref mut line_start,
                    ref mut candidate_bytes,
                } => {
                    while let Some(rel) = buf[*scan_pos..].iter().position(|&b| b == b'\n') {
                        let line_end = *scan_pos + rel + 1;
                        let line = &buf[*line_start..line_end];
                        if is_end_line_bytes(line) {
                            return FrameStatus::Complete {
                                request_end: line_end,
                            };
                        }
                        if std::str::from_utf8(line).is_err() {
                            return FrameStatus::Malformed(MalformedKind::Body);
                        }
                        *candidate_bytes += line.len();
                        if *candidate_bytes > MAX_CANDIDATE_BYTES {
                            return FrameStatus::OversizedCandidates {
                                tail_offset: line_end,
                                mid_line: false,
                            };
                        }
                        *line_start = line_end;
                        *scan_pos = line_end;
                    }
                    *scan_pos = buf.len();
                    let partial_len = buf.len() - *line_start;
                    if partial_len > MAX_END_LINE_BYTES
                        && *candidate_bytes + partial_len > MAX_CANDIDATE_BYTES
                    {
                        return FrameStatus::OversizedCandidates {
                            tail_offset: buf.len(),
                            mid_line: true,
                        };
                    }
                    return FrameStatus::NeedMore;
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrainStatus {
    NeedMore,
    Done,
}

#[derive(Debug, Default)]
struct OversizedDrainer {
    line_prefix: [u8; 4],
    line_len: usize,
    drained_bytes: usize,
}

impl OversizedDrainer {
    fn from_tail(tail: &[u8], mid_line: bool) -> (Self, DrainStatus) {
        let mut drainer = if mid_line {
            Self {
                line_prefix: [0; 4],
                line_len: 5,
                drained_bytes: 0,
            }
        } else {
            Self::default()
        };
        let status = drainer.feed(tail);
        (drainer, status)
    }

    fn feed(&mut self, chunk: &[u8]) -> DrainStatus {
        for &byte in chunk {
            self.drained_bytes += 1;
            if byte == b'\n' {
                let is_end = (self.line_len == 3 && &self.line_prefix[..3] == b"END")
                    || (self.line_len == 4 && &self.line_prefix == b"END\r");
                self.line_len = 0;
                if is_end {
                    return DrainStatus::Done;
                }
            } else {
                if self.line_len < self.line_prefix.len() {
                    self.line_prefix[self.line_len] = byte;
                }
                self.line_len = self.line_len.saturating_add(1);
            }
            if self.drained_bytes >= MAX_OVERSIZED_DRAIN_BYTES {
                return DrainStatus::Done;
            }
        }
        DrainStatus::NeedMore
    }
}

fn is_end_line_bytes(line: &[u8]) -> bool {
    line == b"END\n" || line == b"END\r\n"
}

fn accept_nonblocking(listener: &UnixListener) -> io::Result<UnixStream> {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::FromRawFd;
        let fd = unsafe {
            libc::accept4(
                listener.as_raw_fd(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            )
        };
        if fd < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(unsafe { UnixStream::from_raw_fd(fd) })
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let (stream, _) = listener.accept()?;
        stream.set_nonblocking(true)?;
        Ok(stream)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestOutcome {
    Respond,
    Shutdown,
    HandedOff,
}

enum WriteProgress {
    Complete,
    Pending(usize),
    Failed,
}

fn try_write_nonblocking(stream: &mut UnixStream, buf: &[u8], mut offset: usize) -> WriteProgress {
    while offset < buf.len() {
        match stream.write(&buf[offset..]) {
            Ok(0) => return WriteProgress::Failed,
            Ok(n) => offset += n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                return WriteProgress::Pending(offset);
            }
            Err(_) => return WriteProgress::Failed,
        }
    }
    WriteProgress::Complete
}

fn flush_shutdown_response(mut stream: UnixStream, buf: &[u8]) {
    if buf.is_empty() {
        return;
    }
    if let WriteProgress::Pending(offset) = try_write_nonblocking(&mut stream, buf, 0) {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
        let _ = stream.write_all(&buf[offset..]);
    }
}

struct ReadingConn {
    stream: UnixStream,
    buf: Vec<u8>,
    framer: RequestFramer,
    deadline: Instant,
}

enum PendingConn {
    Reading(ReadingConn),
    Draining {
        stream: UnixStream,
        drainer: OversizedDrainer,
        deadline: Instant,
    },
    Writing {
        stream: UnixStream,
        buf: Vec<u8>,
        offset: usize,
        deadline: Instant,
    },
}

fn shrink_reusable_buf(buf: &mut Vec<u8>) {
    buf.clear();
    if buf.capacity() > REUSABLE_BUF_MAX_RETAIN {
        *buf = Vec::with_capacity(REUSABLE_BUF_CAP);
    }
}

fn start_write(mut stream: UnixStream, bytes: &[u8], now: Instant) -> Option<PendingConn> {
    if bytes.is_empty() {
        return None;
    }
    match try_write_nonblocking(&mut stream, bytes, 0) {
        WriteProgress::Complete | WriteProgress::Failed => None,
        WriteProgress::Pending(offset) => Some(PendingConn::Writing {
            stream,
            buf: bytes[offset..].to_vec(),
            offset: 0,
            deadline: now + IO_TIMEOUT,
        }),
    }
}

fn finish_outcome(
    stream: UnixStream,
    outcome: RequestOutcome,
    response_buf: &[u8],
    now: Instant,
) -> (Option<PendingConn>, bool) {
    match outcome {
        RequestOutcome::HandedOff => (None, false),
        RequestOutcome::Shutdown => {
            flush_shutdown_response(stream, response_buf);
            (None, true)
        }
        RequestOutcome::Respond => (start_write(stream, response_buf, now), false),
    }
}

fn step_oversized_drain(
    mut stream: UnixStream,
    mut drainer: OversizedDrainer,
    read_scratch: &mut [u8],
    mut deadline: Instant,
    now: Instant,
) -> Option<PendingConn> {
    loop {
        match stream.read(read_scratch) {
            Ok(0) => break,
            Ok(n) => {
                deadline = now + IO_TIMEOUT;
                if drainer.feed(&read_scratch[..n]) == DrainStatus::Done {
                    break;
                }
                if n < read_scratch.len() {
                    return Some(PendingConn::Draining {
                        stream,
                        drainer,
                        deadline,
                    });
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                return if now >= deadline {
                    None
                } else {
                    Some(PendingConn::Draining {
                        stream,
                        drainer,
                        deadline,
                    })
                };
            }
            Err(_) => return None,
        }
    }

    start_write(stream, PAYLOAD_TOO_LARGE_ERROR, now)
}

impl PendingConn {
    fn fd(&self) -> libc::c_int {
        match self {
            Self::Reading(conn) => conn.stream.as_raw_fd(),
            Self::Draining { stream, .. } | Self::Writing { stream, .. } => stream.as_raw_fd(),
        }
    }

    fn events(&self) -> libc::c_short {
        match self {
            Self::Reading(_) | Self::Draining { .. } => libc::POLLIN,
            Self::Writing { .. } => libc::POLLOUT,
        }
    }

    fn deadline(&self) -> Instant {
        match self {
            Self::Reading(conn) => conn.deadline,
            Self::Draining { deadline, .. } | Self::Writing { deadline, .. } => *deadline,
        }
    }
}

struct AsyncSupplyResult {
    job_id: u64,
    listing: Result<Option<DirectoryListing>, CollectionError>,
}

/// Guarantees that every submitted async job notifies the daemon event loop
/// even if the `WorkerPool` drops the closure on cancellation, superseding,
/// or a worker panic.
struct NotifyOnDrop {
    tx: Option<mpsc::Sender<AsyncSupplyResult>>,
    wake: WakeNotifier,
    job_id: u64,
}

impl NotifyOnDrop {
    fn send(&mut self, listing: Result<Option<DirectoryListing>, CollectionError>) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(AsyncSupplyResult {
                job_id: self.job_id,
                listing,
            });
            self.wake.notify();
        }
    }

    fn finish(mut self, listing: Result<Option<DirectoryListing>, CollectionError>) {
        self.send(listing);
    }
}

impl Drop for NotifyOnDrop {
    fn drop(&mut self) {
        self.send(Err(CollectionError::Cancelled));
    }
}

struct InFlightSupply {
    stream: UnixStream,
    prepared: PreparedSupply,
    dir_path: PathBuf,
    deadline: Instant,
}

struct AsyncWorkerRuntime {
    pool: WorkerPool,
    wake: WakePipe,
    tx: mpsc::Sender<AsyncSupplyResult>,
    rx: mpsc::Receiver<AsyncSupplyResult>,
    next_job_id: u64,
    in_flight: HashMap<u64, InFlightSupply>,
}

impl AsyncWorkerRuntime {
    fn new() -> io::Result<Self> {
        let wake = WakePipe::new()?;
        let pool = WorkerPool::try_default_pool()?;
        let (tx, rx) = mpsc::channel();
        Ok(Self {
            pool,
            wake,
            tx,
            rx,
            next_job_id: 1,
            in_flight: HashMap::new(),
        })
    }

    /// Cancel and immediately wake the event loop for any in-flight offloaded
    /// supply belonging to `session_id` (optionally bounded by `max_seq`).
    fn cancel_session_jobs(&self, session_id: &str, max_seq: Option<u64>) {
        let mut woke = false;
        for (&job_id, job) in &self.in_flight {
            if job.prepared.session_id() == session_id
                && max_seq.is_none_or(|limit| job.prepared.seq() <= limit)
            {
                job.prepared.pending.cancel_token.cancel();
                let _ = self.tx.send(AsyncSupplyResult {
                    job_id,
                    listing: Err(CollectionError::Cancelled),
                });
                woke = true;
            }
        }
        if woke {
            self.wake.notifier().notify();
        }
    }

    fn shutdown(&mut self) {
        for (_, job) in self.in_flight.drain() {
            job.prepared.pending.cancel_token.cancel();
        }
        self.pool.shutdown();
    }
}

fn reply_error(mut writer: impl Write, msg: impl std::fmt::Display) {
    let _ = writeln!(writer, "ERROR {msg}");
    let _ = writer.flush();
}

fn write_instruction_or_error(
    mut writer: impl Write,
    instruction: &EngineInstruction,
    buffer: Option<&str>,
) {
    if let Err(err) = protocol::write_engine_instruction(&mut writer, instruction, buffer) {
        warn!(error = %err, "failed to encode engine instruction");
        reply_error(writer, "internal encoding error");
    }
}

struct DaemonServer {
    config: Config,
    config_gen: u64,
    theme: Theme,
    key_bindings: KeyBindings,
    config_reloader: Option<ConfigReloader>,
    socket_path: PathBuf,
    fuzzy: Option<FuzzyMatcher>,
    candidate_cache: CandidateCache,
    directory_cache: DirectoryListingCache,
    active_popups: ActivePopupCache,
    abbreviation_sessions: HashMap<String, crate::abbreviation::EditingSession>,
    dialogues: DialogueManager,
    async_runtime: Option<AsyncWorkerRuntime>,
    workers: Vec<std::thread::JoinHandle<()>>,
}

impl DaemonServer {
    fn new(socket_path: PathBuf) -> Self {
        let config = Config::default();
        let theme = config.theme();
        let key_bindings = config.key_bindings();
        let mut server = Self {
            config,
            config_gen: 1,
            theme,
            key_bindings,
            config_reloader: config_path().map(ConfigReloader::new),
            socket_path,
            fuzzy: Some(FuzzyMatcher::new()),
            candidate_cache: CandidateCache::default(),
            directory_cache: DirectoryListingCache::default(),
            active_popups: ActivePopupCache::new(ACTIVE_POPUP_MAX_ENTRIES),
            abbreviation_sessions: HashMap::new(),
            dialogues: DialogueManager::default(),
            async_runtime: None,
            workers: Vec::new(),
        };
        server.maybe_reload_config();
        server
    }
}

/// Run a single complete session over arbitrary Read/Write streams.
///
/// Used by the subprocess fallback path where the shell communicates
/// via stdin/stdout using the same text protocol as the daemon.
#[allow(clippy::too_many_arguments)]
pub fn run_stdio_complete<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    prefix: String,
    cursor_row: u16,
    cursor_col: u16,
    term_cols: u16,
    term_rows: u16,
    command_position: bool,
    command_context: Option<String>,
    accept_single: bool,
    shift_tab_sequence: Option<Vec<u8>>,
    prev_popup_row: Option<u16>,
    prev_popup_height: Option<u16>,
    tsv: &str,
    filesystem: Vec<Candidate>,
) {
    let config = Config::load();
    let theme = config.theme();
    let key_bindings = config.key_bindings();
    let mut server = DaemonServer {
        config,
        config_gen: 1,
        theme,
        key_bindings,
        config_reloader: None,
        socket_path: PathBuf::new(),
        fuzzy: Some(FuzzyMatcher::new()),
        candidate_cache: CandidateCache::default(),
        directory_cache: DirectoryListingCache::default(),
        active_popups: ActivePopupCache::new(ACTIVE_POPUP_MAX_ENTRIES),
        abbreviation_sessions: HashMap::new(),
        dialogues: DialogueManager::default(),
        async_runtime: None,
        workers: Vec::new(),
    };
    let params = CompleteParams {
        filesystem: filesystem.into(),
        prefix,
        cursor_row,
        cursor_col,
        term_cols,
        term_rows,
        prev_popup_row,
        prev_popup_height,
        command_position,
        command_context,
        accept_single,
        reuse_popup: false,
        shift_tab_sequence,
    };
    let parsed: Arc<[Candidate]> = Arc::from(Candidate::parse_lines_dedup(tsv));
    server.handle_complete_parsed(reader, writer, params, &parsed);
}

pub fn start() -> io::Result<()> {
    init_tracing();

    let socket_path = protocol::socket_path();
    info!(socket_path = %socket_path.display(), "starting daemon");

    // Clean up stale socket
    if socket_path.exists() {
        if UnixStream::connect(&socket_path).is_ok() {
            warn!(socket_path = %socket_path.display(), "daemon already running");
            return Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                "daemon already running",
            ));
        }
        fs::remove_file(&socket_path)?;
    }

    if let Some(parent) = socket_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let listener = UnixListener::bind(&socket_path)?;

    fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600))?;

    let mut server = DaemonServer::new(socket_path);
    server.serve(listener)?;
    info!(socket_path = %server.socket_path.display(), "daemon stopped");
    Ok(())
}

pub fn stop() -> io::Result<()> {
    crate::lifecycle::stop()
}

pub fn status() -> bool {
    let socket_path = protocol::socket_path();
    let Ok(stream) = UnixStream::connect(&socket_path) else {
        return false;
    };
    let mut writer = &stream;
    if writer.write_all(&Request::Ping.serialize()).is_err() {
        return false;
    }
    let mut reader = BufReader::new(&stream);
    Response::deserialize(&mut reader).is_ok()
}

fn accept_slots_available(pending_len: usize, in_flight_len: usize, accepted: usize) -> bool {
    accepted < MAX_ACCEPTS_PER_POLL && pending_len + in_flight_len < MAX_PENDING_CONNS
}

fn compute_poll_timeout_ms(deadlines: impl Iterator<Item = Instant>, now: Instant) -> libc::c_int {
    let Some(earliest) = deadlines.min() else {
        return -1;
    };
    let remaining = earliest.saturating_duration_since(now);
    if remaining.is_zero() {
        0
    } else {
        remaining.as_millis().clamp(1, i32::MAX as u128) as libc::c_int
    }
}

fn should_drain_async(wake_revents: libc::c_short, has_in_flight: bool) -> bool {
    (wake_revents & libc::POLLIN) != 0 || has_in_flight
}

impl DaemonServer {
    fn invalidate_snapshots(&mut self, context_key: Option<&str>, popup_key: Option<&str>) {
        if let Some(key) = context_key {
            self.candidate_cache.remove(key);
        }
        if let Some(key) = popup_key {
            self.active_popups.remove(key);
        }
    }

    fn with_engine_ctx<R>(&mut self, f: impl FnOnce(&mut EngineContext<'_>) -> R) -> R {
        let mut fuzzy = self.fuzzy.take().unwrap_or_default();
        let result = {
            let mut ctx = EngineContext {
                config: &self.config,
                theme: &self.theme,
                fuzzy: &mut fuzzy,
                cache: &mut self.candidate_cache,
                directory_cache: &mut self.directory_cache,
                dialogues: &mut self.dialogues,
            };
            f(&mut ctx)
        };
        self.fuzzy = Some(fuzzy);
        result
    }

    fn get_cached_entry(
        &mut self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
    ) -> Option<CandidateCacheEntry> {
        self.candidate_cache
            .lookup(context_key, session_id, current_prefix, 0)
    }

    /// Rescues candidates when the user typed past a name (`README.mdx` for `README.md`).
    fn overshoot_rescue_candidates(
        &self,
        context_key: &str,
        session_id: &str,
        current_prefix: &str,
    ) -> Arc<[Candidate]> {
        let rescued =
            self.candidate_cache
                .overshoot_rescue(context_key, session_id, current_prefix, 0);
        debug!(context_key, rescued = rescued.len(), "overshoot rescue");
        Arc::from(rescued)
    }

    #[cfg(test)]
    fn get_cached_tsv(&mut self, context_key: &str, current_prefix: &str) -> Option<String> {
        let entry = self.get_cached_entry(context_key, "", current_prefix)?;
        let mut out = String::new();
        for c in entry.candidates.iter() {
            out.push_str(&c.text);
            if !c.description.is_empty() || !c.kind.is_empty() {
                out.push('\t');
                out.push_str(&c.description);
                if !c.kind.is_empty() {
                    out.push('\t');
                    out.push_str(&c.kind);
                }
            }
            out.push('\n');
        }
        Some(out)
    }

    #[cfg(test)]
    fn store_cached_tsv(
        &mut self,
        context_key: &str,
        source_prefix: String,
        tsv: String,
        filesystem: Arc<[Candidate]>,
    ) {
        let reuse_hash = stable_hash_text(&tsv);
        let parsed: Arc<[Candidate]> = Arc::from(Candidate::parse_lines_dedup(&tsv));
        self.candidate_cache.store(
            context_key,
            CacheStoreEntry {
                session_id: String::new(),
                session_epoch: 0,
                source_prefix,
                candidates: parsed,
                filesystem,
                reuse_hash,
                reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
            },
        );
    }

    #[cfg(test)]
    fn store_active_popup(
        &mut self,
        popup_key: &str,
        prefix: String,
        tsv: String,
        filesystem: Arc<[Candidate]>,
    ) {
        let parsed: Arc<[Candidate]> = Arc::from(Candidate::parse_lines_dedup(&tsv));
        self.active_popups
            .store(popup_key, prefix, parsed, filesystem);
    }

    fn maybe_reload_config(&mut self) {
        let Some(reloader) = self.config_reloader.as_mut() else {
            return;
        };
        match reloader.reload() {
            Ok(Some(config)) => {
                self.theme = config.theme();
                self.key_bindings = config.key_bindings();
                self.config = config;
                self.config_gen = self.config_gen.saturating_add(1);
                info!(config_gen = self.config_gen, "reloaded config");
            }
            Ok(None) => {}
            Err(error) => warn!(%error, "failed to reload config; keeping previous settings"),
        }
    }

    fn abbreviation_event(
        &mut self,
        key: &str,
        event: protocol::AbbreviationObservation<'_>,
    ) -> Option<TextCompleteResult> {
        use protocol::AbbreviationObservation as Event;
        self.maybe_reload_config();
        if !self.config.expand_abbreviation_on_enter && !self.config.expand_abbreviation_on_space {
            self.abbreviation_sessions.remove(key);
            return None;
        }
        if matches!(event, Event::Reset) {
            if self.abbreviation_sessions.len() >= 128
                && !self.abbreviation_sessions.contains_key(key)
                && let Some(oldest) = self.abbreviation_sessions.keys().next().cloned()
            {
                self.abbreviation_sessions.remove(&oldest);
            }
            self.abbreviation_sessions
                .insert(key.to_owned(), Default::default());
            return None;
        }
        // Unknown sessions (restart or eviction) cannot reinterpret a prior choice.
        let session = self.abbreviation_sessions.get_mut(key)?;
        match event {
            Event::Select {
                edit_start,
                applied,
                head,
                head_start,
            } => session.select(edit_start, applied, head, head_start),
            Event::Space {
                buffer,
                head,
                target,
            } => {
                session.observe(head);
                return crate::abbreviation::expand_space_line(
                    &self.config,
                    buffer,
                    target.as_ref(),
                    session,
                );
            }
            Event::Accept {
                buffer,
                head,
                target,
            } => {
                session.observe(head);
                let result = crate::abbreviation::expand_enter_line(
                    &self.config,
                    buffer,
                    target.as_ref(),
                    session,
                );
                self.abbreviation_sessions.remove(key);
                if result.as_ref().is_some_and(|result| !result.execute) {
                    // The adapter reports the prepared command's native word
                    // identity after applying the literal placeholder edit.
                    self.abbreviation_sessions
                        .insert(key.to_owned(), Default::default());
                }
                return result;
            }
            Event::Reset => unreachable!(),
        }
        None
    }

    fn abandon_framer(&mut self, framer: &RequestFramer) {
        if let Some(key) = framer.abbreviation_key() {
            self.abbreviation_sessions.remove(key);
        }
    }

    fn drop_pending_conn(&mut self, conn: PendingConn) {
        if let PendingConn::Reading(conn) = conn {
            self.abandon_framer(&conn.framer);
        }
    }

    fn drain_async_results(
        &mut self,
        now: Instant,
        pending: &mut Vec<PendingConn>,
        response_buf: &mut Vec<u8>,
    ) {
        let mut completed = Vec::new();
        let mut expired_jobs = Vec::new();
        if let Some(rt) = self.async_runtime.as_mut() {
            rt.wake.drain();
            while let Ok(done) = rt.rx.try_recv() {
                if let Some(job) = rt.in_flight.remove(&done.job_id) {
                    if now >= job.deadline {
                        let was_cancelled = job.prepared.pending.cancel_token.is_cancelled();
                        job.prepared.pending.cancel_token.cancel();
                        expired_jobs.push((job, was_cancelled));
                    } else {
                        completed.push((job, done.listing));
                    }
                }
            }
            let expired_ids: Vec<u64> = rt
                .in_flight
                .iter()
                .filter_map(|(&id, job)| (now >= job.deadline).then_some(id))
                .collect();
            for id in expired_ids {
                if let Some(job) = rt.in_flight.remove(&id) {
                    let was_cancelled = job.prepared.pending.cancel_token.is_cancelled();
                    job.prepared.pending.cancel_token.cancel();
                    expired_jobs.push((job, was_cancelled));
                }
            }
        }
        for (job, was_cancelled) in expired_jobs {
            let reply: &[u8] = if was_cancelled
                || !self
                    .dialogues
                    .is_seq_current(job.prepared.session_id(), job.prepared.seq())
            {
                b"NOTHING\n"
            } else {
                b"CLEAR\n"
            };
            if let Some(next) = start_write(job.stream, reply, now) {
                pending.push(next);
            }
        }
        for (job, listing_res) in completed {
            response_buf.clear();
            let buffer_for_edit = job.prepared.pending.ask.lexical.buffer.clone();
            let dir_path = job.dir_path;
            let prepared = job.prepared;
            let instruction = self
                .with_engine_ctx(|ctx| finish_supply(ctx, prepared, Some((dir_path, listing_res))));
            write_instruction_or_error(&mut *response_buf, &instruction, Some(&buffer_for_edit));
            if let Some(next) = start_write(job.stream, response_buf, now) {
                pending.push(next);
            }
            shrink_reusable_buf(response_buf);
        }
    }

    fn step_polled_connections(
        &mut self,
        polled_fds: &[libc::pollfd],
        pending: &mut Vec<PendingConn>,
        now: Instant,
        read_scratch: &mut [u8],
        response_buf: &mut Vec<u8>,
    ) -> bool {
        for i in (0..polled_fds.len()).rev() {
            let revents = polled_fds[i].revents;
            if revents == 0 {
                if now >= pending[i].deadline() {
                    let expired = pending.swap_remove(i);
                    self.drop_pending_conn(expired);
                }
                continue;
            }

            let conn = pending.swap_remove(i);
            let (next_conn, shutdown) =
                self.step_pending_conn(conn, revents, now, read_scratch, response_buf);
            if let Some(conn) = next_conn {
                pending.push(conn);
            }
            shrink_reusable_buf(response_buf);
            if shutdown {
                info!("shutdown requested");
                return true;
            }
        }
        false
    }

    fn serve(&mut self, listener: UnixListener) -> io::Result<()> {
        listener.set_nonblocking(true)?;
        let listener_fd = listener.as_raw_fd();
        self.async_runtime = Some(AsyncWorkerRuntime::new()?);
        let wake_fd = self
            .async_runtime
            .as_ref()
            .expect("initialized")
            .wake
            .read_raw_fd();

        let mut read_scratch = vec![0u8; READ_SCRATCH_BYTES];
        let mut response_buf = Vec::with_capacity(REUSABLE_BUF_CAP);
        let mut poll_fds: Vec<libc::pollfd> = Vec::with_capacity(2 + MAX_PENDING_CONNS);
        let mut pending: Vec<PendingConn> = Vec::new();
        let mut shutting_down = false;
        let mut exit_err: Option<io::Error> = None;

        while !shutting_down {
            let in_flight_count = self
                .async_runtime
                .as_ref()
                .map_or(0, |rt| rt.in_flight.len());
            poll_fds.clear();
            poll_fds.push(libc::pollfd {
                fd: wake_fd,
                events: libc::POLLIN,
                revents: 0,
            });
            let accept_enabled = accept_slots_available(pending.len(), in_flight_count, 0);
            if accept_enabled {
                poll_fds.push(libc::pollfd {
                    fd: listener_fd,
                    events: libc::POLLIN,
                    revents: 0,
                });
            }
            let polled_pending_len = pending.len();
            for conn in &pending {
                poll_fds.push(libc::pollfd {
                    fd: conn.fd(),
                    events: conn.events(),
                    revents: 0,
                });
            }

            let in_flight_deadline = self
                .async_runtime
                .as_ref()
                .and_then(|rt| rt.in_flight.values().map(|j| j.deadline).min());
            let dialogue_expiry = self.dialogues.nearest_pending_expiry();
            let timeout_ms = compute_poll_timeout_ms(
                pending
                    .iter()
                    .map(|c| c.deadline())
                    .chain(in_flight_deadline)
                    .chain(dialogue_expiry),
                Instant::now(),
            );

            let ready = unsafe {
                libc::poll(
                    poll_fds.as_mut_ptr(),
                    poll_fds.len() as libc::nfds_t,
                    timeout_ms,
                )
            };
            if ready < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                exit_err = Some(err);
                break;
            }

            let now = Instant::now();
            self.dialogues.reap_expired(now);

            let pending_fd_offset = 1 + usize::from(accept_enabled);
            if self.step_polled_connections(
                &poll_fds[pending_fd_offset..pending_fd_offset + polled_pending_len],
                &mut pending,
                now,
                &mut read_scratch,
                &mut response_buf,
            ) {
                break;
            }

            if should_drain_async(poll_fds[0].revents, in_flight_deadline.is_some()) {
                self.drain_async_results(now, &mut pending, &mut response_buf);
            }

            if accept_enabled {
                let listener_revents = poll_fds[1].revents;
                if (listener_revents & (libc::POLLERR | libc::POLLNVAL)) != 0 {
                    warn!(
                        revents = listener_revents,
                        "listener poll error; stopping daemon"
                    );
                    break;
                }
                if (listener_revents & libc::POLLIN) != 0 {
                    let accept_now = Instant::now();
                    let mut accepted = 0;
                    while accept_slots_available(
                        pending.len(),
                        self.async_runtime
                            .as_ref()
                            .map_or(0, |rt| rt.in_flight.len()),
                        accepted,
                    ) {
                        match accept_nonblocking(&listener) {
                            Ok(stream) => {
                                accepted += 1;
                                let (next_conn, shutdown) = self.handle_accepted_stream(
                                    stream,
                                    accept_now,
                                    &mut read_scratch,
                                    &mut response_buf,
                                );
                                if let Some(conn) = next_conn {
                                    pending.push(conn);
                                }
                                shrink_reusable_buf(&mut response_buf);
                                if shutdown {
                                    info!("shutdown requested");
                                    shutting_down = true;
                                    break;
                                }
                            }
                            Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                            Err(e) => {
                                warn!(error = %e, "accept error");
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Keep the listener open until its path is removed. A concurrent direct
        // start must not mistake our socket for a stale one, bind a replacement,
        // and then have that replacement unlinked by this shutdown.
        if !self.socket_path.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.socket_path);
        }
        drop(listener);
        drop(pending);
        if let Some(mut rt) = self.async_runtime.take() {
            rt.shutdown();
        }
        // Release the listener for the replacement while existing popup sockets
        // finish on this process. Returning from main would terminate their threads.
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
        match exit_err {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    fn dispatch_frame(
        &mut self,
        stream: UnixStream,
        status: FrameStatus,
        bytes: &[u8],
        framer: &mut RequestFramer,
        now: Instant,
        response_buf: &mut Vec<u8>,
    ) -> (Option<PendingConn>, bool) {
        match status {
            FrameStatus::Complete { request_end } => {
                let (req_bytes, trailing) = bytes.split_at(request_end);
                let outcome = self.handle_buffered_request(
                    req_bytes,
                    trailing,
                    framer.take_parsed_header(),
                    &stream,
                    response_buf,
                );
                finish_outcome(stream, outcome, response_buf, now)
            }
            FrameStatus::Malformed(MalformedKind::Header) => {
                (start_write(stream, b"ERROR unknown request\n", now), false)
            }
            FrameStatus::Malformed(MalformedKind::Prefix) => {
                (start_write(stream, b"ERROR invalid prefix\n", now), false)
            }
            FrameStatus::Malformed(MalformedKind::Body) => {
                let outcome = self.handle_buffered_request(
                    bytes,
                    &[],
                    framer.take_parsed_header(),
                    &stream,
                    response_buf,
                );
                finish_outcome(stream, outcome, response_buf, now)
            }
            FrameStatus::Malformed(MalformedKind::LengthLine(pos)) => {
                let outcome = self.handle_buffered_request(
                    &bytes[..pos],
                    &[],
                    framer.take_parsed_header(),
                    &stream,
                    response_buf,
                );
                finish_outcome(stream, outcome, response_buf, now)
            }
            FrameStatus::OversizedCandidates {
                tail_offset,
                mid_line,
            } => {
                let (drainer, drain_status) =
                    OversizedDrainer::from_tail(&bytes[tail_offset..], mid_line);
                let next = match drain_status {
                    DrainStatus::Done => start_write(stream, PAYLOAD_TOO_LARGE_ERROR, now),
                    DrainStatus::NeedMore => Some(PendingConn::Draining {
                        stream,
                        drainer,
                        deadline: now + IO_TIMEOUT,
                    }),
                };
                (next, false)
            }
            FrameStatus::NeedMore => unreachable!("dispatch_frame called with NeedMore"),
        }
    }

    fn pump_reading(
        &mut self,
        mut conn: ReadingConn,
        now: Instant,
        read_scratch: &mut [u8],
        response_buf: &mut Vec<u8>,
    ) -> (Option<PendingConn>, bool) {
        loop {
            match conn.stream.read(read_scratch) {
                Ok(0) => {
                    if conn.buf.is_empty() {
                        self.abandon_framer(&conn.framer);
                        return (None, false);
                    }
                    let outcome = self.handle_buffered_request(
                        &conn.buf,
                        &[],
                        conn.framer.take_parsed_header(),
                        &conn.stream,
                        response_buf,
                    );
                    return finish_outcome(conn.stream, outcome, response_buf, now);
                }
                Ok(n) => {
                    conn.deadline = now + IO_TIMEOUT;
                    conn.buf.extend_from_slice(&read_scratch[..n]);
                    let status = conn.framer.advance(&conn.buf);
                    if status != FrameStatus::NeedMore {
                        return self.dispatch_frame(
                            conn.stream,
                            status,
                            &conn.buf,
                            &mut conn.framer,
                            now,
                            response_buf,
                        );
                    }
                    if n < read_scratch.len() {
                        return (Some(PendingConn::Reading(conn)), false);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    return if now >= conn.deadline {
                        self.abandon_framer(&conn.framer);
                        (None, false)
                    } else {
                        (Some(PendingConn::Reading(conn)), false)
                    };
                }
                Err(_) => {
                    self.abandon_framer(&conn.framer);
                    return (None, false);
                }
            }
        }
    }

    fn handle_accepted_stream(
        &mut self,
        mut stream: UnixStream,
        now: Instant,
        read_scratch: &mut [u8],
        response_buf: &mut Vec<u8>,
    ) -> (Option<PendingConn>, bool) {
        let mut framer = RequestFramer::new();
        let deadline = now + IO_TIMEOUT;

        loop {
            match stream.read(read_scratch) {
                Ok(0) => return (None, false),
                Ok(n) => {
                    let status = framer.advance(&read_scratch[..n]);
                    if status != FrameStatus::NeedMore {
                        return self.dispatch_frame(
                            stream,
                            status,
                            &read_scratch[..n],
                            &mut framer,
                            now,
                            response_buf,
                        );
                    }
                    let conn = ReadingConn {
                        stream,
                        buf: read_scratch[..n].to_vec(),
                        framer,
                        deadline,
                    };
                    if n < read_scratch.len() {
                        return (Some(PendingConn::Reading(conn)), false);
                    }
                    return self.pump_reading(conn, now, read_scratch, response_buf);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    return (
                        Some(PendingConn::Reading(ReadingConn {
                            stream,
                            buf: Vec::new(),
                            framer,
                            deadline,
                        })),
                        false,
                    );
                }
                Err(_) => return (None, false),
            }
        }
    }

    fn step_pending_conn(
        &mut self,
        conn: PendingConn,
        revents: libc::c_short,
        now: Instant,
        read_scratch: &mut [u8],
        response_buf: &mut Vec<u8>,
    ) -> (Option<PendingConn>, bool) {
        if revents & libc::POLLNVAL != 0 {
            self.drop_pending_conn(conn);
            return (None, false);
        }
        match conn {
            PendingConn::Reading(conn) => self.pump_reading(conn, now, read_scratch, response_buf),
            PendingConn::Draining {
                stream,
                drainer,
                deadline,
            } => {
                let next = step_oversized_drain(stream, drainer, read_scratch, deadline, now);
                (next, false)
            }
            PendingConn::Writing {
                mut stream,
                buf,
                offset,
                deadline,
            } => {
                if revents & (libc::POLLERR | libc::POLLHUP) != 0 && revents & libc::POLLOUT == 0 {
                    return (None, false);
                }
                match try_write_nonblocking(&mut stream, &buf, offset) {
                    WriteProgress::Complete | WriteProgress::Failed => (None, false),
                    WriteProgress::Pending(new_offset) => {
                        let deadline = if new_offset > offset {
                            now + IO_TIMEOUT
                        } else {
                            deadline
                        };
                        if now >= deadline {
                            (None, false)
                        } else {
                            (
                                Some(PendingConn::Writing {
                                    stream,
                                    buf,
                                    offset: new_offset,
                                    deadline,
                                }),
                                false,
                            )
                        }
                    }
                }
            }
        }
    }

    fn handle_buffered_request(
        &mut self,
        request_bytes: &[u8],
        trailing: &[u8],
        parsed_header: Option<(TextRequest, usize)>,
        stream: &UnixStream,
        response_out: &mut Vec<u8>,
    ) -> RequestOutcome {
        response_out.clear();
        if request_bytes.is_empty() {
            return RequestOutcome::Respond;
        }
        if request_bytes[0].is_ascii_alphabetic() {
            let _span = info_span!("request", protocol = "text").entered();
            let mut reader = io::Cursor::new(request_bytes);
            let parsed_request = match parsed_header {
                Some((request, header_end)) => {
                    reader.set_position(header_end as u64);
                    Some(request)
                }
                None => None,
            };
            return self.dispatch_text_request(
                &mut reader,
                response_out,
                parsed_request,
                stream,
                |_| trailing.to_vec(),
            );
        }
        let mut cursor = request_bytes;
        self.dispatch_binary_request(&mut cursor, response_out)
    }

    #[cfg(test)]
    fn handle_connection(&mut self, stream: UnixStream) -> bool {
        stream.set_read_timeout(Some(IO_TIMEOUT)).ok();
        stream.set_write_timeout(Some(IO_TIMEOUT)).ok();

        let mut reader = BufReader::new(&stream);

        // Peek at first byte to determine protocol
        let buf = match reader.fill_buf() {
            Ok(b) if !b.is_empty() => b[0],
            _ => {
                warn!("failed to peek request byte");
                return false;
            }
        };

        // Text protocol: first byte is ASCII letter
        // Binary protocol: first byte is part of u32 length (typically 0x00)
        if buf.is_ascii_alphabetic() {
            let _span = info_span!("request", protocol = "text").entered();
            return self.handle_text_connection(&mut reader, &stream);
        }

        let mut writer = &stream;
        matches!(
            self.dispatch_binary_request(&mut reader, &mut writer),
            RequestOutcome::Shutdown
        )
    }

    fn dispatch_binary_request<R: Read, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
    ) -> RequestOutcome {
        let request = match Request::deserialize(reader) {
            Ok(req) => req,
            Err(e) => {
                warn!(error = %e, "failed to deserialize binary request");
                let _ = Response::Error(format!("invalid request: {e}")).write_to(writer);
                return RequestOutcome::Respond;
            }
        };

        match request {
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
                self.maybe_reload_config();
                let _span = info_span!(
                    "render",
                    protocol = "binary",
                    prefix_len = prefix.len(),
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                    ?selected,
                    payload_bytes = candidates_tsv.len()
                )
                .entered();
                let response = self.handle_render(
                    RenderParams {
                        filesystem: Arc::default(),
                        prefix: prefix.clone(),
                        cursor_row,
                        cursor_col,
                        term_cols,
                        term_rows,
                        selected: selected.map(usize::from),
                        command_position,
                        command_context,
                    },
                    &candidates_tsv,
                );
                if let Err(e) = response.write_to(writer) {
                    warn!(error = %e, "failed to write render response");
                }
                RequestOutcome::Respond
            }
            Request::Clear {
                popup_row,
                popup_height,
                cursor_row,
            } => {
                let _span = info_span!(
                    "clear",
                    protocol = "binary",
                    popup_row,
                    popup_height,
                    cursor_row
                )
                .entered();
                let response = self.handle_clear(popup_row, popup_height, cursor_row);
                if let Err(e) = response.write_to(writer) {
                    warn!(error = %e, "failed to write clear response");
                }
                RequestOutcome::Respond
            }
            Request::Ping => {
                let _span = info_span!("ping", protocol = "binary").entered();
                if let Err(e) = (Response::Success {
                    tty_bytes: Vec::new(),
                    metadata: None,
                })
                .write_to(writer)
                {
                    warn!(error = %e, "failed to write ping response");
                }
                RequestOutcome::Respond
            }
            Request::Shutdown => {
                let _span = info_span!("shutdown", protocol = "binary").entered();
                if let Err(e) = (Response::Success {
                    tty_bytes: Vec::new(),
                    metadata: None,
                })
                .write_to(writer)
                {
                    warn!(error = %e, "failed to write shutdown response");
                }
                RequestOutcome::Shutdown
            }
        }
    }

    /// Text protocol for zsocket (zsh direct IPC, no subprocess spawn).
    ///
    /// Request format:
    ///   render <row> <col> <cols> <rows>\n
    ///   <prefix>\n
    ///   <candidates_tsv lines...>\n
    ///   END\n
    ///
    ///   complete <row> <col> <cols> <rows> [reuse_token=<id>] [shift_tab_hex=<hex>]\n
    ///   <prefix>\n
    ///   <candidates_tsv lines...>\n
    ///   END\n
    ///
    /// A verb ending in `+snapshot` (`render+snapshot`, `complete-files+snapshot`)
    /// is followed by the seven length-prefixed fields of a
    /// [`protocol::Snapshot`], before any other body.
    ///
    ///   clear <popup_row> <popup_height> <cursor_row>\n
    ///   ping\n
    ///   shutdown\n
    ///
    /// Response format (render success):
    ///   OK <popup_row> <popup_height> <cursor_row> reuse_token=<id> <tty_len>\n
    ///   <tty_bytes, exactly tty_len bytes>
    ///
    /// Response format (empty/error):
    ///   EMPTY\n
    ///   ERROR <message>\n
    ///
    /// Popup-session responses (on the persistent connection):
    ///   FRAME popup_row=<N> popup_height=<N> cursor_row=<N> <tty_len>\n<tty_bytes>
    ///   DONE <exit_code> <text>\n
    ///   APPLY chain=<0|1> execute=<0|1> restore_hex=<hex>\n
    ///     exit_code: 0=Confirm, 1=Cancel, 2=DismissWithSpace, 3=Passthrough
    ///   NONE\n
    #[cfg(test)]
    fn handle_text_connection(
        &mut self,
        reader: &mut BufReader<&UnixStream>,
        stream: &UnixStream,
    ) -> bool {
        let mut writer = io::BufWriter::new(stream);
        let outcome =
            self.dispatch_text_request(reader, &mut writer, None, stream, |r| r.buffer().to_vec());
        let _ = writer.flush();
        matches!(outcome, RequestOutcome::Shutdown)
    }

    fn dispatch_text_request<R: BufRead, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
        parsed_request: Option<TextRequest>,
        stream: &UnixStream,
        prefetched: impl FnOnce(&R) -> Vec<u8>,
    ) -> RequestOutcome {
        let request = match parsed_request {
            Some(request) => Some(request),
            None => {
                let mut header = String::new();
                let parsed = match reader.read_line(&mut header) {
                    Ok(_) => TextRequest::parse_header(header.trim_end()),
                    Err(error) => {
                        warn!(%error, "failed to read text request header");
                        None
                    }
                };
                if parsed.is_none() {
                    warn!(header = header.trim_end(), "unreadable text request");
                }
                parsed
            }
        };
        let Some(request) = request else {
            let _ = writeln!(writer, "ERROR unknown request");
            let _ = writer.flush();
            return RequestOutcome::Respond;
        };

        match request {
            TextRequest::Render(TextRenderRequest {
                filesystem,
                filesystem_options,
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                selected,
                context_key,
                snapshot,
                popup_key,
                command_position,
                command_context,
                candidates_present,
            }) => {
                self.maybe_reload_config();
                let snapshot = match read_snapshot(reader, writer, snapshot) {
                    Ok(snapshot) => snapshot,
                    Err(()) => return RequestOutcome::Respond,
                };
                let filesystem_query = if filesystem {
                    match protocol::read_filesystem_query(reader, filesystem_options) {
                        Ok(query) => Some(query),
                        Err(error) => {
                            let _ = writeln!(writer, "ERROR {error}");
                            return RequestOutcome::Respond;
                        }
                    }
                } else {
                    None
                };
                let (prefix, mut tsv_opt) =
                    match read_prefix_and_candidates(reader, writer, "render") {
                        Ok(v) => v,
                        Err(()) => return RequestOutcome::Respond,
                    };
                let context_key =
                    snapshot_cache_key(snapshot.as_ref(), context_key, &prefix, candidates_present);

                let mut file_candidates: Arc<[Candidate]> =
                    match crate::filesystem::FilesystemQuery::collect_optional_cached(
                        filesystem_query.as_ref(),
                        &mut self.directory_cache,
                        &|| false,
                    ) {
                        Ok(collection) => Arc::from(collection.candidates),
                        Err(_) => {
                            self.invalidate_snapshots(context_key.as_deref(), popup_key.as_deref());
                            let _ = writeln!(writer, "EMPTY");
                            return RequestOutcome::Respond;
                        }
                    };
                // Collected files are a candidate set of their own. With none
                // found, the request stays an explicit empty set, which may
                // still be rescued from names typed past.
                if filesystem && tsv_opt.is_none() && !file_candidates.is_empty() {
                    tsv_opt = Some(String::new());
                }
                // An explicit empty candidate set can still be completed from
                // configured abbreviations. Do not conflate it with a cache-only
                // request, which also has no TSV lines but leaves this flag unset.
                if tsv_opt.is_none() && candidates_present {
                    let rescued = context_key
                        .as_deref()
                        .map(|key| self.overshoot_rescue_candidates(key, "", &prefix))
                        .unwrap_or_default();
                    let reuse_hash = stable_hash_text("");
                    let response = self.handle_render_parsed(
                        RenderParams {
                            filesystem: file_candidates.clone(),
                            prefix: prefix.clone(),
                            cursor_row,
                            cursor_col,
                            term_cols,
                            term_rows,
                            selected,
                            command_position,
                            command_context: command_context.clone(),
                        },
                        &rescued,
                        reuse_hash,
                    );
                    match response {
                        Response::Success {
                            tty_bytes,
                            metadata,
                        } => {
                            if let Some(ref key) = popup_key {
                                self.active_popups.store(
                                    key,
                                    prefix,
                                    rescued,
                                    file_candidates.clone(),
                                );
                            }
                            let meta = metadata.unwrap_or_default();
                            let _ = protocol::write_text_ok(writer, &meta, tty_bytes.len());
                            let _ = writer.write_all(&tty_bytes);
                            let _ = writer.flush();
                        }
                        Response::Empty => {
                            let _ = writeln!(writer, "EMPTY");
                        }
                        Response::Error(msg) => {
                            let _ = writeln!(writer, "ERROR {}", msg);
                        }
                    }
                    return RequestOutcome::Respond;
                }

                // Cache-only request: TSV absent, context_key present.
                if tsv_opt.is_none() {
                    if let Some(ref key) = context_key {
                        if let Some(entry) = self.get_cached_entry(key, "", &prefix) {
                            file_candidates = entry.filesystem.clone();
                            let _span = info_span!(
                                "render",
                                protocol = "text",
                                prefix_len = prefix.len(),
                                cursor_row,
                                cursor_col,
                                term_cols,
                                term_rows,
                                ?selected,
                                cache = "hit",
                                candidate_count = entry.candidates.len()
                            )
                            .entered();
                            let response = self.handle_render_parsed(
                                RenderParams {
                                    filesystem: file_candidates.clone(),
                                    prefix: prefix.clone(),
                                    cursor_row,
                                    cursor_col,
                                    term_cols,
                                    term_rows,
                                    selected,
                                    command_position,
                                    command_context: command_context.clone(),
                                },
                                &entry.candidates,
                                entry.reuse_hash,
                            );
                            match response {
                                Response::Success {
                                    tty_bytes,
                                    metadata,
                                } => {
                                    if let Some(ref key) = popup_key {
                                        self.active_popups.store(
                                            key,
                                            prefix,
                                            entry.candidates.clone(),
                                            file_candidates.clone(),
                                        );
                                    }
                                    let meta = metadata.unwrap_or_default();
                                    let _ = protocol::write_text_ok(writer, &meta, tty_bytes.len());
                                    let _ = writer.write_all(&tty_bytes);
                                    let _ = writer.flush();
                                }
                                Response::Empty => {
                                    let _ = writeln!(writer, "EMPTY");
                                }
                                Response::Error(msg) => {
                                    let _ = writeln!(writer, "ERROR {}", msg);
                                }
                            }
                        } else {
                            debug!(context_key = key.as_str(), "render cache miss");
                            let _ = writeln!(writer, "CACHE_MISS");
                            let _ = writer.flush();
                        }
                    } else {
                        // No candidates and no context_key: nothing to render.
                        let _ = writeln!(writer, "EMPTY");
                        let _ = writer.flush();
                    }
                    return RequestOutcome::Respond;
                }

                let tsv = tsv_opt.unwrap();
                let reuse_hash = stable_hash_text(&tsv);
                let parsed_candidates: Arc<[Candidate]> =
                    Arc::from(Candidate::parse_lines_dedup(&tsv));
                // Update cache when context_key is provided with fresh candidates.
                if let Some(ref key) = context_key {
                    self.candidate_cache.store(
                        key,
                        CacheStoreEntry {
                            session_id: String::new(),
                            session_epoch: 0,
                            source_prefix: prefix.clone(),
                            candidates: parsed_candidates.clone(),
                            filesystem: file_candidates.clone(),
                            reuse_hash,
                            reuse_scope: ReuseScope::ExactSnapshotOnly { external_dir: None },
                        },
                    );
                }

                let _span = info_span!(
                    "render",
                    protocol = "text",
                    prefix_len = prefix.len(),
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                    ?selected,
                    cache = "miss",
                    payload_bytes = tsv.len()
                )
                .entered();
                let response = self.handle_render_parsed(
                    RenderParams {
                        filesystem: file_candidates.clone(),
                        prefix: prefix.clone(),
                        cursor_row,
                        cursor_col,
                        term_cols,
                        term_rows,
                        selected,
                        command_position,
                        command_context,
                    },
                    &parsed_candidates,
                    reuse_hash,
                );

                match response {
                    Response::Success {
                        tty_bytes,
                        metadata,
                    } => {
                        if let Some(ref key) = popup_key {
                            self.active_popups.store(
                                key,
                                prefix,
                                parsed_candidates,
                                file_candidates.clone(),
                            );
                        }
                        let meta = metadata.unwrap_or_default();
                        let _ = protocol::write_text_ok(writer, &meta, tty_bytes.len());
                        let _ = writer.write_all(&tty_bytes);
                        let _ = writer.flush();
                    }
                    Response::Empty => {
                        let _ = writeln!(writer, "EMPTY");
                    }
                    Response::Error(msg) => {
                        let _ = writeln!(writer, "ERROR {}", msg);
                    }
                }
                RequestOutcome::Respond
            }
            TextRequest::Complete(TextCompleteRequest {
                literal_paths,
                filesystem,
                filesystem_options,
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                prev_popup,
                command_position,
                command_context,
                accept_single,
                candidates_present,
                reuse_token,
                shift_tab_sequence,
                context_key,
                snapshot,
                popup_key,
            }) => {
                self.maybe_reload_config();
                let snapshot = match read_snapshot(reader, writer, snapshot) {
                    Ok(snapshot) => snapshot,
                    Err(()) => return RequestOutcome::Respond,
                };
                let filesystem_query = if filesystem {
                    match protocol::read_filesystem_query(reader, filesystem_options) {
                        Ok(query) => Some(query),
                        Err(error) => {
                            let _ = writeln!(writer, "ERROR {error}");
                            return RequestOutcome::Respond;
                        }
                    }
                } else {
                    None
                };
                let (mut prefix, mut tsv_opt) =
                    match read_prefix_and_candidates(reader, writer, "complete") {
                        Ok(v) => v,
                        Err(()) => return RequestOutcome::Respond,
                    };
                let context_key =
                    snapshot_cache_key(snapshot.as_ref(), context_key, &prefix, candidates_present);

                let mut file_candidates: Arc<[Candidate]> =
                    match crate::filesystem::FilesystemQuery::collect_optional_cached(
                        filesystem_query.as_ref(),
                        &mut self.directory_cache,
                        &|| false,
                    ) {
                        Ok(collection) => Arc::from(collection.candidates),
                        Err(_) => {
                            self.invalidate_snapshots(context_key.as_deref(), popup_key.as_deref());
                            let _ = TextCompleteResult::rejected_edit().write_to(&mut *writer);
                            return RequestOutcome::Respond;
                        }
                    };
                // Collected files are a candidate set of their own. With none
                // found, the request stays an explicit empty set, which may
                // still be rescued from names typed past.
                if filesystem && tsv_opt.is_none() && !file_candidates.is_empty() {
                    tsv_opt = Some(String::new());
                }
                // Cache-only request: resolve pre-parsed candidates from cache or report miss.
                let parsed_candidates: Arc<[Candidate]> = match tsv_opt {
                    None => {
                        if candidates_present {
                            context_key
                                .as_deref()
                                .map(|key| self.overshoot_rescue_candidates(key, "", &prefix))
                                .unwrap_or_default()
                        } else if context_key.is_none() {
                            if let Some(ref key) = popup_key {
                                match self.active_popups.get(key) {
                                    Some(active_popup) => {
                                        debug!(
                                            popup_key = key.as_str(),
                                            "complete popup cache hit"
                                        );
                                        file_candidates = active_popup.filesystem;
                                        prefix = active_popup.prefix;
                                        active_popup.candidates
                                    }
                                    None => {
                                        debug!(
                                            popup_key = key.as_str(),
                                            "complete popup cache miss"
                                        );
                                        let _ = writeln!(writer, "CACHE_MISS");
                                        let _ = writer.flush();
                                        return RequestOutcome::Respond;
                                    }
                                }
                            } else {
                                let _ =
                                    write_apply_result(writer, &ApplyResult::cancel(String::new()));
                                return RequestOutcome::Respond;
                            }
                        } else {
                            let key = context_key.as_deref().unwrap();
                            match self.get_cached_entry(key, "", &prefix) {
                                Some(entry) => {
                                    file_candidates = entry.filesystem;
                                    debug!(context_key = key, "complete cache hit");
                                    entry.candidates
                                }
                                None => {
                                    debug!(context_key = key, "complete cache miss");
                                    let _ = writeln!(writer, "CACHE_MISS");
                                    let _ = writer.flush();
                                    return RequestOutcome::Respond;
                                }
                            }
                        }
                    }
                    Some(tsv) => {
                        let reuse_hash = stable_hash_text(&tsv);
                        let parsed: Arc<[Candidate]> =
                            Arc::from(Candidate::parse_lines_dedup(&tsv));
                        if let Some(ref key) = context_key {
                            self.candidate_cache.store(
                                key,
                                CacheStoreEntry {
                                    session_id: String::new(),
                                    session_epoch: 0,
                                    source_prefix: prefix.clone(),
                                    candidates: parsed.clone(),
                                    filesystem: file_candidates.clone(),
                                    reuse_hash,
                                    reuse_scope: ReuseScope::ExactSnapshotOnly {
                                        external_dir: None,
                                    },
                                },
                            );
                        }
                        parsed
                    }
                };

                // Cached paths can only be handed to clients that preserve
                // literal insertion metadata when they forward the selection.
                if !filesystem && !literal_paths && !file_candidates.is_empty() {
                    let _ = TextCompleteResult::rejected_edit().write_to(&mut *writer);
                    return RequestOutcome::Respond;
                }

                let _span = info_span!(
                    "complete",
                    protocol = "text",
                    prefix_len = prefix.len(),
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                    reuse_popup = reuse_token.is_some(),
                    candidate_count = parsed_candidates.len()
                )
                .entered();

                let session_stream = match stream.try_clone() {
                    Ok(stream) => stream,
                    Err(error) => {
                        warn!(%error, "failed to clone complete connection");
                        let _ = writeln!(writer, "ERROR session unavailable");
                        let _ = writer.flush();
                        return RequestOutcome::Respond;
                    }
                };
                if let Err(error) = session_stream.set_nonblocking(false) {
                    warn!(%error, "failed to configure complete connection");
                    let _ = writeln!(writer, "ERROR session unavailable");
                    let _ = writer.flush();
                    return RequestOutcome::Respond;
                }
                session_stream
                    .set_read_timeout(Some(Duration::from_secs(60)))
                    .ok();
                session_stream.set_write_timeout(Some(IO_TIMEOUT)).ok();

                let buffered = prefetched(reader);
                let mut session = DaemonServer {
                    config: self.config.clone(),
                    config_gen: self.config_gen,
                    theme: self.theme.clone(),
                    key_bindings: self.key_bindings.clone(),
                    // Interactive sessions retain the settings they started with.
                    config_reloader: None,
                    socket_path: self.socket_path.clone(),
                    fuzzy: None,
                    candidate_cache: CandidateCache::default(),
                    directory_cache: DirectoryListingCache::default(),
                    active_popups: ActivePopupCache::default(),
                    abbreviation_sessions: HashMap::new(),
                    dialogues: DialogueManager::default(),
                    async_runtime: None,
                    workers: Vec::new(),
                };
                let params = CompleteParams {
                    filesystem: file_candidates.clone(),
                    prefix,
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                    prev_popup_row: prev_popup.map(|(row, _)| row),
                    prev_popup_height: prev_popup.map(|(_, height)| height),
                    command_position,
                    command_context,
                    accept_single,
                    reuse_popup: reuse_token.is_some(),
                    shift_tab_sequence,
                };
                self.workers.retain(|worker| !worker.is_finished());
                if self.workers.len() >= MAX_COMPLETE_WORKERS {
                    let _ = stream.set_nonblocking(true);
                    let _ = writeln!(writer, "ERROR busy");
                    let _ = writer.flush();
                    return RequestOutcome::Respond;
                }
                match std::thread::Builder::new()
                    .name("zacrs-complete".into())
                    .spawn(move || {
                        let mut reader =
                            BufReader::new(io::Cursor::new(buffered).chain(&session_stream));
                        let mut writer = &session_stream;
                        session.handle_complete_parsed(
                            &mut reader,
                            &mut writer,
                            params,
                            &parsed_candidates,
                        );
                    }) {
                    Ok(worker) => {
                        self.workers.push(worker);
                        RequestOutcome::HandedOff
                    }
                    Err(error) => {
                        warn!(%error, "failed to start complete session");
                        let _ = stream.set_nonblocking(true);
                        let _ = writeln!(writer, "ERROR session unavailable");
                        let _ = writer.flush();
                        RequestOutcome::Respond
                    }
                }
            }
            TextRequest::Clear(TextClearRequest {
                popup_row,
                popup_height,
                cursor_row,
            }) => {
                let _span = info_span!(
                    "clear",
                    protocol = "text",
                    popup_row,
                    popup_height,
                    cursor_row
                )
                .entered();
                let response = self.handle_clear(popup_row, popup_height, cursor_row);
                match response {
                    Response::Success { tty_bytes, .. } => {
                        let _ = writeln!(writer, "OK {}", tty_bytes.len());
                        let _ = writer.write_all(&tty_bytes);
                        let _ = writer.flush();
                    }
                    _ => {
                        let _ = writeln!(writer, "ERROR clear failed");
                    }
                }
                RequestOutcome::Respond
            }
            TextRequest::ShellPing => {
                self.maybe_reload_config();
                let _ = writeln!(
                    writer,
                    "OK enter_expansion={} edit_context=2 filesystem=2 snapshot=1 dialogue=1 space_expansion={}",
                    u8::from(self.config.expand_abbreviation_on_enter),
                    u8::from(self.config.expand_abbreviation_on_space)
                );
                let _ = writer.flush();
                RequestOutcome::Respond
            }
            TextRequest::Ask(TextAskRequest {
                session_id,
                seq,
                session_epoch,
                action,
                encoding,
                cursor_row,
                cursor_col,
                term_cols,
                term_rows,
                accept_single,
                filesystem_options,
            }) => {
                self.maybe_reload_config();
                let snapshot = match protocol::Snapshot::read_from(reader) {
                    Ok(snap) => snap,
                    Err(error) => {
                        reply_error(writer, error);
                        return RequestOutcome::Respond;
                    }
                };
                let lexical = match protocol::read_lexical_facts(reader, encoding) {
                    Ok(lex) => lex,
                    Err(error) => {
                        reply_error(writer, error);
                        return RequestOutcome::Respond;
                    }
                };
                if snapshot.session != session_id.as_bytes()
                    || snapshot.before_cursor != lexical.buffer.as_bytes()[..lexical.cursor_byte]
                    || snapshot.after_cursor != lexical.buffer.as_bytes()[lexical.cursor_byte..]
                {
                    reply_error(writer, "mismatched ask snapshot");
                    return RequestOutcome::Respond;
                }
                let buffer_for_edit = lexical.buffer.clone();
                let ask_session_id = session_id.clone();
                let (instruction, evicted_sessions) = self.with_engine_ctx(|ctx| {
                    handle_ask(
                        ctx,
                        AskInput {
                            session_id,
                            seq,
                            session_epoch,
                            action,
                            snapshot,
                            lexical,
                            fs_options: filesystem_options,
                            cursor_row,
                            cursor_col,
                            term_cols,
                            term_rows,
                            accept_single,
                        },
                        Instant::now(),
                    )
                });
                if let Some(rt) = self.async_runtime.as_ref() {
                    for evicted in &evicted_sessions {
                        rt.cancel_session_jobs(evicted, None);
                    }
                    if instruction != EngineInstruction::Nothing {
                        rt.cancel_session_jobs(&ask_session_id, Some(seq.saturating_sub(1)));
                    }
                }
                write_instruction_or_error(writer, &instruction, Some(&buffer_for_edit));
                RequestOutcome::Respond
            }
            TextRequest::Supply(TextSupplyRequest {
                session_id,
                seq,
                cand_count,
                fallback_count,
            }) => {
                self.maybe_reload_config();
                let post_snapshot = match protocol::Snapshot::read_from(reader) {
                    Ok(snap) => snap,
                    Err(error) => {
                        reply_error(writer, error);
                        return RequestOutcome::Respond;
                    }
                };
                let mut budget = protocol::MAX_DIALOGUE_BODY_BYTES;
                let wire_candidates =
                    match protocol::read_wire_candidates(reader, cand_count, &mut budget) {
                        Ok(c) => c,
                        Err(error) => {
                            reply_error(writer, error);
                            return RequestOutcome::Respond;
                        }
                    };
                let fallback_symbols =
                    match protocol::read_fallback_symbols(reader, fallback_count, &mut budget) {
                        Ok(s) => s,
                        Err(error) => {
                            reply_error(writer, error);
                            return RequestOutcome::Respond;
                        }
                    };
                let pending_lexical = self.dialogues.pending_lexical(&session_id, seq);
                let mut native_candidates = Vec::with_capacity(wire_candidates.len());
                if let Some(ref lex) = pending_lexical {
                    let shared_query: Arc<str> = Arc::from(lex.prefix_to_cursor.as_str());
                    for wc in wire_candidates {
                        match wc.into_candidate(lex, &shared_query) {
                            Ok(c) => native_candidates.push(c),
                            Err(span_err) => {
                                reply_error(
                                    writer,
                                    format_args!("invalid candidate span: {span_err}"),
                                );
                                return RequestOutcome::Respond;
                            }
                        }
                    }
                }
                let supply_input = SupplyInput {
                    session_id: session_id.clone(),
                    seq,
                    post_snapshot,
                    native_candidates,
                    fallback_symbols,
                };
                let prep =
                    self.with_engine_ctx(|ctx| prepare_supply(ctx, supply_input, Instant::now()));
                let prepared = match prep {
                    SupplyPrep::Immediate(instruction) => {
                        write_instruction_or_error(
                            writer,
                            &instruction,
                            pending_lexical.as_ref().map(|l| l.buffer.as_str()),
                        );
                        return RequestOutcome::Respond;
                    }
                    SupplyPrep::Ready(prepared) => *prepared,
                };
                if let Some((dir_path, cancel_token)) = prepared.offload_dir_target()
                    && !self.directory_cache.has_fresh(&dir_path)
                    && let Some(rt) = self.async_runtime.as_mut()
                    && let Ok(reply_stream) = stream.try_clone()
                {
                    let job_id = rt.next_job_id;
                    rt.next_job_id += 1;
                    let guard = NotifyOnDrop {
                        tx: Some(rt.tx.clone()),
                        wake: rt.wake.notifier(),
                        job_id,
                    };
                    let dir_for_worker = dir_path.clone();
                    let submit_res = rt
                        .pool
                        .submit(session_id.clone(), cancel_token, move |tok| {
                            let listing =
                                DirectoryListing::read_cancellable(&dir_for_worker, &|| {
                                    tok.is_cancelled()
                                });
                            guard.finish(listing);
                        });
                    match submit_res {
                        Ok(()) => {
                            rt.in_flight.insert(
                                job_id,
                                InFlightSupply {
                                    stream: reply_stream,
                                    prepared,
                                    dir_path,
                                    deadline: Instant::now() + IO_TIMEOUT,
                                },
                            );
                            return RequestOutcome::HandedOff;
                        }
                        Err(SubmitError::QueueFull | SubmitError::ShuttingDown) => {
                            reply_error(writer, "busy");
                            return RequestOutcome::Respond;
                        }
                    }
                }
                let buffer_for_edit = prepared.pending.ask.lexical.buffer.clone();
                let instruction = self.with_engine_ctx(|ctx| finish_supply(ctx, prepared, None));
                write_instruction_or_error(writer, &instruction, Some(&buffer_for_edit));
                RequestOutcome::Respond
            }
            TextRequest::Cancel { session_id, seq } => {
                let evicted =
                    self.dialogues
                        .cancel_request(&session_id, seq, &mut self.candidate_cache);
                if let Some(rt) = self.async_runtime.as_ref() {
                    for evicted_sid in &evicted {
                        rt.cancel_session_jobs(evicted_sid, None);
                    }
                    rt.cancel_session_jobs(&session_id, Some(seq));
                }
                let _ = writeln!(writer, "OK");
                let _ = writer.flush();
                RequestOutcome::Respond
            }
            TextRequest::SessionClose { session_id } => {
                self.dialogues
                    .close_session(&session_id, &mut self.candidate_cache);
                if let Some(rt) = self.async_runtime.as_ref() {
                    rt.cancel_session_jobs(&session_id, None);
                }
                let _ = writeln!(writer, "OK");
                let _ = writer.flush();
                RequestOutcome::Respond
            }
            TextRequest::Abbreviation {
                key,
                operation,
                fields,
            } => {
                let fields = match protocol::read_abbreviation_fields(reader, fields) {
                    Ok(fields) => fields,
                    Err(_) => {
                        // This observation was lost: neither this connection nor
                        // a later acceptance may use the previous selection state.
                        self.abbreviation_sessions.remove(&key);
                        let _ = writeln!(writer, "ERROR abbreviation-frame");
                        let _ = writer.flush();
                        return RequestOutcome::Respond;
                    }
                };
                let event = match protocol::AbbreviationObservation::decode(&operation, &fields) {
                    Ok(event) => event,
                    Err(_) => {
                        self.abbreviation_sessions.remove(&key);
                        let _ = writeln!(writer, "ERROR abbreviation-context");
                        let _ = writer.flush();
                        return RequestOutcome::Respond;
                    }
                };
                let result = self.abbreviation_event(&key, event);
                if let Some(result) = result {
                    let _ = result.write_to(&mut *writer);
                } else {
                    let _ = writeln!(writer, "DONE 1\nAPPLY chain=0 execute=1 restore_hex=");
                }
                let _ = writer.flush();
                RequestOutcome::Respond
            }
            TextRequest::Ping => {
                let _span = info_span!("ping", protocol = "text").entered();
                let _ = writeln!(writer, "OK");
                let _ = writer.flush();
                RequestOutcome::Respond
            }
            TextRequest::Shutdown => {
                let _span = info_span!("shutdown", protocol = "text").entered();
                let _ = writeln!(writer, "OK");
                let _ = writer.flush();
                RequestOutcome::Shutdown
            }
        }
    }

    fn build_frame(
        &self,
        frame: &mut Vec<u8>,
        app: &App,
        before: FramePrefix<'_>,
        popup_only: bool,
        common_prefix: Option<&str>,
    ) -> io::Result<()> {
        let (tty_bytes, popup) = if popup_only {
            ui::render::render_popup_to_bytes(app, &self.theme)?
        } else {
            ui::render::draw_to_bytes(app, &self.theme)?
        };
        let (extra_prefix, stale_clear_bytes) = match before {
            FramePrefix::Clear(bytes) => (bytes, Vec::new()),
            FramePrefix::Scroll {
                bytes,
                rows,
                prev_popup,
            } => {
                let stale_clear_bytes = match prev_popup {
                    Some(prev) => {
                        let (row, height) =
                            ui::popup::rows_moved(prev, -i32::from(rows), app.term_rows);
                        ui::render::clear_stale_rows_to_bytes(row, height, &popup)?
                    }
                    None => Vec::new(),
                };
                (bytes, stale_clear_bytes)
            }
        };
        let total_len = stale_clear_bytes.len() + extra_prefix.len() + tty_bytes.len();
        let header_estimate = common_prefix.map_or(64, |value| 80 + value.len());
        frame.clear();
        frame.reserve(header_estimate + total_len);
        TextFrameHeader {
            popup_row: popup.row,
            popup_height: popup.height,
            cursor_row: app.cursor_row,
            common_prefix: common_prefix
                .filter(|value| ui::popup::is_safe_prefix(value))
                .map(str::to_string),
            tty_len: total_len,
        }
        .write_to(frame)?;
        frame.extend_from_slice(extra_prefix);
        frame.extend_from_slice(&stale_clear_bytes);
        frame.extend_from_slice(&tty_bytes);
        Ok(())
    }

    /// Builds and sends a popup frame. On failure, writes `ERROR frame failed`
    /// only if no byte of the frame was accepted by `writer`; once any part of
    /// the frame is out (or buffered before a failed flush), a trailing line
    /// would be read by the client as frame content.
    fn send_frame<W: Write>(
        &self,
        writer: &mut W,
        frame: &mut Vec<u8>,
        app: &App,
        before: FramePrefix<'_>,
        popup_only: bool,
        common_prefix: Option<&str>,
    ) -> Result<(), ()> {
        let failure = match self.build_frame(frame, app, before, popup_only, common_prefix) {
            Ok(()) => match write_frame_bytes(writer, frame) {
                Ok(()) => return Ok(()),
                Err(failure) => failure,
            },
            Err(error) => (0, error),
        };
        match failure {
            (0, error) => {
                warn!(%error, "frame failed before write");
                end_session_with_error(writer, "ERROR frame failed");
            }
            (_, error) => {
                warn!(%error, "popup session ended after partial frame write");
            }
        }
        Err(())
    }

    /// Sends the frame for an edited filter after `clear_bytes`, which clear
    /// the previous frame. A filter that matches more candidates can need
    /// more rows than the screen has below the cursor; the terminal then
    /// scrolls so that the popup stays below it.
    fn send_filtered_frame<W: Write>(
        &self,
        writer: &mut W,
        frame: &mut Vec<u8>,
        app: &mut App,
        mut clear_bytes: Vec<u8>,
    ) -> Result<(), ()> {
        let (scroll_bytes, _) = ui::render::scroll_for_popup(app);
        clear_bytes.extend_from_slice(&scroll_bytes);
        self.send_frame(
            writer,
            frame,
            app,
            FramePrefix::Clear(&clear_bytes),
            false,
            None,
        )
    }

    fn handle_render(&mut self, params: RenderParams, candidates_tsv: &[u8]) -> Response {
        let tsv_str = match std::str::from_utf8(candidates_tsv) {
            Ok(s) => s,
            Err(e) => {
                error!(error = %e, "invalid UTF-8 render payload");
                return Response::Error(format!("invalid UTF-8: {}", e));
            }
        };
        let parsed = Candidate::parse_lines_dedup(tsv_str);
        self.handle_render_parsed(params, &parsed, stable_hash_text(tsv_str))
    }

    fn handle_render_parsed(
        &mut self,
        params: RenderParams,
        parsed_candidates: &[Candidate],
        candidates_hash: u64,
    ) -> Response {
        let RenderParams {
            filesystem,
            prefix,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            selected,
            command_position,
            command_context,
        } = params;

        let set = CompletionSet::from_parsed(
            &self.config,
            filesystem.to_vec(),
            parsed_candidates,
            command_position,
            command_context.as_deref(),
        );

        if set.is_empty() {
            debug!("render request had no candidates");
            return Response::Empty;
        }

        // Take fuzzy matcher out to reuse, put it back after
        let fuzzy = self.fuzzy.take().unwrap_or_default();
        let mut app = set.into_app(prefix, cursor_row, cursor_col, term_cols, term_rows, fuzzy);

        if app.filtered_indices().is_empty() {
            debug!("render request had no matching candidates after filter");
            self.fuzzy = Some(app.take_fuzzy());
            return Response::Empty;
        }

        if !app.popup_fits() {
            debug!("terminal too small for a popup");
            self.fuzzy = Some(app.take_fuzzy());
            return Response::Empty;
        }

        if let Some(idx) = selected {
            app.set_selected(idx);
        }

        let result = render_popup_frame(&mut app, &self.theme, candidates_hash);
        self.fuzzy = Some(app.take_fuzzy());

        match result {
            Ok((tty_bytes, metadata)) => {
                debug!(tty_bytes = tty_bytes.len(), "render complete");
                Response::Success {
                    tty_bytes,
                    metadata: Some(metadata),
                }
            }
            Err(e) => {
                error!(error = %e, "render failed");
                Response::Error(format!("render failed: {}", e))
            }
        }
    }

    /// Common session initialization for popup sessions.
    ///
    /// Uses pre-parsed candidates, creates `App`, filters, caps viewport, and calls `select_first()`.
    /// Returns `None` if an early exit was needed (empty candidates, no matches, etc.),
    /// in which case a terminal `DONE` response has already been sent.
    #[allow(clippy::too_many_arguments)]
    fn setup_session_parsed<W: Write>(
        &mut self,
        writer: &mut W,
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        parsed_candidates: &[Candidate],
        command_position: bool,
        command_context: Option<&str>,
        filesystem: Arc<[Candidate]>,
    ) -> Option<App> {
        let native_candidates_present = !filesystem.is_empty() || !parsed_candidates.is_empty();
        let set = CompletionSet::from_parsed(
            &self.config,
            filesystem.to_vec(),
            parsed_candidates,
            command_position,
            command_context,
        );

        if set.is_empty() {
            let _ = write_apply_result(writer, &ApplyResult::no_candidates());
            return None;
        }

        let fuzzy = self.fuzzy.take().unwrap_or_default();
        let mut app = set.into_app(prefix, cursor_row, cursor_col, term_cols, term_rows, fuzzy);

        if app.filtered_indices().is_empty() {
            self.fuzzy = Some(app.take_fuzzy());
            let result = if native_candidates_present {
                ApplyResult::cancel(String::new())
            } else {
                ApplyResult::no_candidates()
            };
            let _ = write_apply_result(writer, &result);
            return None;
        }

        // A name the user typed past is only a suggestion: Enter and Space keep
        // the typed text until the user moves to the name explicitly.
        if !app.match_mode().is_overshoot() {
            app.select_first();
        }
        Some(app)
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    fn setup_session<W: Write>(
        &mut self,
        writer: &mut W,
        prefix: String,
        cursor_row: u16,
        cursor_col: u16,
        term_cols: u16,
        term_rows: u16,
        tsv: &str,
        command_position: bool,
        command_context: Option<&str>,
        filesystem: Arc<[Candidate]>,
    ) -> Option<App> {
        let parsed = Candidate::parse_lines_dedup(tsv);
        self.setup_session_parsed(
            writer,
            prefix,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            &parsed,
            command_position,
            command_context,
            filesystem,
        )
    }

    #[cfg(test)]
    fn handle_complete<R: BufRead, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
        params: CompleteParams,
        tsv: &str,
    ) {
        let parsed = Candidate::parse_lines_dedup(tsv);
        self.handle_complete_parsed(reader, writer, params, &parsed);
    }

    fn handle_complete_parsed<R: BufRead, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
        params: CompleteParams,
        parsed_candidates: &[Candidate],
    ) {
        let CompleteParams {
            filesystem,
            prefix,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            prev_popup_row,
            prev_popup_height,
            command_position,
            command_context,
            accept_single,
            reuse_popup,
            shift_tab_sequence,
        } = params;

        let mut app = match self.setup_session_parsed(
            writer,
            prefix,
            cursor_row,
            cursor_col,
            term_cols,
            term_rows,
            parsed_candidates,
            command_position,
            command_context.as_deref(),
            filesystem,
        ) {
            Some(v) => v,
            None => return,
        };

        let initial_common_prefix = (self.config.auto_insert_unambiguous
            && !app
                .all_candidates()
                .iter()
                .any(|c| c.literal_path.is_some()))
        .then(|| app.unambiguous_prefix().map(str::to_string))
        .flatten();

        // Accepting a name the user typed past drops typed text, and the fresh
        // gather did not confirm it, so the popup always asks first.
        if accept_single && !app.match_mode().is_overshoot() && app.filtered_indices().len() == 1 {
            if let Some(candidate) = app.selected_candidate() {
                let _ = write_apply_result(
                    writer,
                    &ApplyResult::apply_only(candidate.text_with_suffix_for_command_position(
                        &self.config.suffixes,
                        command_position,
                    ))
                    .with_literal_candidate(
                        candidate,
                        &self.config.suffixes,
                        false,
                    ),
                );
            } else {
                let _ = write_apply_result(writer, &ApplyResult::cancel(String::new()));
            }
            self.fuzzy = Some(app.take_fuzzy());
            return;
        }

        if !app.popup_fits() {
            // No room to draw: let the shell fall back to native completion.
            let _ = write_apply_result(writer, &ApplyResult::no_candidates());
            self.fuzzy = Some(app.take_fuzzy());
            return;
        }

        let mut frame_buf = Vec::new();
        let (scroll_bytes, scrolled) = ui::render::scroll_for_popup(&mut app);
        let reuse_fast_path = reuse_popup && scrolled == 0;
        if self
            .send_frame(
                writer,
                &mut frame_buf,
                &app,
                FramePrefix::Scroll {
                    bytes: &scroll_bytes,
                    rows: scrolled,
                    prev_popup: prev_popup_row.zip(prev_popup_height),
                },
                reuse_fast_path,
                initial_common_prefix.as_deref(),
            )
            .is_err()
        {
            self.fuzzy = Some(app.take_fuzzy());
            return;
        }

        loop {
            let mut msg_line = String::new();
            match reader.read_line(&mut msg_line) {
                // The client closed the connection: there is no one to tell.
                Ok(0) => break,
                Ok(_) => {}
                Err(error) => {
                    end_session_with_error(writer, session_read_error(&error));
                    break;
                }
            }
            let msg_line = msg_line.trim_end();

            match TextSessionRequest::parse(msg_line) {
                Some(TextSessionRequest::Key { byte_count }) => {
                    if byte_count == 0 {
                        let _ = writeln!(writer, "NONE");
                        let _ = writer.flush();
                        continue;
                    }
                    if byte_count > MAX_INLINE_KEY_BYTES {
                        let drained = match drain_key_payload(reader, byte_count) {
                            Ok(bytes) => bytes,
                            Err(_) => {
                                end_session_with_error(writer, "ERROR truncated key");
                                break;
                            }
                        };
                        let _ = write_apply_result(
                            writer,
                            &ApplyResult {
                                code: 3,
                                text: encode_hex_bytes(&drained),
                                chain: false,
                                execute: false,
                                selection_applied: false,
                                restore_text: app.filter_text().to_owned(),
                                cursor_offset: None,
                                literal_path: None,
                                literal_suffix: String::new(),
                            },
                        );
                        break;
                    }
                    let mut key_buf = vec![0u8; byte_count];
                    if std::io::Read::read_exact(reader, &mut key_buf).is_err() {
                        end_session_with_error(writer, "ERROR truncated key");
                        break;
                    }

                    let action = input::parse_tty_bytes_with_shift_tab(
                        &key_buf,
                        &self.key_bindings,
                        shift_tab_sequence.as_deref(),
                    )
                    .unwrap_or(Action::None);

                    match action {
                        Action::MoveDown | Action::MoveUp | Action::PageDown | Action::PageUp => {
                            apply_navigation(&mut app, action);
                            if self
                                .send_frame(
                                    writer,
                                    &mut frame_buf,
                                    &app,
                                    FramePrefix::Clear(&[]),
                                    false,
                                    None,
                                )
                                .is_err()
                            {
                                break;
                            }
                        }
                        Action::TypeChar(c) => {
                            let clear_bytes = ui::render::clear_to_bytes(&app).unwrap_or_default();
                            app.type_char(c);
                            // Typing past every candidate leaves the popup, as
                            // before; overshoot rescue must not keep it open
                            // and turn the next Enter into a truncation.
                            if app.filtered_indices().is_empty() || app.match_mode().is_overshoot()
                            {
                                let _ = write_apply_result(
                                    writer,
                                    &ApplyResult::cancel(app.filter_text().to_owned()),
                                );
                                break;
                            }
                            if self
                                .send_filtered_frame(writer, &mut frame_buf, &mut app, clear_bytes)
                                .is_err()
                            {
                                break;
                            }
                        }
                        Action::Backspace => {
                            let clear_bytes = ui::render::clear_to_bytes(&app).unwrap_or_default();
                            if !app.backspace() {
                                let _ =
                                    write_apply_result(writer, &ApplyResult::cancel(String::new()));
                                break;
                            }
                            if app.filtered_indices().is_empty()
                                || app.filter_text().len() < app.prefix.len()
                            {
                                let _ = write_apply_result(
                                    writer,
                                    &ApplyResult::cancel(app.filter_text().to_owned()),
                                );
                                break;
                            }
                            if self
                                .send_filtered_frame(writer, &mut frame_buf, &mut app, clear_bytes)
                                .is_err()
                            {
                                break;
                            }
                        }
                        Action::Confirm => {
                            match app.selected_candidate() {
                                Some(c) => {
                                    let _ = write_apply_result(
                                        writer,
                                        &ApplyResult::confirm(
                                            c.text_with_suffix_for_command_position(
                                                &self.config.suffixes,
                                                command_position,
                                            ),
                                        )
                                        .with_literal_candidate(c, &self.config.suffixes, false),
                                    );
                                }
                                None => {
                                    let _ = write_apply_result(
                                        writer,
                                        &ApplyResult::cancel(app.filter_text().to_owned()),
                                    );
                                }
                            }
                            break;
                        }
                        Action::DismissWithSpace => {
                            match app.selected_candidate() {
                                Some(c) => {
                                    let _ = write_apply_result(
                                        writer,
                                        &ApplyResult {
                                            selection_applied: true,
                                            ..ApplyResult::dismiss_with_space(
                                                c.text_for_dismiss_with_space(
                                                    &self.config.suffixes,
                                                    command_position,
                                                ),
                                            )
                                        }
                                        .with_literal_candidate(c, &self.config.suffixes, true),
                                    );
                                }
                                None => {
                                    let _ = write_apply_result(
                                        writer,
                                        &ApplyResult::dismiss_with_space(format!(
                                            "{} ",
                                            app.filter_text()
                                        )),
                                    );
                                }
                            }
                            break;
                        }
                        Action::Cancel => {
                            let _ = write_apply_result(
                                writer,
                                &ApplyResult::cancel(cancel_text(&app).to_string()),
                            );
                            break;
                        }
                        Action::Resize(_, _) => {
                            let _ = writeln!(writer, "NONE");
                            let _ = writer.flush();
                        }
                        Action::None => {
                            let _ = write_apply_result(
                                writer,
                                &ApplyResult {
                                    code: 3,
                                    text: encode_hex_bytes(&key_buf),
                                    chain: false,
                                    execute: false,
                                    selection_applied: false,
                                    restore_text: app.filter_text().to_owned(),
                                    cursor_offset: None,
                                    literal_path: None,
                                    literal_suffix: String::new(),
                                },
                            );
                            break;
                        }
                    }
                }
                Some(TextSessionRequest::Resize {
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                }) => {
                    let previous_popup = crate::ui::popup::Popup::compute(&app);
                    // A terminal that moves its content on resize moves the
                    // cursor with it; the client asks the terminal where.
                    let moved = i32::from(cursor_row) - i32::from(app.cursor_row);
                    app.set_terminal_state(cursor_row, cursor_col, term_cols, term_rows);
                    if !app.popup_fits() {
                        // The client clears the popup when the session ends.
                        let _ = write_apply_result(
                            writer,
                            &ApplyResult::cancel(cancel_text(&app).to_string()),
                        );
                        break;
                    }
                    let (scroll_bytes, scrolled) = ui::render::scroll_for_popup(&mut app);
                    // The new popup's rows erase whole lines, so clearing the
                    // rest of the previous popup also covers a move or resize.
                    let before = FramePrefix::Scroll {
                        bytes: &scroll_bytes,
                        rows: scrolled,
                        prev_popup: Some(ui::popup::rows_moved(
                            (previous_popup.row, previous_popup.height),
                            moved,
                            term_rows,
                        )),
                    };
                    if self
                        .send_frame(writer, &mut frame_buf, &app, before, false, None)
                        .is_err()
                    {
                        break;
                    }
                }
                None => {
                    // Unknown message, ignore
                    let _ = writeln!(writer, "NONE");
                    let _ = writer.flush();
                }
            }
        }

        self.fuzzy = Some(app.take_fuzzy());
    }

    fn handle_clear(&self, popup_row: u16, popup_height: u16, cursor_row: u16) -> Response {
        match ui::render::clear_rect_to_bytes(popup_row, popup_height, cursor_row) {
            Ok(tty_bytes) => {
                debug!(tty_bytes = tty_bytes.len(), "clear complete");
                Response::Success {
                    tty_bytes,
                    metadata: None,
                }
            }
            Err(e) => {
                error!(error = %e, "clear failed");
                Response::Error(format!("clear failed: {}", e))
            }
        }
    }
}

const SESSION_TIMED_OUT: &str = "ERROR session timed out";

/// Writes `frame` to `writer` and flushes it, returning `(written, error)` on
/// failure so callers know whether any byte was already accepted.
fn write_frame_bytes<W: Write>(writer: &mut W, frame: &[u8]) -> Result<(), (usize, io::Error)> {
    let mut written = 0;
    while written < frame.len() {
        match writer.write(&frame[written..]) {
            Ok(0) => {
                return Err((
                    written,
                    io::Error::new(io::ErrorKind::WriteZero, "failed to write whole frame"),
                ));
            }
            Ok(n) => written += n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err((written, err)),
        }
    }
    loop {
        match writer.flush() {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err((written, err)),
        }
    }
}

/// The last line of a popup session that ends without a result: a request
/// could not be read, or a frame failed before any byte was written. Every
/// request gets a reply line, and so does the wait for one. A client that is
/// gone does not read it; the write then fails and is ignored.
fn end_session_with_error<W: Write>(writer: &mut W, line: &str) {
    if line == SESSION_TIMED_OUT {
        // A picker left open is routine.
        info!(line, "popup session ended");
    } else {
        warn!(line, "popup session ended");
    }
    let _ = writer.write_all(format!("{line}\n").as_bytes());
    let _ = writer.flush();
}

fn session_read_error(error: &io::Error) -> &'static str {
    match error.kind() {
        // What a read timeout is called differs between platforms.
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => SESSION_TIMED_OUT,
        // A line that is not UTF-8.
        io::ErrorKind::InvalidData => "ERROR invalid session request",
        _ => "ERROR session read failed",
    }
}

fn drain_key_payload<R: std::io::Read>(reader: &mut R, byte_count: usize) -> io::Result<Vec<u8>> {
    let mut remaining = byte_count;
    let mut payload = Vec::with_capacity(byte_count);
    let mut buf = [0u8; 256];

    while remaining > 0 {
        let chunk_len = remaining.min(buf.len());
        let read = reader.read(&mut buf[..chunk_len])?;
        if read == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "short KEY payload while draining passthrough bytes",
            ));
        }
        payload.extend_from_slice(&buf[..read]);
        remaining -= read;
    }

    Ok(payload)
}

/// Reads prefix line and optional TSV candidate payload from the text protocol stream.
///
/// Returns `(prefix, None)` when `END` follows the prefix line directly and
/// `(prefix, Some(tsv))` when TSV candidates are present. The request header's
/// `candidates_present` flag distinguishes an explicit empty candidate set from
/// a cache-only request; this parser only reports the payload shape.
fn read_prefix_and_candidates(
    reader: &mut impl BufRead,
    writer: &mut impl Write,
    command: &str,
) -> Result<(String, Option<String>), ()> {
    let prefix = match read_text_line(reader) {
        Ok(p) => p,
        Err(_) => {
            warn!("invalid text {} prefix", command);
            let _ = writeln!(writer, "ERROR invalid prefix");
            let _ = writer.flush();
            return Err(());
        }
    };

    // Peek at the first line of the payload to decide cache-only vs. full request.
    let mut first_line = String::new();
    if reader.read_line(&mut first_line).is_err() || first_line.is_empty() {
        let _ = writeln!(writer, "ERROR missing payload");
        let _ = writer.flush();
        return Err(());
    }

    if is_end_line(&first_line) {
        // Cache-only request: no candidates were sent.
        return Ok((prefix, None));
    }

    if first_line.len() > MAX_CANDIDATE_BYTES {
        let mut drain = String::new();
        loop {
            drain.clear();
            if reader.read_line(&mut drain).is_err() || drain.is_empty() || is_end_line(&drain) {
                break;
            }
        }
        let _ = writeln!(writer, "ERROR payload too large");
        let _ = writer.flush();
        return Err(());
    }

    let mut tsv = first_line;
    loop {
        let prev_len = tsv.len();
        if reader.read_line(&mut tsv).is_err() || tsv.len() == prev_len {
            let _ = writeln!(writer, "ERROR missing END");
            let _ = writer.flush();
            return Err(());
        }
        if is_end_line(&tsv[prev_len..]) {
            tsv.truncate(prev_len);
            return Ok((prefix, Some(tsv)));
        }
        if tsv.len() > MAX_CANDIDATE_BYTES {
            let mut drain = String::new();
            loop {
                drain.clear();
                if reader.read_line(&mut drain).is_err() || drain.is_empty() || is_end_line(&drain)
                {
                    break;
                }
            }
            let _ = writeln!(writer, "ERROR payload too large");
            let _ = writer.flush();
            return Err(());
        }
    }
}

/// Reads the snapshot a request announced. On a malformed one the client
/// has been told and the connection is done.
fn read_snapshot(
    reader: &mut impl BufRead,
    writer: &mut impl Write,
    announced: bool,
) -> Result<Option<protocol::Snapshot>, ()> {
    if !announced {
        return Ok(None);
    }
    protocol::Snapshot::read_from(reader)
        .map(Some)
        .map_err(|error| {
            warn!(%error, "invalid snapshot");
            let _ = writeln!(writer, "ERROR {error}");
            let _ = writer.flush();
        })
}

/// The candidate cache key for a request. With a snapshot the engine names
/// the word position itself; an adapter without one sends a key it built.
///
/// A gathered set is stored only when its filter is the text after the last
/// space. Later requests ask with that text, and when the word really starts
/// elsewhere (after ">", ";" or a quote) another line can end in the same text.
fn snapshot_cache_key(
    snapshot: Option<&protocol::Snapshot>,
    adapter_key: Option<String>,
    prefix: &str,
    candidates_present: bool,
) -> Option<String> {
    let Some(snapshot) = snapshot else {
        return adapter_key;
    };
    if candidates_present && snapshot.last_word() != prefix.as_bytes() {
        return None;
    }
    snapshot.cache_key()
}

fn apply_navigation(app: &mut App, action: Action) {
    match action {
        Action::MoveDown => app.move_down(),
        Action::MoveUp => app.move_up(),
        Action::PageDown => app.page_down(),
        Action::PageUp => app.page_up(),
        _ => {}
    }
}

/// What a frame writes before it draws.
enum FramePrefix<'a> {
    /// Bytes written as they are, such as clearing the previous popup. A
    /// filter edit appends a scroll, because its clear also covers the
    /// filter text on the edit line and must run before the scroll.
    Clear(&'a [u8]),
    /// Scroll bytes for `rows` rows, then a clear of what the previous popup
    /// `(row, height)`, given in rows before the scroll, leaves outside the
    /// new popup.
    Scroll {
        bytes: &'a [u8],
        rows: u16,
        prev_popup: Option<(u16, u16)>,
    },
}

/// Text a cancelled session leaves in the buffer: the filter the user
/// extended, or nothing when it still equals the typed prefix.
fn cancel_text(app: &App) -> &str {
    if app.filter_text() != app.prefix {
        app.filter_text()
    } else {
        ""
    }
}

fn init_tracing() {
    if std::env::var_os("RUST_LOG").is_none() {
        return;
    }

    let filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(e) => {
            eprintln!("daemon: invalid RUST_LOG: {}", e);
            return;
        }
    };

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}

/// Whether `line` ends a candidate list. A candidate named `END` arrives with
/// its tab-separated columns, so only the bare word is the terminator.
fn is_end_line(line: &str) -> bool {
    matches!(line, "END" | "END\n" | "END\r\n")
}

pub fn read_tsv_payload(reader: &mut impl BufRead) -> Result<String, String> {
    let mut tsv = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.is_empty() {
            break;
        }
        if is_end_line(&line) {
            break;
        }
        if tsv.len() + line.len() > MAX_CANDIDATE_BYTES {
            // Drain remaining lines until END
            loop {
                let mut drain = String::new();
                if reader.read_line(&mut drain).is_err() || drain.is_empty() || is_end_line(&drain)
                {
                    break;
                }
            }
            return Err("payload too large".to_string());
        }
        tsv.push_str(&line);
    }
    Ok(tsv)
}

fn read_text_line(reader: &mut impl BufRead) -> io::Result<String> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::{
        CompleteParams, DaemonServer, FramePrefix, RenderParams, read_prefix_and_candidates,
        read_text_line,
    };
    use crate::config::Config;
    use crate::fuzzy::FuzzyMatcher;
    use crate::protocol::{TextCompleteRequest, TextCompleteResult, TextFrameHeader};
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader, Cursor, Read, Write};
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;
    use std::sync::Arc;

    fn read_frame_bytes<R: BufRead>(reader: &mut R) -> (String, Vec<u8>) {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        assert!(header.starts_with("FRAME "), "header was: {header:?}");

        let tty_len = header
            .split_whitespace()
            .last()
            .and_then(|token| token.parse::<usize>().ok())
            .expect("tty_len in frame header");
        let mut tty_bytes = vec![0; tty_len];
        reader.read_exact(&mut tty_bytes).unwrap();
        (header, tty_bytes)
    }

    fn read_frame<R: BufRead>(reader: &mut R) -> (String, String) {
        let (header, tty_bytes) = read_frame_bytes(reader);
        (header, String::from_utf8_lossy(&tty_bytes).into_owned())
    }

    enum SessionMessage<'a> {
        Key(&'a [u8]),
        Resize {
            cursor_row: u16,
            cursor_col: u16,
            term_cols: u16,
            term_rows: u16,
        },
    }

    fn session_input(messages: &[SessionMessage<'_>]) -> Vec<u8> {
        let mut input = Vec::new();
        for message in messages {
            match message {
                SessionMessage::Key(bytes) => {
                    writeln!(&mut input, "KEY {}", bytes.len()).unwrap();
                    input.extend_from_slice(bytes);
                }
                SessionMessage::Resize {
                    cursor_row,
                    cursor_col,
                    term_cols,
                    term_rows,
                } => {
                    writeln!(
                        &mut input,
                        "RESIZE {cursor_row} {cursor_col} {term_cols} {term_rows}"
                    )
                    .unwrap();
                }
            }
        }
        input
    }

    fn run_complete_session(
        server: &mut DaemonServer,
        params: CompleteParams,
        tsv: &str,
        messages: &[SessionMessage<'_>],
    ) -> BufReader<Cursor<Vec<u8>>> {
        let input = session_input(messages);
        let mut reader = BufReader::new(Cursor::new(input));
        let mut writer = Vec::new();
        server.handle_complete(&mut reader, &mut writer, params, tsv);
        BufReader::new(Cursor::new(writer))
    }

    fn read_done<R: BufRead>(reader: &mut R) -> (String, String) {
        let mut done = String::new();
        reader.read_line(&mut done).unwrap();
        let mut apply = String::new();
        reader.read_line(&mut apply).unwrap();
        (done, apply)
    }

    fn text_request_input(header: &str, prefix: &str, tsv: Option<&str>) -> Vec<u8> {
        let mut input = Vec::new();
        writeln!(&mut input, "{header}").unwrap();
        writeln!(&mut input, "{prefix}").unwrap();
        if let Some(tsv) = tsv {
            write!(&mut input, "{tsv}").unwrap();
        }
        writeln!(&mut input, "END").unwrap();
        input
    }

    fn run_text_request(server: &mut DaemonServer, input: Vec<u8>) -> Vec<u8> {
        let (mut client_stream, server_stream) = UnixStream::pair().unwrap();
        client_stream.write_all(&input).unwrap();
        client_stream.shutdown(Shutdown::Write).unwrap();

        {
            let mut reader = BufReader::new(&server_stream);
            server.handle_text_connection(&mut reader, &server_stream);
        }

        drop(server_stream);

        let mut output = Vec::new();
        client_stream.read_to_end(&mut output).unwrap();
        output
    }

    fn run_connection(server: &mut DaemonServer, input: &[u8]) -> Vec<u8> {
        let (mut client, connection) = UnixStream::pair().unwrap();
        client.write_all(input).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        server.handle_connection(connection);
        let mut output = Vec::new();
        client.read_to_end(&mut output).unwrap();
        output
    }

    fn snapshot_request(
        header: &str,
        before_cursor: &str,
        prefix: &str,
        tsv: Option<&str>,
    ) -> Vec<u8> {
        let mut input = format!("{header}\n").into_bytes();
        crate::protocol::Snapshot::from_fields(
            ["7", "3", "/work", "/home/u", "on", before_cursor, ""].map(|f| f.as_bytes().to_vec()),
        )
        .write_to(&mut input)
        .unwrap();
        input.extend_from_slice(&text_request_input("", prefix, tsv)[1..]);
        input
    }

    fn first_line(output: &[u8]) -> String {
        String::from_utf8_lossy(output)
            .lines()
            .next()
            .unwrap_or("")
            .to_string()
    }

    #[test]
    fn snapshot_names_the_cache_entry_a_later_probe_finds() {
        let mut server = test_server();
        let store = "render+snapshot 2 1 100 24 popup_key=7 candidates_present=1";
        let probe = "render+snapshot 2 1 100 24 popup_key=7";
        let tsv = "alpha\t\t\nalto\t\t\n";

        let stored = run_text_request(
            &mut server,
            snapshot_request(store, "git add al", "al", Some(tsv)),
        );
        assert!(
            first_line(&stored).starts_with("OK "),
            "{}",
            first_line(&stored)
        );

        // The same word position, with the same word typed.
        let hit = run_text_request(
            &mut server,
            snapshot_request(probe, "git add al", "al", None),
        );
        assert!(
            first_line(&hit).contains(" filtered_count=2 "),
            "{}",
            first_line(&hit)
        );

        // Another word position has no entry.
        let miss = run_text_request(
            &mut server,
            snapshot_request(probe, "git rm al", "al", None),
        );
        assert_eq!(first_line(&miss), "CACHE_MISS");
    }

    #[test]
    fn set_gathered_for_a_word_that_starts_elsewhere_is_not_stored() {
        let mut server = test_server();
        let store = "render+snapshot 2 1 100 24 popup_key=7 candidates_present=1";
        let probe = "render+snapshot 2 1 100 24 popup_key=8";
        // Native completion says the word is "al"; the text after the last
        // space is ">al", which is what a later probe would ask with.
        let stored = run_text_request(
            &mut server,
            snapshot_request(store, "git log >al", "al", Some("alpha\t\t\n")),
        );
        assert!(
            first_line(&stored).starts_with("OK "),
            "{}",
            first_line(&stored)
        );
        // Another line reaches the same word position with the same word
        // typed, where the set does not belong.
        let miss = run_text_request(
            &mut server,
            snapshot_request(probe, "git log al", "al", None),
        );
        assert_eq!(first_line(&miss), "CACHE_MISS");
    }

    #[test]
    fn malformed_snapshot_gets_an_error_line() {
        let output = run_text_request(
            &mut test_server(),
            b"render+snapshot 2 1 100 24\nnot-a-length\n".to_vec(),
        );
        assert!(
            first_line(&output).starts_with("ERROR "),
            "{}",
            first_line(&output)
        );
    }

    #[test]
    fn unknown_text_request_gets_an_error_line() {
        let output = run_connection(&mut test_server(), b"frobnicate 1 2\n");
        assert_eq!(output, b"ERROR unknown request\n");
    }

    #[test]
    fn text_request_that_is_not_utf8_gets_an_error_line() {
        let output = run_connection(&mut test_server(), b"ping\xff\n");
        assert_eq!(output, b"ERROR unknown request\n");
    }

    #[test]
    fn only_the_bare_word_ends_a_candidate_list() {
        for end in ["END", "END\n", "END\r\n"] {
            assert!(super::is_end_line(end), "{end:?}");
        }
        for candidate in ["END\t\t\n", "END \n", " END\n", "ENDIF\n", "END\r"] {
            assert!(!super::is_end_line(candidate), "{candidate:?}");
        }
    }

    #[test]
    fn unreadable_binary_request_gets_an_error_response() {
        // A length of one and a command byte no version defines.
        let output = run_connection(&mut test_server(), &[0, 0, 0, 1, 0xff]);
        let response = crate::protocol::Response::deserialize(&mut output.as_slice()).unwrap();
        assert!(
            matches!(response, crate::protocol::Response::Error(_)),
            "{response:?}"
        );
    }

    #[test]
    fn candidate_named_end_is_not_the_end_of_the_list() {
        let tsv = "END\t\t\nENDIF\t\t\n";
        let input = text_request_input("render 2 1 100 24 candidates_present=1", "", Some(tsv));
        let output = run_text_request(&mut test_server(), input);
        let rendered = String::from_utf8_lossy(&output);
        assert!(rendered.contains(" filtered_count=2 "), "{rendered}");
        assert_eq!(
            super::read_tsv_payload(&mut format!("{tsv}END\n").as_bytes()).as_deref(),
            Ok(tsv)
        );
    }

    #[test]
    fn filesystem_snapshots_are_request_local_and_survive_cache_reuse() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        std::fs::write(first.path().join("same first"), "").unwrap();
        std::fs::write(second.path().join("same second"), "").unwrap();
        let mut server = test_server();
        for (directory, key, expected) in [
            (first.path(), "first", "same first"),
            (second.path(), "second", "same second"),
        ] {
            let mut request = format!(
                "render-files 2 1 100 24 context_key={key} popup_key={key} candidates_present=1\n"
            )
            .into_bytes();
            crate::protocol::write_filesystem_query(
                &mut request,
                &crate::filesystem::FilesystemQuery {
                    cwd: directory.into(),
                    path_prefix: "same".into(),
                    insertion_prefix: "same".into(),
                    options: Default::default(),
                },
            )
            .unwrap();
            request.extend_from_slice(b"same\nEND\n");
            let output = run_text_request(&mut server, request);
            assert!(
                output.starts_with(b"OK "),
                "{:?}",
                String::from_utf8_lossy(&output)
            );
            assert_eq!(
                server.candidate_cache.get_raw(key).unwrap().filesystem[0]
                    .literal_path
                    .as_deref(),
                Some(std::path::Path::new(expected))
            );
        }
        std::fs::remove_file(first.path().join("same first")).unwrap();
        for key in ["context_key=first", "popup_key=second"] {
            let legacy = run_text_request(
                &mut server,
                text_request_input(
                    &format!("complete 2 1 100 24 {key} accept_single=1"),
                    "same",
                    None,
                ),
            );
            assert_eq!(
                read_text_complete_result(&legacy),
                TextCompleteResult::rejected_edit()
            );
        }
        // The stored snapshot must remain available without enumerating the now-empty directory.
        let cached = run_text_request(
            &mut server,
            text_request_input(
                "complete 2 1 100 24 context_key=first accept_single=1 literal_paths=1",
                "same",
                None,
            ),
        );
        let result = read_text_complete_result(&cached);
        assert_eq!(result.literal_path.as_deref(), Some("same first"));
        let active = run_text_request(
            &mut server,
            text_request_input(
                "complete 2 1 100 24 popup_key=second accept_single=1 literal_paths=1",
                "same",
                None,
            ),
        );
        assert_eq!(
            read_text_complete_result(&active).literal_path.as_deref(),
            Some("same second")
        );
        for worker in server.workers.drain(..) {
            worker.join().unwrap();
        }
    }

    #[test]
    fn invalidating_snapshots_leaves_no_old_eviction_positions() {
        let mut server = test_server();
        server.store_cached_tsv("retry", "f".into(), String::new(), Arc::default());
        server.store_active_popup("retry", "f".into(), String::new(), Arc::default());
        server.store_cached_tsv("other", "f".into(), String::new(), Arc::default());
        server.store_active_popup("other", "f".into(), String::new(), Arc::default());
        server.invalidate_snapshots(Some("retry"), Some("retry"));
        assert!(!server.candidate_cache.contains_key("retry"));
        assert!(!server.active_popups.contains_key("retry"));
        server.store_cached_tsv("retry", "fo".into(), String::new(), Arc::default());
        server.store_active_popup("retry", "fo".into(), String::new(), Arc::default());
        assert_eq!(server.candidate_cache.order(), ["other", "retry"]);
        assert_eq!(server.active_popups.order(), ["other", "retry"]);
    }

    #[test]
    fn literal_candidate_boundary_keeps_path_and_suffix_separate() {
        let mut candidate =
            crate::candidate::Candidate::parse_line("./directory/\tdirectory\tdirectory");
        candidate.literal_path = Some(PathBuf::from("./directory").into());
        for (configured, dismiss, expected) in [
            ("/", false, "/"),
            ("/", true, "/"),
            ("", false, ""),
            ("", true, " "),
            ("!", false, "!"),
            ("!", true, "! "),
        ] {
            let suffixes =
                crate::config::SuffixConfig::default().with_override("directory", configured);
            let result = super::ApplyResult::confirm(candidate.text.clone())
                .with_literal_candidate(&candidate, &suffixes, dismiss);
            assert_eq!(result.literal_path.as_deref(), Some("./directory"));
            assert_eq!(result.literal_suffix, expected);
            assert_eq!(
                result.chain,
                expected.ends_with(|c| c == ' ' || std::path::is_separator(c))
            );
        }
        let mut trailing = crate::candidate::Candidate::parse_line("trailing \tfile\tfile");
        trailing.literal_path = Some(PathBuf::from("trailing ").into());
        let empty = crate::config::SuffixConfig::default().with_override("file", "");
        let confirm = super::ApplyResult::confirm(trailing.text.clone())
            .with_literal_candidate(&trailing, &empty, false);
        assert_eq!(confirm.literal_path.as_deref(), Some("trailing "));
        assert!(confirm.literal_suffix.is_empty());
        assert!(
            !confirm.chain,
            "a quoted filename space is not an insertion separator"
        );
        let dismiss = super::ApplyResult::dismiss_with_space(trailing.text.clone())
            .with_literal_candidate(&trailing, &empty, true);
        assert_eq!(dismiss.literal_suffix, " ");
        assert!(dismiss.chain);
        #[cfg(unix)]
        {
            // The public model cannot turn an invalid path into a different UTF-8 filename.
            use std::os::unix::ffi::OsStringExt;
            candidate.literal_path =
                Some(PathBuf::from(std::ffi::OsString::from_vec(vec![b'a', 0xff])).into());
            let result = super::ApplyResult::confirm("unusable".into()).with_literal_candidate(
                &candidate,
                &crate::config::SuffixConfig::default(),
                false,
            );
            assert_eq!(result.code, 1);
            assert!(result.literal_path.is_none());
            assert!(result.text.is_empty());
        }
    }

    #[test]
    fn filesystem_single_selection_carries_literal_path() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("space name"), "").unwrap();
        let files = crate::filesystem::FilesystemQuery {
            cwd: temp.path().into(),
            path_prefix: "space".into(),
            insertion_prefix: "space".into(),
            options: Default::default(),
        }
        .collect()
        .unwrap();
        assert_eq!(files.len(), 1);
        let mut server = DaemonServer::new(PathBuf::new());
        let mut output = Vec::new();
        server.handle_complete(
            &mut std::io::Cursor::new(Vec::<u8>::new()),
            &mut output,
            CompleteParams {
                filesystem: files.into(),
                prefix: "space".into(),
                cursor_row: 2,
                cursor_col: 1,
                term_cols: 100,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: true,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "",
        );
        let mut reader = std::io::Cursor::new(output.clone());
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        let result = TextCompleteResult::read_from(&mut reader, header.trim_end());
        assert!(
            result.is_ok(),
            "{:?}: {:?}",
            String::from_utf8(output),
            result
        );
        assert_eq!(result.unwrap().literal_path.as_deref(), Some("space name"));
    }

    #[test]
    fn idle_complete_does_not_block_another_pane_or_control_requests() {
        use crate::protocol::{Request, Response};
        use std::time::Duration;

        let mut server = DaemonServer::new(PathBuf::new());
        server.config = Config::default();
        server.key_bindings = server.config.key_bindings();
        let mut clients = Vec::new();
        let mut connections = Vec::new();
        for _ in 0..4 {
            let (client, connection) = UnixStream::pair().unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            clients.push(client);
            connections.push(connection);
        }
        let worker = std::thread::spawn(move || {
            for (index, connection) in connections.into_iter().enumerate() {
                assert_eq!(server.handle_connection(connection), index == 3);
            }
        });

        // Leave both panes waiting for input after their initial frame.
        for client in &mut clients[..2] {
            client
                .write_all(&text_request_input(
                    "complete 5 2 80 24",
                    "",
                    Some("alpha\t\nbeta\t\n"),
                ))
                .unwrap();
            let mut reader = BufReader::new(client);
            let mut header = String::new();
            reader.read_line(&mut header).unwrap();
            assert!(header.starts_with("FRAME "), "{header}");
            let length: usize = header.split_whitespace().last().unwrap().parse().unwrap();
            let mut frame = vec![0; length];
            reader.read_exact(&mut frame).unwrap();
        }
        clients[2].write_all(&Request::Ping.serialize()).unwrap();
        assert!(Response::deserialize(&mut BufReader::new(&clients[2])).is_ok());
        clients[3]
            .write_all(&Request::Shutdown.serialize())
            .unwrap();
        assert!(Response::deserialize(&mut BufReader::new(&clients[3])).is_ok());
        worker.join().unwrap();
    }

    #[test]
    fn complete_handoff_preserves_prefetched_key_bytes() {
        let mut server = DaemonServer::new(PathBuf::new());
        server.config = Config::default();
        server.key_bindings = server.config.key_bindings();
        let mut input = text_request_input("complete 5 2 80 24", "al", Some("alpha\t\nbeta\t\n"));
        input.extend_from_slice(b"KEY 1\n\r");
        let output = run_text_request(&mut server, input);
        let mut reader = BufReader::new(Cursor::new(output));
        let _ = read_frame(&mut reader);
        let (done, _) = read_done(&mut reader);
        assert!(done.starts_with("DONE 0 alpha"), "{done}");
    }

    fn read_text_ok(bytes: &[u8]) -> (String, String) {
        let mut reader = BufReader::new(Cursor::new(bytes));
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        assert!(header.starts_with("OK "), "header was: {header:?}");
        let tty_len = header
            .split_whitespace()
            .find_map(|token| token.strip_prefix("tty_len="))
            .and_then(|value| value.parse::<usize>().ok())
            .expect("tty_len in OK header");
        let mut tty_bytes = vec![0; tty_len];
        reader.read_exact(&mut tty_bytes).unwrap();
        (header, String::from_utf8_lossy(&tty_bytes).into_owned())
    }

    fn read_text_complete_result(bytes: &[u8]) -> TextCompleteResult {
        let mut reader = BufReader::new(Cursor::new(bytes));
        let mut done = String::new();
        reader.read_line(&mut done).unwrap();
        TextCompleteResult::read_from(&mut reader, done.trim_end_matches(['\r', '\n'])).unwrap()
    }

    fn test_server() -> DaemonServer {
        let config = Config::default();
        let theme = config.theme();
        let key_bindings = config.key_bindings();
        DaemonServer {
            config,
            config_gen: 1,
            theme,
            key_bindings,
            config_reloader: None,
            socket_path: PathBuf::from("/tmp/zacrs-test.sock"),
            fuzzy: Some(FuzzyMatcher::new()),
            candidate_cache: super::CandidateCache::default(),
            directory_cache: super::DirectoryListingCache::default(),
            active_popups: super::ActivePopupCache::new(super::ACTIVE_POPUP_MAX_ENTRIES),
            abbreviation_sessions: HashMap::new(),
            dialogues: super::DialogueManager::default(),
            async_runtime: None,
            workers: Vec::new(),
        }
    }

    #[test]
    fn config_reload_keeps_previous_settings_on_errors_and_missing_files() {
        use crate::config::ConfigReloader;
        use crate::input::Action;
        use crossterm::style::Color;
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut server = test_server();
        server.config_reloader = Some(ConfigReloader::new(path.clone()));
        fs::write(
            &path,
            "[completion]\nauto_insert_unambiguous = false\n\
             [theme]\nborder = 'blue'\n[keybindings]\ntab = 'page-down'\n\
             [abbreviations]\ngs = 'git status'",
        )
        .unwrap();
        server.maybe_reload_config();

        let assert_previous = |server: &DaemonServer| {
            assert!(!server.config.auto_insert_unambiguous);
            assert_eq!(server.theme.border, Some(Color::Blue));
            assert_eq!(server.key_bindings.tab, Action::PageDown);
            assert_eq!(server.config.abbreviations[0].expansion, "git status");
        };
        assert_previous(&server);

        fs::write(&path, "[theme]\nborder = 'red'\n[abbreviations]\ngs = '").unwrap();
        server.maybe_reload_config();
        assert_previous(&server);
        fs::remove_file(&path).unwrap();
        server.maybe_reload_config();
        assert_previous(&server);
        fs::create_dir(&path).unwrap();
        server.maybe_reload_config();
        assert_previous(&server);
        fs::remove_dir(&path).unwrap();

        // An explicitly empty, valid file restores defaults.
        fs::write(&path, "").unwrap();
        server.maybe_reload_config();
        assert!(server.config.auto_insert_unambiguous);
        assert_eq!(server.theme.border, Config::default().theme().border);
        assert_eq!(server.key_bindings.tab, Action::MoveDown);
        assert!(server.config.abbreviations.is_empty());
    }

    #[test]
    fn config_reload_updates_partial_matches_without_regathering_native_candidates() {
        use crate::config::ConfigReloader;
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut server = test_server();
        server.config_reloader = Some(ConfigReloader::new(path.clone()));
        server.store_cached_tsv(
            "ctx",
            "st".into(),
            "status\tcommand\tcommand\n".into(),
            Arc::default(),
        );

        for expansion in ["git status", "git status --short"] {
            fs::write(&path, format!("[abbreviations]\ngstatus = '{expansion}'")).unwrap();
            server.maybe_reload_config();
            // The infix query also matches an abbreviation that was never in
            // the shell's cached TSV. Native candidates keep their ranking.
            let output = run_text_request(
                &mut server,
                text_request_input(
                    "render 5 2 80 24 selected=0 context_key=ctx command_position=1",
                    "st",
                    None,
                ),
            );
            let (header, tty) = read_text_ok(&output);
            assert!(header.contains("filtered_count=2"), "{header}");
            assert!(header.contains("selected_original_idx=0"), "{header}");
            assert!(tty.contains(expansion), "{tty:?}");
        }

        fs::write(&path, "").unwrap();
        server.maybe_reload_config();
        let output = run_text_request(
            &mut server,
            text_request_input(
                "render 5 2 80 24 context_key=ctx command_position=1",
                "st",
                None,
            ),
        );
        let (header, tty) = read_text_ok(&output);
        assert!(header.contains("filtered_count=1"), "{header}");
        assert!(!tty.contains("git status"), "{tty:?}");
    }

    #[test]
    fn kind_order_reload_reorders_cached_candidates_and_preserves_valid_settings() {
        use crate::config::ConfigReloader;
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut server = test_server();
        server.config_reloader = Some(ConfigReloader::new(path.clone()));
        server.store_cached_tsv(
            "ctx",
            "gs".into(),
            "gs\tcommand-label\tcommand\ngs\tfile-label\tfile\n".into(),
            Arc::default(),
        );
        let mut previous_token = None;
        for (value, expected_index, changes) in [
            ("[]", 1, true),
            ("['abbreviation']", 2, true),
            ("['command']", 0, true),
            ("['file', 'file']", 0, false),
            ("[]", 1, true),
        ] {
            fs::write(
                &path,
                format!("[completion]\nkind_order = {value}\n[abbreviations]\ngs = 'git status'\n"),
            )
            .unwrap();
            server.maybe_reload_config();
            let output = run_text_request(
                &mut server,
                text_request_input(
                    "render 5 2 80 24 selected=0 context_key=ctx command_position=1",
                    "gs",
                    None,
                ),
            );
            let (header, _) = read_text_ok(&output);
            assert!(
                header.contains(&format!("selected_original_idx={expected_index}")),
                "{header}"
            );
            let token = header
                .split_whitespace()
                .find(|part| part.starts_with("reuse_token="))
                .unwrap()
                .to_string();
            if let Some(previous) = previous_token {
                assert_eq!(token != previous, changes, "{value}");
            }
            previous_token = Some(token);
        }
    }

    #[test]
    fn complete_session_retains_kind_order_during_reload() {
        use crate::config::ConfigReloader;
        use std::fs;
        use std::time::Duration;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut server = test_server();
        server.config_reloader = Some(ConfigReloader::new(path.clone()));
        fs::write(
            &path,
            "[completion]\nkind_order = ['abbreviation']\n[abbreviations]\ngs = 'git status'",
        )
        .unwrap();
        server.maybe_reload_config();
        let (mut client, connection) = UnixStream::pair().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        client
            .write_all(&text_request_input(
                "complete 5 2 80 24 command_position=1",
                "gs",
                Some("gs\t\tcommand\n"),
            ))
            .unwrap();
        assert!(!server.handle_connection(connection));
        let mut reader = BufReader::new(client.try_clone().unwrap());
        let _ = read_frame(&mut reader);

        fs::write(
            &path,
            "[completion]\nkind_order = ['command']\n[abbreviations]\ngs = 'git status'",
        )
        .unwrap();
        server.maybe_reload_config();
        client.write_all(b"KEY 1\n\r").unwrap();
        let (done, _) = read_done(&mut reader);
        assert!(done.starts_with("DONE 0 git status"), "{done}");
        for worker in server.workers.drain(..) {
            worker.join().unwrap();
        }
        let mut output = Vec::new();
        let app = server
            .setup_session(
                &mut output,
                "gs".into(),
                5,
                2,
                80,
                24,
                "gs\t\tcommand\n",
                true,
                None,
                Arc::default(),
            )
            .unwrap();
        assert_eq!(app.selected_candidate().unwrap().kind, "command");
    }

    #[test]
    fn complete_session_keeps_its_settings_while_config_is_reloaded() {
        use crate::config::ConfigReloader;
        use std::fs;
        use std::time::Duration;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut server = test_server();
        server.config_reloader = Some(ConfigReloader::new(path.clone()));
        fs::write(&path, "[suffix]\ncommand = '!'").unwrap();
        server.maybe_reload_config();
        let (mut client, connection) = UnixStream::pair().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        client
            .write_all(&text_request_input(
                "complete 5 2 80 24",
                "st",
                Some("status\tcommand\tcommand\nstash\tcommand\tcommand\n"),
            ))
            .unwrap();
        assert!(!server.handle_connection(connection));
        let mut reader = BufReader::new(client.try_clone().unwrap());
        let _ = read_frame(&mut reader);

        fs::write(&path, "[suffix]\ncommand = '???'").unwrap();
        server.maybe_reload_config();
        assert_eq!(
            server.config.suffixes.suffix_for_kind("command"),
            Some("???")
        );
        client.write_all(b"KEY 1\n\r").unwrap();
        let (done, _) = read_done(&mut reader);
        assert!(done.starts_with("DONE 0 stash!"), "{done}");
    }

    #[test]
    fn undecodable_abbreviation_frame_invalidates_the_session() {
        use crate::protocol::AbbreviationObservation as Event;
        let mut server = test_server();
        server.config.expand_abbreviation_on_enter = true;
        server.abbreviation_event("shell", Event::Reset);
        let mut input = b"abbreviation shell select 3\n1\n0\n1\n1\n4\ngs ".to_vec();
        input.extend_from_slice(&[0xff, b'\n']);
        assert_eq!(
            run_text_request(&mut server, input),
            b"ERROR abbreviation-frame\n"
        );
        assert!(!server.abbreviation_sessions.contains_key("shell"));
    }

    #[test]
    fn abbreviation_sessions_use_adapter_facts_and_isolate_choices() {
        use crate::protocol::AbbreviationObservation as Event;
        let mut server = test_server();
        server.config.expand_abbreviation_on_enter = true;
        server
            .config
            .abbreviations
            .push(crate::config::Abbreviation {
                trigger: "gs".into(),
                expansion: "git status".into(),
                description: String::new(),
                when: Default::default(),
            });
        let accept = || Event::Accept {
            buffer: "gs",
            head: Some("gs"),
            target: Some(crate::abbreviation::CommandTarget {
                trigger: "gs".into(),
                start: 0,
                end: 2,
                command_context: "gs".into(),
            }),
        };
        assert!(server.abbreviation_event("lost", accept()).is_none());
        server.abbreviation_event("one", Event::Reset);
        server.abbreviation_event("two", Event::Reset);
        server.abbreviation_event(
            "one",
            Event::Select {
                edit_start: 0,
                applied: true,
                head: Some("gs"),
                head_start: 0,
            },
        );

        assert!(server.abbreviation_event("one", accept()).is_none());
        assert_eq!(
            server.abbreviation_event("two", accept()).unwrap().text,
            "git status"
        );
        server.abbreviation_event("one", Event::Reset);
        server.abbreviation_event(
            "one",
            Event::Select {
                edit_start: 0,
                applied: true,
                head: Some("gs"),
                head_start: 0,
            },
        );
        server.abbreviation_event(
            "one",
            Event::Select {
                edit_start: 4,
                applied: true,
                head: Some("gsx"),
                head_start: 0,
            },
        );
        assert!(server.abbreviation_event("one", accept()).is_some());
        assert!(server.abbreviation_event("one", accept()).is_none());
        for n in 0..140 {
            server.abbreviation_event(&format!("session{n}"), Event::Reset);
        }
        assert!(server.abbreviation_sessions.len() <= 128);
    }

    fn assert_passthrough_key(prefix: &str, key: &[u8], expected_done: &str) {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: prefix.to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngizmo\tcommand\tcommand\n",
            &[SessionMessage::Key(key)],
        );

        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), expected_done);
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=0 execute=0 restore_hex=6769"
        );
    }

    #[test]
    fn read_text_line_preserves_spaces() {
        let data = Cursor::new(b"  My Dir  \n");
        let mut reader = BufReader::new(data);

        let line = read_text_line(&mut reader).unwrap();

        assert_eq!(line, "  My Dir  ");
    }

    #[test]
    fn read_text_line_handles_empty_line() {
        let data = Cursor::new(b"\n");
        let mut reader = BufReader::new(data);

        let line = read_text_line(&mut reader).unwrap();

        assert_eq!(line, "");
    }

    #[test]
    fn handle_render_empty_after_filter_returns_empty() {
        let mut server = test_server();
        // Candidates exist but prefix "zzz" matches none after fuzzy filter
        let response = server.handle_render(
            RenderParams {
                filesystem: Arc::default(),
                prefix: "zzz".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                selected: None,
                command_position: false,
                command_context: None,
            },
            b"git\tcommand\tcommand\ngrep\tcommand\tcommand\n",
        );

        assert!(
            matches!(response, crate::protocol::Response::Empty),
            "expected Empty when no candidates match filter"
        );
        assert!(server.fuzzy.is_some());
    }

    #[test]
    fn handle_render_includes_reuse_token_metadata() {
        let mut server = test_server();
        let response = server.handle_render(
            RenderParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                selected: None,
                command_position: false,
                command_context: None,
            },
            b"git\tcommand\tcommand\n",
        );

        match response {
            crate::protocol::Response::Success { metadata, .. } => {
                let metadata = metadata.unwrap();
                assert!(metadata.contains("reuse_token="));
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    #[test]
    fn filesystem_preview_keeps_typed_filter_when_auto_insert_enabled() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("project-a"), "").unwrap();
        std::fs::write(temp.path().join("project-b"), "").unwrap();
        let files: Arc<[crate::candidate::Candidate]> = crate::filesystem::FilesystemQuery {
            cwd: temp.path().into(),
            path_prefix: "p".into(),
            insertion_prefix: "p".into(),
            options: Default::default(),
        }
        .collect()
        .unwrap()
        .into();
        let preview = |auto_insert| {
            let mut server = test_server();
            server.config.auto_insert_unambiguous = auto_insert;
            match server.handle_render(
                RenderParams {
                    filesystem: files.clone(),
                    prefix: "p".into(),
                    cursor_row: 5,
                    cursor_col: 2,
                    term_cols: 80,
                    term_rows: 24,
                    selected: None,
                    command_position: false,
                    command_context: None,
                },
                b"",
            ) {
                crate::protocol::Response::Success { tty_bytes, .. } => tty_bytes,
                other => panic!("expected filesystem preview, got {other:?}"),
            }
        };
        assert_eq!(preview(true), preview(false));
    }

    #[test]
    fn handle_render_never_emits_common_prefix() {
        // Render metadata is for popup position only; auto-insert travels via
        // FRAME headers in the complete path.  common_prefix must be absent
        // regardless of auto_insert_unambiguous.
        for auto_insert in [true, false] {
            let mut server = test_server();
            server.config.auto_insert_unambiguous = auto_insert;
            let response = server.handle_render(
                RenderParams {
                    filesystem: Arc::default(),
                    prefix: "gi".to_string(),
                    cursor_row: 5,
                    cursor_col: 2,
                    term_cols: 80,
                    term_rows: 24,
                    selected: None,
                    command_position: false,
                    command_context: None,
                },
                b"git-log\tcommand\tcommand\ngit-status\tcommand\tcommand\n",
            );

            match response {
                crate::protocol::Response::Success { metadata, .. } => {
                    let metadata = metadata.unwrap();
                    assert!(
                        !metadata.contains("common_prefix="),
                        "common_prefix must be absent from render metadata \
                         (auto_insert={auto_insert}): {metadata}"
                    );
                }
                other => panic!("unexpected response: {other:?}"),
            }
        }
    }

    #[test]
    fn send_frame_control_char_in_common_prefix_omitted() {
        use crate::app::App;
        use crate::candidate::Candidate;
        let server = test_server();
        let app = App::new(
            vec![Candidate {
                text: "git-log".to_string(),
                description: String::new(),
                kind: "command".to_string(),
                insert_text: None,
                cursor_offset: None,
                literal_path: None,
                source_group: Default::default(),
                ..Candidate::default()
            }],
            "g".to_string(),
            5,
            80,
        );
        for ctrl in ["\t", "\r", "\n", "\x1b", "\x7f"] {
            let prefix = format!("git{ctrl}log");
            let mut output = Vec::new();
            let mut frame = Vec::new();
            server
                .send_frame(
                    &mut output,
                    &mut frame,
                    &app,
                    FramePrefix::Clear(&[]),
                    true,
                    Some(&prefix),
                )
                .unwrap();
            let header = String::from_utf8_lossy(&output);
            assert!(
                !header.contains("common_prefix="),
                "control char {ctrl:?} should suppress common_prefix in: {header}"
            );
        }
    }

    #[test]
    fn handle_complete_initial_frame_includes_common_prefix_when_enabled() {
        // With auto_insert_unambiguous=true, the first FRAME header must carry
        // common_prefix= when candidates share a longer prefix than the typed input.
        let mut server = test_server();
        server.config.auto_insert_unambiguous = true;
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git-log\tcommand\tcommand\ngit-status\tcommand\tcommand\n",
            &[],
        );
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        assert!(
            header.contains("common_prefix=git-"),
            "initial FRAME must contain common_prefix=git- when auto_insert enabled: {header}"
        );
    }

    #[test]
    fn handle_complete_sends_initial_frame_for_new_popup() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngizmo\tcommand\tcommand\n",
            &[],
        );
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        assert!(header.starts_with("FRAME "));
    }

    #[test]
    fn handle_complete_reuse_popup_redraws_popup_without_filter_line() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: true,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngizmo\tcommand\tcommand\n",
            &[],
        );
        let (header, tty) = read_frame(&mut reader);
        assert!(header.starts_with("FRAME "));
        assert!(tty.contains("┌"));
        assert!(!tty.contains("\u{1b}[6;1Hgi"));
    }

    #[test]
    fn handle_complete_initial_frame_includes_popup_border() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\n",
            &[],
        );
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        assert!(header.starts_with("FRAME "));

        let tty_len = header
            .split_whitespace()
            .last()
            .and_then(|token| token.parse::<usize>().ok())
            .expect("tty_len in frame header");
        let mut tty_bytes = vec![0; tty_len];
        reader.read_exact(&mut tty_bytes).unwrap();
        let tty = String::from_utf8_lossy(&tty_bytes);
        assert!(tty.contains("┌"));
        assert!(tty.contains("git"));
    }

    #[test]
    fn open_popup_stays_below_the_cursor_when_editing_matches_more() {
        let mut server = test_server();
        // The common prefix keeps the first candidate's case, so the filter
        // starts as `doC` and matches one candidate; Backspace to `do`
        // matches all three, which need two more rows than the screen has
        // below the cursor.
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                prefix: "do".to_string(),
                cursor_row: 20,
                cursor_col: 2,
                ..complete_params_for_terminal(80, 24, false)
            },
            "doCa\t\t\ndoca\t\t\ndocb\t\t\n",
            &[SessionMessage::Key(b"\x7f")],
        );
        let mut frames = Vec::new();
        let mut last_tty = String::new();
        for _ in 0..2 {
            let (header, tty) = read_frame(&mut reader);
            let frame = TextFrameHeader::parse(header.trim_end()).unwrap();
            frames.push((frame.cursor_row, frame.popup_row, frame.popup_height));
            last_tty = tty;
        }
        // One row fits without scrolling. For three, the screen scrolls two
        // lines, and the popup stays right below the cursor.
        assert_eq!(frames, [(20, 21, 3), (18, 19, 5)]);
        // The previous popup is cleared where it was, before the scroll.
        let scroll = last_tty.find("\u{1b}[2S").expect("scroll up by two");
        let clear = last_tty.find("\u{1b}[22;3H").expect("clear of row 21");
        assert!(clear < scroll);
    }

    /// Candidate lines for `gi`: the first `matching` of them match, the
    /// rest never can.
    fn gi_candidates(matching: usize, total: usize) -> String {
        (0..total)
            .map(|i| {
                let name = if i < matching { "gi" } else { "x" };
                format!("{name}{i:03}\tcommand\tcommand\n")
            })
            .collect()
    }

    #[test]
    fn tab_over_the_popup_shown_while_typing_does_not_scroll_again() {
        // Two of 22 candidates match `gi`. On row 20 of 24, the popup drawn
        // while typing scrolls one line for its two rows, not nine for ten.
        let mut server = test_server();
        let tsv = gi_candidates(2, 22);
        let response = server.handle_render(
            RenderParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 20,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                selected: None,
                command_position: false,
                command_context: None,
            },
            tsv.as_bytes(),
        );
        let crate::protocol::Response::Success { metadata, .. } = response else {
            panic!("expected Success, got {response:?}");
        };
        assert!(metadata.unwrap().contains(" cursor_row=19 "));

        // Tab on the same line, over the popup at the scrolled cursor row.
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                prefix: "gi".to_string(),
                cursor_row: 19,
                cursor_col: 2,
                reuse_popup: true,
                ..complete_params_for_terminal(80, 24, false)
            },
            &tsv,
            &[],
        );
        let (header, _) = read_frame(&mut reader);
        let frame = TextFrameHeader::parse(header.trim_end()).unwrap();
        assert_eq!((frame.cursor_row, frame.popup_row), (19, 20));
    }

    #[test]
    fn tab_scrolls_only_for_the_rows_it_shows() {
        let mut server = test_server();
        server.config.max_rows = 20;
        // One of 200 candidates matches `gi`; the popup needs three rows and
        // finds them below row 20 without scrolling for the limit of 20.
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                prefix: "gi".to_string(),
                cursor_row: 20,
                cursor_col: 2,
                ..complete_params_for_terminal(80, 24, false)
            },
            &gi_candidates(1, 200),
            &[],
        );
        let (header, _) = read_frame(&mut reader);
        let frame = TextFrameHeader::parse(header.trim_end()).unwrap();
        assert_eq!((frame.cursor_row, frame.popup_height), (20, 3));
    }

    #[test]
    fn handle_complete_clears_a_previous_popup_where_the_scroll_moved_it() {
        let mut server = test_server();
        // Ten candidates near the bottom of a 24-row terminal: the session
        // scrolls 9 rows to fit them and draws the popup on rows 12..23
        // (0-based). The terminal scrolls only for the rows shown, so fewer
        // candidates would scroll less.
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                prefix: "g".to_string(),
                cursor_row: 20,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                // Rows 14..18 before the scroll, 5..9 after it: above the new
                // popup, though rows 14 and 15 are inside it before scrolling.
                prev_popup_row: Some(14),
                prev_popup_height: Some(4),
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
                filesystem: Arc::default(),
            },
            &[
                "git", "gizmo", "gcc", "gdb", "gem", "gh", "gio", "go", "gpg", "grep",
            ]
            .map(|name| format!("{name}\tcommand\tcommand\n"))
            .concat(),
            &[],
        );
        let (header, tty) = read_frame(&mut reader);
        let frame = TextFrameHeader::parse(header.trim_end()).unwrap();
        assert_eq!((frame.cursor_row, frame.popup_row), (11, 12));

        let scroll = tty.find("\u{1b}[9S").expect("scroll in frame");
        for row in 6..=9 {
            let clear = format!("\u{1b}[{row};1H\u{1b}[2K");
            let at = tty
                .find(&clear)
                .unwrap_or_else(|| panic!("{clear:?} in {tty:?}"));
            assert!(at > scroll, "{clear:?} before the scroll in {tty:?}");
        }
    }

    #[test]
    fn handle_complete_resize_follows_content_the_terminal_moved() {
        let mut server = test_server();
        // The popup sits on rows 2..8. A taller terminal then pulls 9 lines
        // of scrollback in above it, and the cursor and the old popup move
        // down to rows 10 and 11..17 with them.
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "g".to_string(),
                cursor_row: 1,
                cursor_col: 1,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngizmo\tcommand\tcommand\nghub\tcommand\tcommand\nglow\tcommand\tcommand\n",
            &[SessionMessage::Resize {
                cursor_row: 10,
                cursor_col: 1,
                term_cols: 80,
                term_rows: 33,
            }],
        );
        let (first, _) = read_frame(&mut reader);
        let first = TextFrameHeader::parse(first.trim_end()).unwrap();
        assert_eq!((first.popup_row, first.popup_height), (2, 6));

        let (header, tty) = read_frame(&mut reader);
        let frame = TextFrameHeader::parse(header.trim_end()).unwrap();
        assert_eq!((frame.cursor_row, frame.popup_row), (10, 11));
        // Rows 2..8 now show scrollback, not the popup: leave them alone.
        for row in 3..=8 {
            let clear = format!("\u{1b}[{row};1H\u{1b}[2K");
            assert!(!tty.contains(&clear), "{clear:?} in {tty:?}");
        }
    }

    #[test]
    fn handle_complete_resize_recomputes_popup_geometry() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "g".to_string(),
                cursor_row: 3,
                cursor_col: 35,
                term_cols: 40,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngizmo\tcommand\tcommand\nghub\tcommand\tcommand\nglow\tcommand\tcommand\n",
            &[SessionMessage::Resize {
                cursor_row: 1,
                cursor_col: 20,
                term_cols: 80,
                term_rows: 24,
            }],
        );
        let _ = read_frame(&mut reader);
        let (header, _) = read_frame(&mut reader);
        let frame = TextFrameHeader::parse(header.trim_end()).unwrap();
        assert_eq!(frame.cursor_row, 1);
        assert_eq!(frame.popup_row, 2);
    }

    fn complete_params_for_terminal(
        term_cols: u16,
        term_rows: u16,
        accept_single: bool,
    ) -> CompleteParams {
        CompleteParams {
            filesystem: Arc::default(),
            prefix: "g".to_string(),
            cursor_row: 1,
            cursor_col: 1,
            term_cols,
            term_rows,
            prev_popup_row: None,
            prev_popup_height: None,
            command_position: false,
            command_context: None,
            accept_single,
            reuse_popup: false,
            shift_tab_sequence: None,
        }
    }

    #[test]
    fn handle_render_returns_empty_when_no_popup_fits() {
        let mut server = test_server();
        for (term_cols, term_rows) in [(80, 3), (7, 24)] {
            let response = server.handle_render(
                RenderParams {
                    filesystem: Arc::default(),
                    prefix: "g".to_string(),
                    cursor_row: 1,
                    cursor_col: 1,
                    term_cols,
                    term_rows,
                    selected: None,
                    command_position: false,
                    command_context: None,
                },
                b"git\tcommand\tcommand\nglow\tcommand\tcommand\n",
            );

            assert!(
                matches!(response, crate::protocol::Response::Empty),
                "{term_cols}x{term_rows}"
            );
            assert!(server.fuzzy.is_some());
        }
    }

    #[test]
    fn handle_complete_falls_back_to_native_completion_when_no_popup_fits() {
        let mut server = test_server();
        for (term_cols, term_rows) in [(80, 3), (7, 24)] {
            let mut reader = run_complete_session(
                &mut server,
                complete_params_for_terminal(term_cols, term_rows, false),
                "git\tcommand\tcommand\nglow\tcommand\tcommand\n",
                &[],
            );

            let (done, _) = read_done(&mut reader);
            assert!(
                done.starts_with("DONE 4"),
                "{term_cols}x{term_rows}: {done}"
            );
            assert!(server.fuzzy.is_some());
        }
    }

    #[test]
    fn handle_complete_accepts_a_single_candidate_when_no_popup_fits() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            complete_params_for_terminal(80, 3, true),
            "git\tcommand\tcommand\n",
            &[],
        );

        let (done, _) = read_done(&mut reader);
        assert!(done.starts_with("DONE 0 git"), "{done}");
    }

    #[test]
    fn handle_complete_cancels_when_a_resize_leaves_no_room() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            complete_params_for_terminal(80, 24, false),
            "git\tcommand\tcommand\nglow\tcommand\tcommand\n",
            &[SessionMessage::Resize {
                cursor_row: 1,
                cursor_col: 1,
                term_cols: 80,
                term_rows: 3,
            }],
        );

        let _ = read_frame(&mut reader);
        let (done, _) = read_done(&mut reader);
        assert!(done.starts_with("DONE 1"), "{done}");
        assert!(server.fuzzy.is_some());
    }

    #[test]
    fn handle_complete_resize_clears_previous_popup_when_column_changes() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "g".to_string(),
                cursor_row: 5,
                cursor_col: 35,
                term_cols: 40,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\nglow\tcommand\tcommand\n",
            &[SessionMessage::Resize {
                cursor_row: 5,
                cursor_col: 20,
                term_cols: 60,
                term_rows: 24,
            }],
        );

        let (first_header, _) = read_frame(&mut reader);
        let first_frame = TextFrameHeader::parse(first_header.trim_end()).unwrap();
        let (_, tty) = read_frame(&mut reader);

        // Every row of the old popup is erased whole, by the stale-row clear
        // or by the new popup drawing over it, so nothing is left at the old
        // column.
        for row in first_frame.popup_row..first_frame.popup_row + first_frame.popup_height {
            let start = format!("\u{1b}[{};", row + 1);
            let erased = tty.match_indices(&start).any(|(at, _)| {
                let rest = &tty[at + start.len()..];
                let col_len = rest.bytes().take_while(u8::is_ascii_digit).count();
                rest[col_len..].starts_with("H\u{1b}[2K")
            });
            assert!(erased, "row {row} not erased whole in {tty:?}");
        }
    }

    #[test]
    fn handle_complete_tab_after_typing_selects_top_filtered_candidate() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "ab\tcommand\tcommand\nax\tcommand\tcommand\nb\tcommand\tcommand\n",
            &[
                SessionMessage::Key(b"a"),
                SessionMessage::Key(b"\t"),
                SessionMessage::Key(b"\r"),
            ],
        );
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 0 ab ");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=1 execute=1 selection_applied=1 restore_hex="
        );
    }

    #[test]
    fn handle_complete_confirm_after_typing_returns_filter_text() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "ab\tcommand\tcommand\nax\tcommand\tcommand\nb\tcommand\tcommand\n",
            &[SessionMessage::Key(b"a"), SessionMessage::Key(b"\r")],
        );
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 1 a");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=0 execute=0 restore_hex="
        );
    }

    #[test]
    fn handle_complete_utf8_key_updates_filter_instead_of_passthrough() {
        let mut server = test_server();
        let mut input = Vec::new();
        writeln!(&mut input, "KEY {}", "あ".len()).unwrap();
        input.extend_from_slice("あ".as_bytes());

        let mut reader = BufReader::new(Cursor::new(input));
        let mut writer = Vec::new();
        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngrep\tcommand\tcommand\n",
        );

        let output = String::from_utf8_lossy(&writer);
        assert!(output.contains("DONE 1 "), "output was: {output}");
        assert!(output.contains('あ'), "output was: {output}");
        assert!(!output.contains("DONE 3"), "output was: {output}");
    }

    #[test]
    fn handle_complete_space_without_selection_returns_unselected_filter() {
        let mut server = test_server();
        server.config.auto_insert_unambiguous = false;
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "g".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: true,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "gs\t\tcommand\ngstack\t\tcommand\n",
            &[SessionMessage::Key(b"s"), SessionMessage::Key(b" ")],
        );
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).unwrap();
        let result = read_text_complete_result(&bytes);
        assert_eq!(result.code, 2);
        assert_eq!(result.text, "gs ");
        assert!(!result.selection_applied);
    }

    #[test]
    fn handle_complete_space_after_selection_returns_selected_candidate() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "ab\tcommand\tcommand\nax\tcommand\tcommand\nb\tcommand\tcommand\n",
            &[
                SessionMessage::Key(b"a"),
                SessionMessage::Key(b"\t"),
                SessionMessage::Key(b" "),
            ],
        );
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 2 ab ");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=1 execute=0 selection_applied=1 restore_hex="
        );
    }

    #[test]
    fn handle_complete_space_after_empty_kind_selection_appends_space() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\t\ngizmo\tcommand\t\n",
            &[SessionMessage::Key(b" ")],
        );
        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 2 git ");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=1 execute=0 selection_applied=1 restore_hex="
        );
    }

    #[test]
    fn handle_complete_unknown_key_passthroughs_filter_text() {
        assert_passthrough_key("gi", b"\x1b[D", "DONE 3 1b5b44");
    }

    #[test]
    fn handle_complete_ctrl_bindings_passthrough_filter_text() {
        assert_passthrough_key("gi", b"\x01", "DONE 3 01");
        assert_passthrough_key("gi", b"\x05", "DONE 3 05");
        assert_passthrough_key("gi", b"\x0b", "DONE 3 0b");
    }

    #[test]
    fn handle_complete_ctrl_j_passthrough_does_not_inject_newline() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\tcommand\ngizmo\tcommand\tcommand\n",
            &[SessionMessage::Key(b"\n")],
        );
        let _ = read_frame(&mut reader);

        let (done, apply) = read_done(&mut reader);
        assert_eq!(done, "DONE 3 0a\n");
        assert_eq!(apply, "APPLY chain=0 execute=0 restore_hex=6769\n");

        let mut extra = String::new();
        reader.read_line(&mut extra).unwrap();
        assert!(
            extra.is_empty(),
            "unexpected extra protocol line: {extra:?}"
        );
    }

    #[test]
    fn handle_complete_oversized_key_drains_payload_and_passthroughs() {
        assert_passthrough_key(
            "gi",
            b"\x1b[200~git status --short\x1b[201~",
            "DONE 3 1b5b3230307e67697420737461747573202d2d73686f72741b5b3230317e",
        );
    }

    fn assert_immediate_confirm(
        prefix: &str,
        candidates_tsv: &str,
        expected_done: &str,
        expected_apply: &str,
    ) {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: prefix.to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            candidates_tsv,
            &[SessionMessage::Key(b"\r")],
        );

        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), expected_done);
        assert_eq!(apply.strip_suffix('\n').unwrap_or(&apply), expected_apply);
    }

    /// A popup session over two candidates for the prefix "fo", reading what
    /// its client sends and writing to `writer`.
    fn run_session<R: std::io::Read, W: Write>(client: R, writer: &mut W) {
        let mut server = test_server();
        let mut reader = BufReader::new(client);
        server.handle_complete(
            &mut reader,
            writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "fo".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "foobar\tcommand\tcommand\nfoobaz\tcommand\tcommand\n",
        );
    }

    /// Everything a popup session writes, given what its client sends. The
    /// bytes of a frame end without a line break, so the session's last line
    /// follows them directly.
    fn session_output<R: std::io::Read>(client: R) -> String {
        let mut writer = Vec::new();
        run_session(client, &mut writer);
        let output = String::from_utf8_lossy(&writer).into_owned();
        assert!(output.starts_with("FRAME "), "{output:?}");
        output
    }

    /// A client whose next read fails, after it has sent `sent`.
    struct FailingClient {
        sent: Cursor<Vec<u8>>,
        kind: std::io::ErrorKind,
    }

    impl std::io::Read for FailingClient {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            match self.sent.read(buf)? {
                0 => Err(std::io::Error::from(self.kind)),
                read => Ok(read),
            }
        }
    }

    #[test]
    fn a_session_that_cannot_read_its_next_request_says_so() {
        for (kind, line) in [
            (std::io::ErrorKind::WouldBlock, "ERROR session timed out"),
            (std::io::ErrorKind::TimedOut, "ERROR session timed out"),
            (
                std::io::ErrorKind::ConnectionReset,
                "ERROR session read failed",
            ),
            (
                std::io::ErrorKind::InvalidData,
                "ERROR invalid session request",
            ),
        ] {
            let client = FailingClient {
                sent: Cursor::new(Vec::new()),
                kind,
            };
            let output = session_output(client);
            assert!(
                output.ends_with(&format!("{line}\n")),
                "{kind:?}: {output:?}"
            );
        }
    }

    #[test]
    fn a_session_whose_key_is_cut_short_says_so() {
        // Three bytes announced and two sent, then the same for a key too
        // long to be read as one.
        for sent in [
            b"KEY 3\nab".to_vec(),
            format!("KEY {}\nab", super::MAX_INLINE_KEY_BYTES + 1).into_bytes(),
        ] {
            let output = session_output(Cursor::new(sent.clone()));
            assert!(output.ends_with("ERROR truncated key\n"), "{output:?}");
            // The same when the wait for the rest times out.
            let client = FailingClient {
                sent: Cursor::new(sent),
                kind: std::io::ErrorKind::WouldBlock,
            };
            let output = session_output(client);
            assert!(output.ends_with("ERROR truncated key\n"), "{output:?}");
        }
    }

    /// A writer that refuses the `refuse`-th frame (from 1; 0 refuses none)
    /// and takes everything else.
    struct RefusesFrame {
        taken: Vec<u8>,
        frames: u8,
        refuse: u8,
        refused: bool,
    }

    impl RefusesFrame {
        fn new(refuse: u8) -> Self {
            Self {
                taken: Vec::new(),
                frames: 0,
                refuse,
                refused: false,
            }
        }
    }

    impl Write for RefusesFrame {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if buf.starts_with(b"FRAME") {
                self.frames = self.frames.saturating_add(1);
                if self.frames == self.refuse {
                    self.refused = true;
                    return Err(std::io::ErrorKind::Other.into());
                }
            }
            self.taken.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_session_that_cannot_send_a_frame_says_so() {
        let mut writer = RefusesFrame::new(1);
        run_session(Cursor::new(Vec::new()), &mut writer);
        assert_eq!(
            String::from_utf8_lossy(&writer.taken),
            "ERROR frame failed\n"
        );
    }

    type GeneratedSessionMessage = (u8, Vec<u8>, u8, u8, u8, u8);

    fn generated_session_input(messages: &[GeneratedSessionMessage]) -> Vec<u8> {
        // Keys that move, filter, erase and accept, so that every branch
        // that draws again is reached; then any bytes, and resizes.
        const KEYS: [&[u8]; 9] = [
            b"\x1b[B", b"\x1b[A", b"\x1b[6~", b"o", b"b", b"a", b"z", b"\x7f", b"\r",
        ];
        let session: Vec<SessionMessage<'_>> = messages
            .iter()
            .map(
                |(kind, raw, row, col, cols, rows)| match usize::from(*kind) % (KEYS.len() + 2) {
                    index if index < KEYS.len() => SessionMessage::Key(KEYS[index]),
                    index if index == KEYS.len() => SessionMessage::Key(raw),
                    _ => SessionMessage::Resize {
                        cursor_row: u16::from(*row),
                        cursor_col: u16::from(*col),
                        term_cols: u16::from(*cols),
                        term_rows: u16::from(*rows),
                    },
                },
            )
            .collect();
        session_input(&session)
    }

    /// Rule 5: whatever keys and resizes the client sends, a session that
    /// ends while its client is still there, on a failed read or on a frame
    /// refused as it starts, ends with a whole line.
    #[test]
    fn a_session_ends_with_a_line_whenever_its_client_is_still_there() {
        let mut refusals = 0usize;
        bolero::check!()
            .with_type::<(Vec<GeneratedSessionMessage>, u8, bool)>()
            .cloned()
            .for_each(|(messages, refuse, timed_out)| {
                let client = FailingClient {
                    sent: Cursor::new(generated_session_input(&messages)),
                    kind: if timed_out {
                        std::io::ErrorKind::TimedOut
                    } else {
                        std::io::ErrorKind::Other
                    },
                };
                // Sessions draw a few frames; refuse one of the first five.
                let mut writer = RefusesFrame::new(refuse % 6);
                run_session(client, &mut writer);
                refusals += usize::from(writer.refused);
                let output = String::from_utf8_lossy(&writer.taken);
                assert!(output.ends_with('\n'), "{output:?}");
            });
        // Without this the frame failures could stop being reached unnoticed.
        assert!(refusals > 0, "no generated session had a frame refused");
    }

    #[test]
    fn a_session_whose_client_left_has_no_one_to_tell() {
        let output = session_output(Cursor::new(Vec::new()));
        assert!(!output.contains("ERROR"), "{output:?}");
    }

    #[derive(Clone, Copy)]
    enum MidFrameFailure {
        /// Accept `keep` bytes of the target frame, then fail the next write.
        AfterBytes { keep: usize, write_zero: bool },
        /// Accept the whole frame, then fail `flush()`.
        OnFlush,
    }

    /// A writer that fails the `target_frame`-th frame (from 1) after bytes
    /// have already been accepted, and records any bytes written afterwards.
    struct FailsMidFrame {
        taken: Vec<u8>,
        frames: u8,
        target_frame: u8,
        failure: MidFrameFailure,
        fail_next_write: bool,
        fail_next_flush: bool,
        failed: bool,
        writes_after_failure: usize,
    }

    impl FailsMidFrame {
        fn new(target_frame: u8, failure: MidFrameFailure) -> Self {
            Self {
                taken: Vec::new(),
                frames: 0,
                target_frame,
                failure,
                fail_next_write: false,
                fail_next_flush: false,
                failed: false,
                writes_after_failure: 0,
            }
        }
    }

    impl Write for FailsMidFrame {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if self.failed {
                self.writes_after_failure += 1;
                self.taken.extend_from_slice(buf);
                return Ok(buf.len());
            }
            if self.fail_next_write {
                self.fail_next_write = false;
                self.failed = true;
                return match self.failure {
                    MidFrameFailure::AfterBytes {
                        write_zero: true, ..
                    } => Ok(0),
                    _ => Err(std::io::ErrorKind::TimedOut.into()),
                };
            }
            if buf.starts_with(b"FRAME ") {
                self.frames = self.frames.saturating_add(1);
                if self.frames == self.target_frame {
                    match self.failure {
                        MidFrameFailure::AfterBytes { keep, .. } => {
                            let accepted = keep.clamp(1, buf.len() - 1);
                            self.taken.extend_from_slice(&buf[..accepted]);
                            self.fail_next_write = true;
                            return Ok(accepted);
                        }
                        MidFrameFailure::OnFlush => {
                            self.taken.extend_from_slice(buf);
                            self.fail_next_flush = true;
                            return Ok(buf.len());
                        }
                    }
                }
            }
            self.taken.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            if self.fail_next_flush {
                self.fail_next_flush = false;
                self.failed = true;
                return Err(std::io::ErrorKind::TimedOut.into());
            }
            Ok(())
        }
    }

    #[test]
    fn write_frame_bytes_tracks_zero_writes_and_retries_interrupts() {
        use std::collections::VecDeque;

        struct ScriptedWriter {
            writes: VecDeque<std::io::Result<usize>>,
            flushes: VecDeque<std::io::Result<()>>,
            taken: Vec<u8>,
        }

        impl Write for ScriptedWriter {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                match self.writes.pop_front().unwrap() {
                    Ok(n) => {
                        let accepted = n.min(buf.len());
                        self.taken.extend_from_slice(&buf[..accepted]);
                        Ok(accepted)
                    }
                    Err(err) => Err(err),
                }
            }

            fn flush(&mut self) -> std::io::Result<()> {
                self.flushes.pop_front().unwrap_or(Ok(()))
            }
        }

        // Ok(0) on the first write leaves 0 bytes written -> ERROR line allowed.
        let mut zero_first = ScriptedWriter {
            writes: VecDeque::from([Ok(0)]),
            flushes: VecDeque::new(),
            taken: Vec::new(),
        };
        let (written, err) = super::write_frame_bytes(&mut zero_first, b"FRAME body").unwrap_err();
        assert_eq!(written, 0);
        assert_eq!(err.kind(), std::io::ErrorKind::WriteZero);

        // EINTR before the first write, mid-frame, and on flush are retried.
        let mut interrupted = ScriptedWriter {
            writes: VecDeque::from([
                Err(std::io::ErrorKind::Interrupted.into()),
                Ok(5),
                Err(std::io::ErrorKind::Interrupted.into()),
                Ok(5),
            ]),
            flushes: VecDeque::from([Err(std::io::ErrorKind::Interrupted.into()), Ok(())]),
            taken: Vec::new(),
        };
        super::write_frame_bytes(&mut interrupted, b"FRAME body").unwrap();
        assert_eq!(interrupted.taken, b"FRAME body");

        // A session whose first frame write returns Ok(0) still sends ERROR frame failed.
        struct ZeroFirstFrame {
            taken: Vec<u8>,
            refused: bool,
        }
        impl Write for ZeroFirstFrame {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                if !self.refused && buf.starts_with(b"FRAME ") {
                    self.refused = true;
                    return Ok(0);
                }
                self.taken.extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut writer = ZeroFirstFrame {
            taken: Vec::new(),
            refused: false,
        };
        run_session(Cursor::new(Vec::new()), &mut writer);
        assert!(writer.refused);
        assert_eq!(
            String::from_utf8_lossy(&writer.taken),
            "ERROR frame failed\n"
        );
    }

    #[test]
    fn a_session_does_not_write_error_after_partial_frame_write() {
        let mut full_frame = Vec::new();
        run_session(Cursor::new(Vec::new()), &mut full_frame);
        let header_end = full_frame
            .iter()
            .position(|&b| b == b'\n')
            .expect("frame must have a header line")
            + 1;
        assert!(full_frame.len() > header_end + 10);

        for keep in [5, header_end, header_end + 10] {
            for write_zero in [false, true] {
                let mut writer =
                    FailsMidFrame::new(1, MidFrameFailure::AfterBytes { keep, write_zero });
                run_session(Cursor::new(Vec::new()), &mut writer);
                assert!(writer.failed, "keep={keep}, write_zero={write_zero}");
                assert_eq!(
                    writer.writes_after_failure,
                    0,
                    "session wrote after partial frame failure (keep={keep}, write_zero={write_zero}): {:?}",
                    String::from_utf8_lossy(&writer.taken)
                );
                assert_eq!(writer.taken, full_frame[..keep]);
            }
        }
    }

    #[test]
    fn a_session_does_not_write_error_after_partial_frame_on_any_redraw() {
        let cases: [(&str, &[SessionMessage<'_>], u8); 5] = [
            ("initial", &[], 1),
            ("navigation", &[SessionMessage::Key(b"\x1b[B")], 2),
            ("type_char", &[SessionMessage::Key(b"r")], 2),
            (
                "backspace",
                &[SessionMessage::Key(b"r"), SessionMessage::Key(b"\x7f")],
                3,
            ),
            (
                "resize",
                &[SessionMessage::Resize {
                    cursor_row: 5,
                    cursor_col: 2,
                    term_cols: 90,
                    term_rows: 30,
                }],
                2,
            ),
        ];

        for (name, messages, target_frame) in cases {
            let mut writer = FailsMidFrame::new(
                target_frame,
                MidFrameFailure::AfterBytes {
                    keep: 32,
                    write_zero: false,
                },
            );
            run_session(Cursor::new(session_input(messages)), &mut writer);
            assert!(writer.failed, "{name} did not reach frame {target_frame}");
            assert_eq!(
                writer.writes_after_failure,
                0,
                "{name} wrote after partial frame failure: {:?}",
                String::from_utf8_lossy(&writer.taken)
            );
        }
    }

    #[test]
    fn a_session_does_not_write_error_when_frame_flush_fails() {
        let mut full_frame = Vec::new();
        run_session(Cursor::new(Vec::new()), &mut full_frame);

        let mut raw = FailsMidFrame::new(1, MidFrameFailure::OnFlush);
        run_session(Cursor::new(Vec::new()), &mut raw);
        assert!(raw.failed);
        assert_eq!(raw.writes_after_failure, 0);
        assert_eq!(raw.taken, full_frame);

        // Also cover a buffered writer when flush fails before or partway
        // through draining the buffered frame.
        for failure in [
            MidFrameFailure::OnFlush,
            MidFrameFailure::AfterBytes {
                keep: 32,
                write_zero: false,
            },
        ] {
            let inner = FailsMidFrame::new(1, failure);
            let mut buffered = std::io::BufWriter::with_capacity(8192, inner);
            run_session(Cursor::new(Vec::new()), &mut buffered);
            let (inner, leftover) = buffered.into_parts();
            let leftover = leftover.unwrap();
            assert!(inner.failed);
            assert_eq!(inner.writes_after_failure, 0);
            assert!(
                !String::from_utf8_lossy(&leftover).contains("ERROR"),
                "buffered writer held ERROR line after failed flush: {:?}",
                String::from_utf8_lossy(&leftover)
            );
            assert!(full_frame.starts_with(&inner.taken));
        }
    }

    /// Whatever keys and resizes precede it, a frame that fails after any byte
    /// has been accepted (or on flush) must not be followed by an ERROR line.
    #[test]
    fn a_session_never_writes_error_into_a_partial_frame() {
        let mut mid_frame_failures = 0usize;
        bolero::check!()
            .with_type::<(Vec<GeneratedSessionMessage>, u8, u16, u8)>()
            .cloned()
            .for_each(|(messages, target, offset, mode)| {
                let failure = match mode % 3 {
                    0 => MidFrameFailure::AfterBytes {
                        keep: usize::from(offset).max(1),
                        write_zero: false,
                    },
                    1 => MidFrameFailure::AfterBytes {
                        keep: usize::from(offset).max(1),
                        write_zero: true,
                    },
                    _ => MidFrameFailure::OnFlush,
                };
                let mut writer = FailsMidFrame::new((target % 5) + 1, failure);
                run_session(Cursor::new(generated_session_input(&messages)), &mut writer);
                if writer.failed {
                    mid_frame_failures += 1;
                    assert_eq!(
                        writer.writes_after_failure,
                        0,
                        "session wrote after frame failure: {:?}",
                        String::from_utf8_lossy(&writer.taken)
                    );
                }
            });
        assert!(
            mid_frame_failures > 0,
            "no generated session hit a mid-frame failure"
        );
    }

    #[test]
    fn handle_complete_confirm_with_common_prefix_selects_first() {
        assert_immediate_confirm(
            "fo",
            "foobar\tcommand\tcommand\nfoobaz\tcommand\tcommand\n",
            "DONE 0 foobar ",
            "APPLY chain=1 execute=1 selection_applied=1 restore_hex=",
        );
    }

    #[test]
    fn handle_complete_confirm_uses_configured_suffix() {
        let mut server = test_server();
        server.config.suffixes = server.config.suffixes.clone().with_override("command", "!");

        let mut input = Vec::new();
        writeln!(&mut input, "KEY 1").unwrap();
        input.extend_from_slice(b"\r");

        let mut reader = BufReader::new(Cursor::new(input));
        let mut writer = Vec::new();
        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "ca".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "cargo\tcommand\tcommand\ncargo-add\tcommand\tcommand\n",
        );

        let mut output_reader = BufReader::new(Cursor::new(writer));
        let _ = read_frame(&mut output_reader);
        let (done, apply) = read_done(&mut output_reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 0 cargo!");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=0 execute=1 selection_applied=1 restore_hex="
        );
    }

    #[test]
    fn handle_complete_accept_single_returns_done_without_frame() {
        let mut server = test_server();
        server.config.suffixes = server.config.suffixes.clone().with_override("command", "!");

        let mut reader = BufReader::new(Cursor::new(Vec::<u8>::new()));
        let mut writer = Vec::new();
        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "ca".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: true,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "cargo\tcommand\tcommand\n",
        );

        let output = String::from_utf8(writer).unwrap();
        let mut lines = output.lines();
        assert_eq!(lines.next(), Some("DONE 0 cargo!"));
        assert_eq!(
            lines.next(),
            Some("APPLY chain=0 execute=0 selection_applied=1 restore_hex=")
        );
        assert_eq!(lines.next(), None);
    }

    #[test]
    fn handle_complete_does_not_accept_single_native_candidate_when_abbreviation_matches() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "null".to_string(),
            expansion: ">/dev/null".to_string(),
            description: "discard stdout".to_string(),
            when: crate::config::AbbreviationWhen::at_position(
                crate::config::AbbreviationPosition::Any,
            ),
        }];

        let mut reader = BufReader::new(Cursor::new(Vec::<u8>::new()));
        let mut writer = Vec::new();
        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "null".to_string(),
                cursor_row: 5,
                cursor_col: 12,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: true,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "nullable\tfile\tfile\n",
        );

        let output = String::from_utf8(writer).unwrap();
        assert!(output.starts_with("FRAME "), "{output}");
    }

    #[test]
    fn handle_complete_confirm_expands_and_executes_abbreviation() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "gcm".to_string(),
            expansion: "git commit -m '{{cursor}}'".to_string(),
            description: "commit with a message".to_string(),
            when: crate::config::AbbreviationWhen::default(),
        }];

        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gcm".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: true,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "cargo\tcommand\tcommand\n",
            &[SessionMessage::Key(b"\r")],
        );

        let _ = read_frame(&mut reader);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).unwrap();
        let result = read_text_complete_result(&bytes);
        assert_eq!(result.text, "git commit -m ''");
        assert_eq!(result.cursor_offset, Some(15));
        assert!(result.execute);
        assert!(!result.chain);
    }

    #[test]
    fn handle_complete_expands_abbreviation_at_argument_position() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "null".to_string(),
            expansion: ">/dev/null".to_string(),
            description: "discard stdout".to_string(),
            when: crate::config::AbbreviationWhen::at_position(
                crate::config::AbbreviationPosition::Any,
            ),
        }];
        let mut reader = Cursor::new(Vec::<u8>::new());
        let mut writer = Vec::new();

        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "null".to_string(),
                cursor_row: 5,
                cursor_col: 12,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: true,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "",
        );

        let output = String::from_utf8(writer).unwrap();
        assert!(output.starts_with("DONE 0 >/dev/null\n"), "{output}");
    }

    #[test]
    fn handle_complete_keeps_native_subcommands_before_argument_abbreviations() {
        for (command_position, expected) in [(false, "DONE 0 status"), (true, "DONE 0 tsfmt")] {
            let mut server = test_server();
            server.config.abbreviations = vec![crate::config::Abbreviation {
                trigger: "ts".to_string(),
                expansion: "tsfmt".to_string(),
                description: String::new(),
                when: crate::config::AbbreviationWhen::at_position(
                    crate::config::AbbreviationPosition::Any,
                ),
            }];

            let mut output_reader = run_complete_session(
                &mut server,
                CompleteParams {
                    prefix: String::new(),
                    command_position,
                    ..complete_params_for_terminal(80, 24, false)
                },
                // Native subcommands arrive without a kind. The longer
                // subcommand must still precede the shorter abbreviation.
                "status\tshow the working tree status\t\n",
                &[SessionMessage::Key(b"\r")],
            );
            let _ = read_frame(&mut output_reader);
            let (done, _) = read_done(&mut output_reader);
            let done = done.strip_suffix('\n').unwrap_or(&done);
            assert!(
                done.starts_with(expected),
                "command_position={command_position}: {done}"
            );
        }
    }

    #[test]
    fn handle_complete_applies_command_glob_to_abbreviation() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "null".to_string(),
            expansion: ">/dev/null".to_string(),
            description: "discard stdout".to_string(),
            when: crate::config::AbbreviationWhen::with_command_patterns(
                crate::config::AbbreviationPosition::Argument,
                vec!["cargo *".to_string()],
            )
            .unwrap(),
        }];

        for (context, expected) in [
            (Some("cargo test null"), true),
            (Some("git test null"), false),
            (None, false),
        ] {
            let mut reader = Cursor::new(Vec::<u8>::new());
            let mut writer = Vec::new();
            server.handle_complete(
                &mut reader,
                &mut writer,
                CompleteParams {
                    filesystem: Arc::default(),
                    prefix: "null".to_string(),
                    cursor_row: 5,
                    cursor_col: 12,
                    term_cols: 80,
                    term_rows: 24,
                    prev_popup_row: None,
                    prev_popup_height: None,
                    command_position: false,
                    command_context: context.map(str::to_string),
                    accept_single: true,
                    reuse_popup: false,
                    shift_tab_sequence: None,
                },
                "",
            );

            let output = String::from_utf8(writer).unwrap();
            assert_eq!(
                output.starts_with("DONE 0 >/dev/null\n"),
                expected,
                "{output}"
            );
        }
    }

    #[test]
    fn handle_complete_reports_when_no_native_or_abbreviation_candidates_exist() {
        let mut server = test_server();
        let mut reader = Cursor::new(Vec::<u8>::new());
        let mut writer = Vec::new();

        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "missing".to_string(),
                cursor_row: 5,
                cursor_col: 12,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: true,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "",
        );

        let output = String::from_utf8(writer).unwrap();
        assert!(output.starts_with("DONE 4 \n"), "{output}");
    }

    #[test]
    fn handle_complete_space_expands_abbreviation_and_preserves_cursor_offset() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "gcm".to_string(),
            expansion: "git commit -m '{{cursor}}'".to_string(),
            description: "commit with a message".to_string(),
            when: crate::config::AbbreviationWhen::default(),
        }];

        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gcm".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: true,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "cargo\tcommand\tcommand\n",
            &[SessionMessage::Key(b" ")],
        );

        let _ = read_frame(&mut reader);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).unwrap();
        let result = read_text_complete_result(&bytes);
        assert_eq!(result.code, 2);
        assert_eq!(result.text, "git commit -m '' ");
        assert_eq!(result.cursor_offset, Some(15));
        assert!(!result.execute);
        assert!(result.chain);
    }

    #[test]
    fn handle_render_includes_abbreviation_at_command_position() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "gs".to_string(),
            expansion: "git status".to_string(),
            description: "working tree status".to_string(),
            when: crate::config::AbbreviationWhen::default(),
        }];

        let response = server.handle_render(
            RenderParams {
                filesystem: Arc::default(),
                prefix: "gs".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                selected: None,
                command_position: true,
                command_context: None,
            },
            b"cargo\tcommand\tcommand\n",
        );

        match response {
            crate::protocol::Response::Success { tty_bytes, .. } => {
                let rendered = String::from_utf8_lossy(&tty_bytes);
                assert!(rendered.contains("gs"));
                assert!(rendered.contains("git status"));
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    #[test]
    fn handle_render_includes_abbreviation_at_argument_position() {
        let mut server = test_server();
        server.config.abbreviations = vec![
            crate::config::Abbreviation {
                trigger: "null".to_string(),
                expansion: ">/dev/null".to_string(),
                description: "discard stdout".to_string(),
                when: crate::config::AbbreviationWhen::at_position(
                    crate::config::AbbreviationPosition::Any,
                ),
            },
            crate::config::Abbreviation {
                trigger: "gs".to_string(),
                expansion: "git status".to_string(),
                description: String::new(),
                when: crate::config::AbbreviationWhen::default(),
            },
        ];

        let response = server.handle_render(
            RenderParams {
                filesystem: Arc::default(),
                prefix: String::new(),
                cursor_row: 5,
                cursor_col: 12,
                term_cols: 80,
                term_rows: 24,
                selected: None,
                command_position: false,
                command_context: None,
            },
            b"--release\toption\toption\n",
        );

        match response {
            crate::protocol::Response::Success { tty_bytes, .. } => {
                let rendered = String::from_utf8_lossy(&tty_bytes);
                assert!(rendered.contains("null"));
                assert!(rendered.contains(">/dev/null"));
                assert!(!rendered.contains("git status"));
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    #[test]
    fn handle_text_render_empty_tsv_includes_abbreviation() {
        let mut server = test_server();
        server.config.abbreviations = vec![crate::config::Abbreviation {
            trigger: "gpo".to_string(),
            expansion: "git push origin HEAD".to_string(),
            description: String::new(),
            when: crate::config::AbbreviationWhen::default(),
        }];
        server.store_active_popup(
            "popup-1",
            "g".to_string(),
            "go\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        let output = run_text_request(
            &mut server,
            text_request_input(
                "render 5 2 80 24 popup_key=popup-1 command_position=1 candidates_present=1",
                "gpo",
                None,
            ),
        );

        let (_, tty) = read_text_ok(&output);
        assert!(tty.contains("gpo"), "tty was: {tty:?}");
        assert!(tty.contains("git push origin HEAD"), "tty was: {tty:?}");
        assert!(!tty.contains("go"), "tty was: {tty:?}");
    }

    fn plain_tty(tty: &str) -> String {
        let mut plain = String::new();
        termwiz::escape::parser::Parser::new().parse(tty.as_bytes(), |action| match action {
            termwiz::escape::Action::Print(c) => plain.push(c),
            termwiz::escape::Action::PrintString(s) => plain.push_str(&s),
            _ => {}
        });
        plain
    }

    const OVERSHOOT_CACHED_FILES: &str =
        "README.md\t\tfile\nREADME.mdx.bak\t\tfile\nRakefile\t\tfile\n";

    fn overshoot_complete_request(reuse_token: Option<&str>) -> TextCompleteRequest {
        TextCompleteRequest {
            literal_paths: true,
            filesystem: false,
            filesystem_options: Default::default(),
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            prev_popup: None,
            command_position: false,
            command_context: None,
            accept_single: true,
            candidates_present: true,
            reuse_token: reuse_token.map(str::to_string),
            shift_tab_sequence: None,
            context_key: Some("ctx".to_string()),
            snapshot: false,
            popup_key: Some("popup-1".to_string()),
        }
    }

    #[test]
    fn handle_text_render_empty_gather_rescues_cached_name_typed_past() {
        let mut server = test_server();
        server.store_cached_tsv(
            "ctx",
            "README.m".to_string(),
            OVERSHOOT_CACHED_FILES.into(),
            Arc::default(),
        );

        let output = run_text_request(
            &mut server,
            text_request_input(
                "render 5 2 80 24 context_key=ctx popup_key=popup-1 candidates_present=1",
                "README.mdx",
                None,
            ),
        );

        let (_, tty) = read_text_ok(&output);
        let tty = plain_tty(&tty);
        assert!(tty.contains("README.md"), "tty was: {tty:?}");
        // The fresh gather did not confirm these, so the cache must not revive them.
        assert!(!tty.contains("README.mdx.bak"), "tty was: {tty:?}");
        assert!(!tty.contains("Rakefile"), "tty was: {tty:?}");
        let active = server.active_popups.get("popup-1").unwrap();
        assert_eq!(active.candidates.len(), 1);
        assert_eq!(active.candidates[0].text, "README.md");
        assert_eq!(active.candidates[0].kind, "file");
    }

    #[test]
    fn handle_text_render_empty_gather_ignores_cache_for_unrelated_prefix() {
        let mut server = test_server();
        server.store_cached_tsv(
            "ctx",
            "src".to_string(),
            OVERSHOOT_CACHED_FILES.into(),
            Arc::default(),
        );

        for prefix in ["README.mdx", "sr"] {
            let output = run_text_request(
                &mut server,
                text_request_input(
                    "render 5 2 80 24 context_key=ctx candidates_present=1",
                    prefix,
                    None,
                ),
            );
            assert_eq!(
                String::from_utf8_lossy(&output),
                "EMPTY\n",
                "prefix {prefix}"
            );
        }
    }

    #[test]
    fn handle_text_complete_overshoot_rescue_always_asks_before_dropping_typed_text() {
        // Also with the auto popup visible: the fresh gather did not confirm
        // the cached name, so a single candidate is not accepted at once.
        for reuse_token in [None, Some("reuse-1")] {
            let mut server = test_server();
            server.store_cached_tsv(
                "ctx",
                "README.m".to_string(),
                OVERSHOOT_CACHED_FILES.into(),
                Arc::default(),
            );

            let request = overshoot_complete_request(reuse_token);
            let output = run_text_request(
                &mut server,
                text_request_input(&request.header_line(), "README.mdx", None),
            );

            let rendered = String::from_utf8_lossy(&output);
            assert!(
                rendered.starts_with("FRAME "),
                "{reuse_token:?}: {rendered}"
            );
            assert!(
                plain_tty(&rendered).contains("README.md"),
                "{reuse_token:?}: {rendered}"
            );
        }
    }

    #[test]
    fn handle_text_complete_leaves_shell_syntax_after_a_cached_name_to_native_expansion() {
        let mut server = test_server();
        server.store_cached_tsv(
            "ctx",
            "file.t".to_string(),
            "file.txt\t\tfile\n".to_string(),
            Arc::default(),
        );

        let request = overshoot_complete_request(None);
        let output = run_text_request(
            &mut server,
            text_request_input(&request.header_line(), "file.txt{,.bak}", None),
        );

        // Code 4 hands the word to zle expand-or-complete, as before the rescue.
        let result = read_text_complete_result(&output);
        assert_eq!(result.code, 4);
    }

    fn overshoot_session_params() -> CompleteParams {
        CompleteParams {
            prefix: "README.mdx".to_string(),
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            prev_popup_row: None,
            prev_popup_height: None,
            command_position: false,
            command_context: None,
            accept_single: true,
            reuse_popup: true,
            shift_tab_sequence: None,
            filesystem: Arc::default(),
        }
    }

    #[test]
    fn handle_complete_overshoot_session_keeps_typed_text_until_a_name_is_chosen() {
        for (key, done) in [
            (&b"\r"[..], "DONE 1 README.mdx"),
            (&b" "[..], "DONE 2 README.mdx "),
        ] {
            let mut server = test_server();
            let mut reader = run_complete_session(
                &mut server,
                overshoot_session_params(),
                "README.md\t\tfile\n",
                &[SessionMessage::Key(key)],
            );
            let _ = read_frame(&mut reader);
            let (actual, _) = read_done(&mut reader);
            assert_eq!(
                actual.strip_suffix('\n').unwrap_or(&actual),
                done,
                "{key:?}"
            );
        }
    }

    #[test]
    fn handle_complete_overshoot_session_applies_a_name_moved_to_explicitly() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            overshoot_session_params(),
            "README.md\t\tfile\n",
            &[SessionMessage::Key(b"\t"), SessionMessage::Key(b" ")],
        );
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let (done, _) = read_done(&mut reader);
        assert_eq!(
            done.strip_suffix('\n').unwrap_or(&done),
            "DONE 2 README.md "
        );
    }

    #[test]
    fn handle_complete_typing_past_every_candidate_still_leaves_popup() {
        let mut server = test_server();
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                prefix: "README.".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
                filesystem: Arc::default(),
            },
            "README.md\t\tfile\nREADME.txt\t\tfile\n",
            &[
                SessionMessage::Key(b"m"),
                SessionMessage::Key(b"d"),
                SessionMessage::Key(b"x"),
            ],
        );
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let _ = read_frame(&mut reader);
        let (done, _) = read_done(&mut reader);
        assert_eq!(
            done.strip_suffix('\n').unwrap_or(&done),
            "DONE 1 README.mdx"
        );
    }

    #[test]
    fn handle_complete_confirm_uses_command_override_for_empty_kind_in_command_position() {
        let mut server = test_server();
        server.config.suffixes = server.config.suffixes.clone().with_override("command", "!");

        let mut input = Vec::new();
        writeln!(&mut input, "KEY 1").unwrap();
        input.extend_from_slice(b"\r");

        let mut reader = BufReader::new(Cursor::new(input));
        let mut writer = Vec::new();
        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: true,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\t\ngizmo\tcommand\t\n",
        );

        let mut output_reader = BufReader::new(Cursor::new(writer));
        let _ = read_frame(&mut output_reader);
        let (done, apply) = read_done(&mut output_reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 0 git!");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=0 execute=1 selection_applied=1 restore_hex="
        );
    }

    #[test]
    fn handle_complete_dismiss_with_space_uses_command_override_for_empty_kind() {
        let mut server = test_server();
        server.config.suffixes = server.config.suffixes.clone().with_override("command", "!");

        let mut input = Vec::new();
        writeln!(&mut input, "KEY 1").unwrap();
        input.extend_from_slice(b" ");

        let mut reader = BufReader::new(Cursor::new(input));
        let mut writer = Vec::new();
        server.handle_complete(
            &mut reader,
            &mut writer,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: true,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git\tcommand\t\ngizmo\tcommand\t\n",
        );

        let mut output_reader = BufReader::new(Cursor::new(writer));
        let _ = read_frame(&mut output_reader);
        let (done, apply) = read_done(&mut output_reader);
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 2 git! ");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=1 execute=0 selection_applied=1 restore_hex="
        );
    }

    #[test]
    fn handle_complete_auto_selects_when_lcp_exceeds_prefix() {
        assert_immediate_confirm(
            "car",
            "cargo\tcommand\tcommand\ncargo-add\tcommand\tcommand\n",
            "DONE 0 cargo ",
            "APPLY chain=1 execute=1 selection_applied=1 restore_hex=",
        );
    }

    #[test]
    fn handle_complete_cancel_returns_typed_prefix_when_auto_insert_disabled() {
        // With auto_insert_unambiguous=false, cancel should echo back the typed
        // prefix ("gi"), not the extended common prefix ("git-").
        let mut server = test_server();
        server.config.auto_insert_unambiguous = false;
        let mut reader = run_complete_session(
            &mut server,
            CompleteParams {
                filesystem: Arc::default(),
                prefix: "gi".to_string(),
                cursor_row: 5,
                cursor_col: 2,
                term_cols: 80,
                term_rows: 24,
                prev_popup_row: None,
                prev_popup_height: None,
                command_position: false,
                command_context: None,
                accept_single: false,
                reuse_popup: false,
                shift_tab_sequence: None,
            },
            "git-log\tcommand\tcommand\ngit-status\tcommand\tcommand\n",
            &[SessionMessage::Key(b"\x1b")],
        );
        let _ = read_frame(&mut reader);
        let (done, apply) = read_done(&mut reader);
        // filter_text stays at "gi" (= prefix), so Cancel returns empty text.
        // With auto_insert enabled the extended "git-" would have been returned.
        assert_eq!(done.strip_suffix('\n').unwrap_or(&done), "DONE 1 ");
        assert_eq!(
            apply.strip_suffix('\n').unwrap_or(&apply),
            "APPLY chain=0 execute=0 restore_hex="
        );
    }

    // --- Quoted-prefix regression tests (issue #15) ---
    //
    // These tests verify that the Rust daemon correctly handles prefixes that
    // include an opening quote character (IPREFIX in zsh terms).  The shell
    // plugin stores `IPREFIX+PREFIX` as the prefix it sends to the daemon, and
    // candidates are captured with the same IPREFIX prepended by _full_prefix.
    // A prior bug caused prefix_len=0 on the shell side, but these tests pin
    // the protocol contract so a regression would be visible from both ends.

    #[test]
    fn handle_complete_double_quoted_prefix_confirms_candidate() {
        // Simulates `"s<Tab>`: prefix = `"s`, candidate text = `"src/`
        // (the shell plugin captures IPREFIX=`"` into _full_prefix, so the
        // candidate text starts with the opening quote).
        assert_immediate_confirm(
            "\"s",
            "\"src/\t\tdirectory\n",
            "DONE 0 \"src/",
            "APPLY chain=1 execute=1 selection_applied=1 restore_hex=",
        );
    }

    #[test]
    fn handle_complete_single_quoted_prefix_confirms_candidate() {
        // Simulates `'s<Tab>`: single-quote variant of the same quoting case.
        assert_immediate_confirm(
            "'s",
            "'src/\t\tdirectory\n",
            "DONE 0 'src/",
            "APPLY chain=1 execute=1 selection_applied=1 restore_hex=",
        );
    }

    #[test]
    fn handle_complete_assignment_prefix_confirms_candidate() {
        // Simulates `FOO=ba<Tab>`: IPREFIX=`FOO=`, PREFIX=`ba`.
        // Ensures IPREFIX-prefixed candidates are returned without duplication.
        assert_immediate_confirm(
            "FOO=ba",
            "FOO=bar\t\t\n",
            "DONE 0 FOO=bar",
            "APPLY chain=0 execute=1 selection_applied=1 restore_hex=",
        );
    }

    #[test]
    fn handle_complete_option_equals_prefix_confirms_candidate() {
        // Simulates `--opt=va<Tab>`: IPREFIX=`--opt=`, PREFIX=`va`.
        assert_immediate_confirm(
            "--opt=va",
            "--opt=value\t\t\n",
            "DONE 0 --opt=value",
            "APPLY chain=0 execute=1 selection_applied=1 restore_hex=",
        );
    }

    // --- Candidate cache tests ---

    #[test]
    fn read_prefix_and_candidates_returns_none_for_cache_only_request() {
        let data = Cursor::new(b"gi\nEND\n");
        let mut reader = BufReader::new(data);
        let mut writer = Vec::new();
        let (prefix, tsv) = read_prefix_and_candidates(&mut reader, &mut writer, "render").unwrap();
        assert_eq!(prefix, "gi");
        assert_eq!(tsv, None);
        assert!(writer.is_empty());
    }

    #[test]
    fn read_prefix_and_candidates_returns_some_for_payload_request() {
        let data = Cursor::new(b"gi\ngit\tcommand\tcommand\nEND\n");
        let mut reader = BufReader::new(data);
        let mut writer = Vec::new();
        let (prefix, tsv) = read_prefix_and_candidates(&mut reader, &mut writer, "render").unwrap();
        assert_eq!(prefix, "gi");
        assert_eq!(tsv.as_deref(), Some("git\tcommand\tcommand\n"));
        assert!(writer.is_empty());
    }

    #[test]
    fn read_prefix_and_candidates_rejects_oversized_first_line() {
        let oversized = "x".repeat(1_048_577);
        let data = Cursor::new(format!("gi\n{oversized}\nEND\n"));
        let mut reader = BufReader::new(data);
        let mut writer = Vec::new();
        let result = read_prefix_and_candidates(&mut reader, &mut writer, "render");
        assert!(result.is_err());
        assert_eq!(
            String::from_utf8(writer).unwrap(),
            "ERROR payload too large\n"
        );
    }

    #[test]
    fn read_prefix_and_candidates_rejects_payload_without_end_marker() {
        let data = Cursor::new(b"gi\ngit\tcommand\tcommand\n");
        let mut reader = BufReader::new(data);
        let mut writer = Vec::new();
        let result = read_prefix_and_candidates(&mut reader, &mut writer, "render");
        assert!(result.is_err());
        assert_eq!(String::from_utf8(writer).unwrap(), "ERROR missing END\n");
    }

    #[test]
    fn candidate_cache_get_returns_stored_payload() {
        let mut server = test_server();
        server.store_cached_tsv(
            "123:/tmp:git%20",
            "git".to_string(),
            "git\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );
        assert_eq!(
            server.get_cached_tsv("123:/tmp:git%20", "git"),
            Some("git\tcommand\tcommand\n".to_string())
        );
        assert_eq!(server.get_cached_tsv("missing", "git"), None);
    }

    #[test]
    fn active_popup_get_returns_stored_payload() {
        let mut server = test_server();
        server.store_active_popup(
            "popup-1",
            "git".to_string(),
            "git\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        let entry = server.active_popups.get("popup-1").unwrap();

        assert_eq!(entry.prefix, "git");
        assert_eq!(entry.candidates.len(), 1);
        assert_eq!(entry.candidates[0].text, "git");
        assert_eq!(entry.candidates[0].description, "command");
        assert_eq!(entry.candidates[0].kind, "command");
    }

    #[test]
    fn handle_text_render_cache_only_prefers_context_key_over_popup_key() {
        let mut server = test_server();
        server.store_cached_tsv(
            "ctx-1",
            "st".to_string(),
            "status\tcommand\tcommand\nstash\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );
        server.store_active_popup(
            "popup-1",
            "gi".to_string(),
            "git\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        let output = run_text_request(
            &mut server,
            text_request_input(
                "render 5 2 80 24 context_key=ctx-1 popup_key=popup-1 command_position=1",
                "st",
                None,
            ),
        );

        let (_, tty) = read_text_ok(&output);
        // Match styling may place escape sequences inside candidate names.
        let mut plain = String::new();
        termwiz::escape::parser::Parser::new().parse(tty.as_bytes(), |action| match action {
            termwiz::escape::Action::Print(c) => plain.push(c),
            termwiz::escape::Action::PrintString(s) => plain.push_str(&s),
            _ => {}
        });
        let tty = plain;
        assert!(tty.contains("status"), "tty was: {tty:?}");
        assert!(tty.contains("stash"), "tty was: {tty:?}");
        assert!(!tty.contains("git"), "tty was: {tty:?}");
    }

    #[test]
    fn handle_text_complete_cache_only_prefers_context_key_over_popup_key() {
        let mut server = test_server();
        server.config.suffixes = server.config.suffixes.clone().with_override("command", "!");
        server.store_cached_tsv(
            "ctx-1",
            "st".to_string(),
            "status\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );
        server.store_active_popup(
            "popup-1",
            "gi".to_string(),
            "git\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        let request = TextCompleteRequest {
            literal_paths: true,
            filesystem: false,
            filesystem_options: Default::default(),
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            prev_popup: None,
            command_position: false,
            command_context: None,
            accept_single: true,
            candidates_present: false,
            reuse_token: Some("reuse-1".to_string()),
            shift_tab_sequence: None,
            context_key: Some("ctx-1".to_string()),
            snapshot: false,
            popup_key: Some("popup-1".to_string()),
        };
        let output = run_text_request(
            &mut server,
            text_request_input(&request.header_line(), "st", None),
        );

        let result = read_text_complete_result(&output);
        assert_eq!(result.code, 0);
        assert_eq!(result.text, "status!");
        assert!(!result.chain);
        assert!(!result.execute);
        assert_eq!(result.restore_text, "");
    }

    #[test]
    fn handle_text_complete_popup_cache_accept_single_returns_done_without_frame() {
        let mut server = test_server();
        server.config.suffixes = server.config.suffixes.clone().with_override("command", "!");
        server.store_active_popup(
            "popup-1",
            "ca".to_string(),
            "cargo\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        let request = TextCompleteRequest {
            literal_paths: true,
            filesystem: false,
            filesystem_options: Default::default(),
            cursor_row: 5,
            cursor_col: 2,
            term_cols: 80,
            term_rows: 24,
            prev_popup: None,
            command_position: false,
            command_context: None,
            accept_single: true,
            candidates_present: false,
            reuse_token: Some("reuse-1".to_string()),
            shift_tab_sequence: None,
            context_key: None,
            snapshot: false,
            popup_key: Some("popup-1".to_string()),
        };
        let output = run_text_request(
            &mut server,
            text_request_input(&request.header_line(), "ca", None),
        );

        let rendered = String::from_utf8_lossy(&output);
        assert!(!rendered.starts_with("FRAME "), "output was: {rendered}");

        let result = read_text_complete_result(&output);
        assert_eq!(result.code, 0);
        assert_eq!(result.text, "cargo!");
        assert!(!result.chain);
        assert!(!result.execute);
        assert_eq!(result.restore_text, "");
    }

    #[test]
    fn candidate_cache_rejects_prefixes_that_do_not_exactly_match_cached_prefix() {
        let mut server = test_server();
        server.store_cached_tsv(
            "123:/tmp:git%20",
            "st".to_string(),
            "status\tcommand\tcommand\nstash\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        assert_eq!(
            server.get_cached_tsv("123:/tmp:git%20", "st"),
            Some("status\tcommand\tcommand\nstash\tcommand\tcommand\n".to_string())
        );
        assert_eq!(server.get_cached_tsv("123:/tmp:git%20", "sta"), None);
        assert_eq!(server.get_cached_tsv("123:/tmp:git%20", "s"), None);
        assert_eq!(server.get_cached_tsv("123:/tmp:git%20", "re"), None);
    }

    #[test]
    fn candidate_cache_evicts_oldest_on_overflow() {
        let mut server = test_server();
        let tsv = "git\tcommand\tcommand\n";

        // Fill up to the eviction limit.
        for i in 0..super::CANDIDATE_CACHE_MAX_ENTRIES {
            let key = format!("pid{}:git%20", i);
            server.store_cached_tsv(&key, "".to_string(), tsv.to_string(), Arc::default());
        }
        assert_eq!(
            server.candidate_cache.len(),
            super::CANDIDATE_CACHE_MAX_ENTRIES
        );

        // Insert one more entry — the oldest (pid0) should be evicted.
        server.store_cached_tsv(
            "new_key:git%20",
            "".to_string(),
            tsv.to_string(),
            Arc::default(),
        );
        assert_eq!(
            server.candidate_cache.len(),
            super::CANDIDATE_CACHE_MAX_ENTRIES
        );
        assert!(
            !server.candidate_cache.contains_key("pid0:git%20"),
            "oldest cache entry should have been evicted"
        );
        assert!(
            server.candidate_cache.contains_key("new_key:git%20"),
            "newly inserted entry should be present"
        );
    }

    #[test]
    fn candidate_cache_reinsert_moves_key_to_most_recent_position() {
        let mut server = test_server();
        for i in 0..super::CANDIDATE_CACHE_MAX_ENTRIES {
            server.store_cached_tsv(
                &format!("pid{}:git%20", i),
                format!("git{}", i),
                format!("git{}\tcommand\tcommand\n", i),
                Arc::default(),
            );
        }

        server.store_cached_tsv(
            "pid0:git%20",
            "git0-new".to_string(),
            "git0-new\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );
        server.store_cached_tsv(
            "new_key:git%20",
            "".to_string(),
            "new\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        assert!(
            server.candidate_cache.contains_key("pid0:git%20"),
            "reinserted key should not be evicted"
        );
        assert!(
            !server.candidate_cache.contains_key("pid1:git%20"),
            "oldest untouched key should be evicted after pid0 is refreshed"
        );
        assert_eq!(
            server.get_cached_tsv("pid0:git%20", "git0-new"),
            Some("git0-new\tcommand\tcommand\n".to_string())
        );
    }

    #[test]
    fn candidate_cache_hit_moves_key_to_most_recent_position() {
        let mut server = test_server();
        for i in 0..super::CANDIDATE_CACHE_MAX_ENTRIES {
            server.store_cached_tsv(
                &format!("pid{}:git%20", i),
                format!("git{}", i),
                format!("git{}\tcommand\tcommand\n", i),
                Arc::default(),
            );
        }

        assert_eq!(
            server.get_cached_tsv("pid0:git%20", "git0"),
            Some("git0\tcommand\tcommand\n".to_string())
        );
        server.store_cached_tsv(
            "new_key:git%20",
            "".to_string(),
            "new\tcommand\tcommand\n".to_string(),
            Arc::default(),
        );

        assert!(
            server.candidate_cache.contains_key("pid0:git%20"),
            "recently read key should not be evicted"
        );
        assert!(
            !server.candidate_cache.contains_key("pid1:git%20"),
            "oldest untouched key should be evicted after pid0 is read"
        );
    }

    fn feed_byte_by_byte(payload: &[u8]) -> super::FrameStatus {
        let mut framer = super::RequestFramer::new();
        for idx in 0..payload.len() {
            let status = framer.advance(&payload[..=idx]);
            if idx + 1 < payload.len() {
                assert_eq!(
                    status,
                    super::FrameStatus::NeedMore,
                    "unexpected early completion at byte {idx} of {}",
                    payload.len()
                );
            } else {
                return status;
            }
        }
        framer.advance(payload)
    }

    struct ServeFixture {
        _dir: tempfile::TempDir,
        sock_path: PathBuf,
        serve_thread: Option<std::thread::JoinHandle<()>>,
    }

    impl ServeFixture {
        fn start(configure: impl FnOnce(&mut DaemonServer)) -> Self {
            let dir = tempfile::Builder::new()
                .prefix("zacrs-serve.")
                .tempdir_in("/tmp")
                .unwrap();
            let sock_path = dir.path().join("zacrs.sock");
            let listener = std::os::unix::net::UnixListener::bind(&sock_path).unwrap();
            let mut server = test_server();
            server.socket_path = sock_path.clone();
            configure(&mut server);
            let serve_thread = std::thread::spawn(move || server.serve(listener).unwrap());
            Self {
                _dir: dir,
                sock_path,
                serve_thread: Some(serve_thread),
            }
        }

        fn new() -> Self {
            Self::start(|_| {})
        }

        fn connect(&self, timeout: std::time::Duration) -> UnixStream {
            let stream = UnixStream::connect(&self.sock_path).unwrap();
            stream.set_read_timeout(Some(timeout)).unwrap();
            stream.set_write_timeout(Some(timeout)).unwrap();
            stream
        }

        fn assert_ping(&self) {
            let mut ping = self.connect(std::time::Duration::from_secs(1));
            ping.write_all(b"ping\n").unwrap();
            let mut reply = String::new();
            BufReader::new(ping).read_line(&mut reply).unwrap();
            assert_eq!(reply, "OK\n");
        }

        fn shutdown(&mut self) {
            let Some(handle) = self.serve_thread.take() else {
                return;
            };
            let mut shutdown = self.connect(std::time::Duration::from_secs(1));
            shutdown.write_all(b"shutdown\n").unwrap();
            let mut reply = String::new();
            BufReader::new(shutdown).read_line(&mut reply).unwrap();
            assert_eq!(reply, "OK\n");
            handle.join().unwrap();
        }
    }

    impl Drop for ServeFixture {
        fn drop(&mut self) {
            if let Some(handle) = self.serve_thread.take() {
                let mut stopped = false;
                if let Ok(mut shutdown) = UnixStream::connect(&self.sock_path) {
                    let _ = shutdown.set_read_timeout(Some(std::time::Duration::from_secs(1)));
                    let _ = shutdown.write_all(b"shutdown\n");
                    let mut reply = String::new();
                    let _ = BufReader::new(shutdown).read_line(&mut reply);
                    stopped = reply == "OK\n";
                }
                if stopped {
                    let _ = handle.join();
                }
            }
        }
    }

    #[test]
    fn request_framer_frames_binary_requests_byte_by_byte() {
        use crate::protocol::Request;

        for request in [
            Request::Ping,
            Request::Shutdown,
            Request::Clear {
                popup_row: 3,
                popup_height: 5,
                cursor_row: 2,
            },
            Request::Render {
                prefix: "gi".into(),
                cursor_row: 2,
                cursor_col: 4,
                term_cols: 80,
                term_rows: 24,
                candidates_tsv: b"git\tVCS\tcommand\n".to_vec(),
                selected: Some(0),
                command_position: true,
                command_context: Some("git".into()),
            },
        ] {
            let bytes = request.serialize();
            assert_eq!(
                feed_byte_by_byte(&bytes),
                super::FrameStatus::Complete {
                    request_end: bytes.len()
                }
            );
            let mut with_extra = bytes.clone();
            with_extra.extend_from_slice(b"extra");
            let mut framer = super::RequestFramer::new();
            assert_eq!(
                framer.advance(&with_extra),
                super::FrameStatus::Complete {
                    request_end: bytes.len()
                }
            );
        }

        let mut framer = super::RequestFramer::new();
        let oversized_len = ((super::MAX_BINARY_PAYLOAD + 1) as u32).to_be_bytes();
        assert_eq!(
            framer.advance(&oversized_len[..3]),
            super::FrameStatus::NeedMore
        );
        assert_eq!(
            framer.advance(&oversized_len),
            super::FrameStatus::Malformed(super::MalformedKind::Body)
        );
    }

    #[test]
    fn request_framer_frames_single_line_text_requests_and_rejects_long_headers() {
        for line in [
            b"ping\n".as_slice(),
            b"ping shell\n",
            b"clear 3 5 2\n",
            b"shutdown\n",
            b"abbreviation shell reset 0\n",
        ] {
            assert_eq!(
                feed_byte_by_byte(line),
                super::FrameStatus::Complete {
                    request_end: line.len()
                },
                "line={:?}",
                String::from_utf8_lossy(line)
            );
        }
        assert_eq!(
            feed_byte_by_byte(b"unknown-verb 1 2 3\n"),
            super::FrameStatus::Malformed(super::MalformedKind::Header)
        );

        let mut framer = super::RequestFramer::new();
        let mut long_header = vec![b'a'; super::MAX_HEADER_BYTES];
        assert_eq!(framer.advance(&long_header), super::FrameStatus::NeedMore);
        long_header.push(b'a');
        assert_eq!(
            framer.advance(&long_header),
            super::FrameStatus::Malformed(super::MalformedKind::Header)
        );
    }

    #[test]
    fn request_framer_frames_render_with_snapshot_filesystem_and_candidates_across_chunks() {
        let mut payload = b"render-files+snapshot 2 2 80 24 popup_key=7\n".to_vec();
        let mut snap = crate::protocol::Snapshot::from_fields(
            ["7", "3", "/work", "/home/u", "on", "git add fi", ""].map(|f| f.as_bytes().to_vec()),
        );
        snap.after_cursor = b"12\nEND\n\xff\0tail".to_vec();
        snap.write_to(&mut payload).unwrap();

        let query = crate::filesystem::FilesystemQuery {
            cwd: "/tmp/with\nnewline".into(),
            path_prefix: "END\nfile".into(),
            insertion_prefix: "f".into(),
            options: Default::default(),
        };
        crate::protocol::write_filesystem_query(&mut payload, &query).unwrap();

        payload.extend_from_slice(b"fi\n");
        payload.extend_from_slice(b"END\t\tcommand\n");
        payload.extend_from_slice(b"file.txt\t\tfile\n");
        payload.extend_from_slice(b"END\n");

        assert_eq!(
            feed_byte_by_byte(&payload),
            super::FrameStatus::Complete {
                request_end: payload.len()
            }
        );

        let mut framer = super::RequestFramer::new();
        let mut buf = Vec::new();
        for chunk in payload.chunks(7) {
            buf.extend_from_slice(chunk);
            let status = framer.advance(&buf);
            if buf.len() < payload.len() {
                assert_eq!(status, super::FrameStatus::NeedMore);
            } else {
                assert_eq!(
                    status,
                    super::FrameStatus::Complete {
                        request_end: payload.len()
                    }
                );
            }
        }
    }

    #[test]
    fn request_framer_preserves_pipelined_complete_key_bytes_after_end() {
        for end_marker in [b"END\n".as_slice(), b"END\r\n"] {
            let mut req = b"complete 5 2 80 24\nal\nalpha\t\nbeta\t\n".to_vec();
            req.extend_from_slice(end_marker);
            let expected_end = req.len();
            let trailing = b"KEY 1\n\rKEY 3\n\x1b[B";
            req.extend_from_slice(trailing);

            let mut framer = super::RequestFramer::new();
            assert_eq!(
                framer.advance(&req),
                super::FrameStatus::Complete {
                    request_end: expected_end
                }
            );
            assert_eq!(&req[expected_end..], trailing);

            let split_at = expected_end - 2;
            let mut framer = super::RequestFramer::new();
            let mut buf = req[..split_at].to_vec();
            assert_eq!(framer.advance(&buf), super::FrameStatus::NeedMore);
            buf.extend_from_slice(&req[split_at..]);
            assert_eq!(
                framer.advance(&buf),
                super::FrameStatus::Complete {
                    request_end: expected_end
                }
            );
            assert_eq!(&buf[expected_end..], trailing);
        }
    }

    #[test]
    fn request_framer_frames_abbreviation_fields_across_chunks_and_rejects_invalid_lengths() {
        let fields = ["gs -sb\nline2", "1", "gs", "0", "2", "1", "gs -sb"];
        let mut payload = format!("abbreviation shell accept {}\n", fields.len()).into_bytes();
        for field in fields {
            writeln!(&mut payload, "{}", field.len()).unwrap();
            payload.extend_from_slice(field.as_bytes());
            payload.push(b'\n');
        }
        assert_eq!(
            feed_byte_by_byte(&payload),
            super::FrameStatus::Complete {
                request_end: payload.len()
            }
        );

        for invalid in [
            b"abbreviation shell accept 1\nbad\n".as_slice(),
            b"abbreviation shell accept 1\n1\na!",
            b"abbreviation shell accept 1\n1048577\n",
            b"abbreviation shell accept 2\n1\n\xff\n",
        ] {
            let mut framer = super::RequestFramer::new();
            assert_eq!(
                framer.advance(invalid),
                super::FrameStatus::Malformed(super::MalformedKind::Body),
                "invalid={:?}",
                String::from_utf8_lossy(invalid)
            );
        }
    }

    #[test]
    fn request_framer_handles_oversized_candidates_and_exact_limit() {
        let mut exact = b"render 0 0 80 24\nprefix\n".to_vec();
        let line = "a".repeat(1023) + "\n";
        for _ in 0..(super::MAX_CANDIDATE_BYTES / line.len()) {
            exact.extend_from_slice(line.as_bytes());
        }
        let mut framer = super::RequestFramer::new();
        assert_eq!(framer.advance(&exact), super::FrameStatus::NeedMore);
        exact.extend_from_slice(b"EN");
        assert_eq!(framer.advance(&exact), super::FrameStatus::NeedMore);
        exact.extend_from_slice(b"D\n");
        assert_eq!(
            framer.advance(&exact),
            super::FrameStatus::Complete {
                request_end: exact.len()
            }
        );

        let mut over_with_end = b"render 0 0 80 24\nprefix\n".to_vec();
        for _ in 0..=(super::MAX_CANDIDATE_BYTES / line.len()) {
            over_with_end.extend_from_slice(line.as_bytes());
        }
        over_with_end.extend_from_slice(b"END\t\tcommand\nmore\nEND\n");
        let mut framer = super::RequestFramer::new();
        let super::FrameStatus::OversizedCandidates {
            tail_offset,
            mid_line,
        } = framer.advance(&over_with_end)
        else {
            panic!("expected OversizedCandidates");
        };
        assert!(!mid_line);
        let (_, drain_status) =
            super::OversizedDrainer::from_tail(&over_with_end[tail_offset..], mid_line);
        assert_eq!(drain_status, super::DrainStatus::Done);

        let mut single_huge = b"render 0 0 80 24\nprefix\n".to_vec();
        single_huge.extend(std::iter::repeat_n(b'x', super::MAX_CANDIDATE_BYTES + 16));
        let mut framer = super::RequestFramer::new();
        let super::FrameStatus::OversizedCandidates {
            tail_offset,
            mid_line,
        } = framer.advance(&single_huge)
        else {
            panic!("expected OversizedCandidates");
        };
        assert!(mid_line);
        let (mut drainer, status) =
            super::OversizedDrainer::from_tail(&single_huge[tail_offset..], mid_line);
        assert_eq!(status, super::DrainStatus::NeedMore);
        assert_eq!(
            drainer.feed(b"tail\nEND\t\tcmd\n"),
            super::DrainStatus::NeedMore
        );
        assert_eq!(drainer.feed(b"EN"), super::DrainStatus::NeedMore);
        assert_eq!(drainer.feed(b"D\r\n"), super::DrainStatus::Done);
    }

    #[test]
    fn request_framer_flags_invalid_snapshot_filesystem_candidates_and_length_lines_immediately() {
        for defect in [
            b"render+snapshot 0 0 80 24\n+1\na\n".as_slice(),
            b"render+snapshot 0 0 80 24\n01\na\n",
            b"render+snapshot 0 0 80 24\n1048577\n",
            b"render+snapshot 0 0 80 24\n1\na!",
            b"render-files 0 0 80 24\n65537\n",
            b"render-files 0 0 80 24\nbad\n",
            b"render-files 0 0 80 24\n1\n\0\n",
            b"render-files 0 0 80 24\n1\n\xff\n",
            b"render-files 0 0 80 24\n1\na!",
            b"render-files 0 0 80 24\n3\nrel\n0\n\n0\n\n",
            b"render 0 0 80 24\nprefix\n\xff\n",
        ] {
            let mut framer = super::RequestFramer::new();
            assert_eq!(
                framer.advance(defect),
                super::FrameStatus::Malformed(super::MalformedKind::Body),
                "defect={defect:?}"
            );
        }

        for header in [
            b"abbreviation shell accept 1\n".as_slice(),
            b"render+snapshot 0 0 80 24\n",
            b"render-files 0 0 80 24\n",
        ] {
            let mut unterminated = header.to_vec();
            unterminated.extend(std::iter::repeat_n(b' ', super::MAX_LENGTH_LINE_BYTES + 1));
            let mut framer = super::RequestFramer::new();
            assert_eq!(
                framer.advance(&unterminated),
                super::FrameStatus::Malformed(super::MalformedKind::LengthLine(header.len())),
                "unterminated header={:?}",
                String::from_utf8_lossy(header)
            );

            let mut terminated = header.to_vec();
            terminated.extend(std::iter::repeat_n(b' ', super::MAX_LENGTH_LINE_BYTES));
            terminated.extend_from_slice(b"1\na\n");
            let mut framer = super::RequestFramer::new();
            assert_eq!(
                framer.advance(&terminated),
                super::FrameStatus::Malformed(super::MalformedKind::LengthLine(header.len())),
                "terminated header={:?}",
                String::from_utf8_lossy(header)
            );
        }
    }

    #[test]
    fn serve_handles_stalled_clients_concurrent_requests_and_prompt_shutdown() {
        use crate::protocol::{Request, Response};
        use std::time::{Duration, Instant};

        let mut fixture = ServeFixture::new();

        let stalled_silent = UnixStream::connect(&fixture.sock_path).unwrap();
        let mut stalled_partial = UnixStream::connect(&fixture.sock_path).unwrap();
        stalled_partial
            .write_all(b"render 0 0 80 24\nprefix\ncand\t\tcommand\n")
            .unwrap();

        let workers: Vec<_> = (0..6)
            .map(|idx| {
                let path = fixture.sock_path.clone();
                std::thread::spawn(move || {
                    for iter in 0..4 {
                        let mut s = UnixStream::connect(&path).unwrap();
                        s.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
                        if (idx + iter) % 3 == 0 {
                            s.write_all(b"ping\n").unwrap();
                            let mut reply = String::new();
                            BufReader::new(s).read_line(&mut reply).unwrap();
                            assert_eq!(reply, "OK\n");
                        } else if (idx + iter) % 3 == 1 {
                            s.write_all(&Request::Ping.serialize()).unwrap();
                            let resp = Response::deserialize(&mut BufReader::new(s)).unwrap();
                            assert!(matches!(resp, Response::Success { .. }));
                        } else {
                            s.write_all(b"render 2 2 80 24\ngi\ngit\tVCS\tcommand\nEND\n")
                                .unwrap();
                            let mut out = Vec::new();
                            s.read_to_end(&mut out).unwrap();
                            let (header, tty) = read_text_ok(&out);
                            assert!(header.starts_with("OK "));
                            assert!(!tty.is_empty());
                        }
                    }
                })
            })
            .collect();
        for w in workers {
            w.join().unwrap();
        }

        {
            let mut s = fixture.connect(Duration::from_secs(1));
            s.write_all(b"complete 5 2 80 24\nal\nalpha\t\nbeta\t\nEND\nKEY 1\n\r")
                .unwrap();
            let mut out = Vec::new();
            s.read_to_end(&mut out).unwrap();
            let mut reader = BufReader::new(Cursor::new(out));
            let _ = read_frame(&mut reader);
            let (done, _) = read_done(&mut reader);
            assert!(done.starts_with("DONE 0 alpha"), "{done}");
        }

        {
            let mut s = fixture.connect(Duration::from_secs(1));
            let line = "z".repeat(1023) + "\n";
            let mut req = b"render 0 0 80 24\nprefix\n".to_vec();
            for _ in 0..=(super::MAX_CANDIDATE_BYTES / line.len()) {
                req.extend_from_slice(line.as_bytes());
            }
            req.extend_from_slice(b"END\n");
            s.write_all(&req).unwrap();
            let mut reply = String::new();
            BufReader::new(s).read_line(&mut reply).unwrap();
            assert_eq!(reply, "ERROR payload too large\n");
        }

        let started = Instant::now();
        fixture.shutdown();
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "shutdown waited on stalled clients: {:?}",
            started.elapsed()
        );
        assert!(!fixture.sock_path.exists());

        drop(stalled_silent);
        drop(stalled_partial);
    }

    #[test]
    fn serve_handles_slow_reader_partial_writes_without_blocking_other_clients() {
        use std::os::fd::AsRawFd;
        use std::time::Duration;

        let mut fixture = ServeFixture::start(|server| {
            server.config.max_rows = 2400;
        });

        let mut slow_client = fixture.connect(Duration::from_secs(2));
        let small_buf: libc::c_int = 4096;
        let rc = unsafe {
            libc::setsockopt(
                slow_client.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_RCVBUF,
                (&small_buf as *const libc::c_int).cast(),
                std::mem::size_of::<libc::c_int>() as libc::socklen_t,
            )
        };
        assert_eq!(rc, 0);

        let mut req = b"render 0 0 320 2405\nc\n".to_vec();
        for i in 0..2400 {
            writeln!(
                &mut req,
                "candidate-{i:04}-{}\t{}\tcommand",
                "x".repeat(40),
                "desc ".repeat(12)
            )
            .unwrap();
        }
        req.extend_from_slice(b"END\n");
        slow_client.write_all(&req).unwrap();

        std::thread::sleep(Duration::from_millis(30));
        fixture.assert_ping();

        let mut response = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match slow_client.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => response.extend_from_slice(&chunk[..n]),
                Err(e) => panic!("slow reader failed: {e}"),
            }
        }
        let (header, tty) = read_text_ok(&response);
        assert!(header.starts_with("OK "), "{header}");
        assert!(
            tty.len() > 260_000,
            "expected response larger than default AF_UNIX send buffer, got {}",
            tty.len()
        );

        fixture.shutdown();
    }

    fn write_all_allow_early_close(stream: &mut UnixStream, bytes: &[u8]) {
        if let Err(err) = stream.write_all(bytes) {
            assert!(
                matches!(
                    err.kind(),
                    std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset
                ),
                "unexpected write error: {err}"
            );
        }
    }

    #[test]
    fn serve_rejects_oversized_unterminated_header_without_executing_command() {
        use std::time::Duration;

        let mut fixture = ServeFixture::new();

        let mut bad = fixture.connect(Duration::from_secs(1));
        let mut payload = b"shutdown".to_vec();
        payload.resize(super::MAX_HEADER_BYTES + 1, b' ');
        write_all_allow_early_close(&mut bad, &payload);
        let mut bad_reply = String::new();
        BufReader::new(bad).read_line(&mut bad_reply).unwrap();
        assert_eq!(bad_reply, "ERROR unknown request\n");

        fixture.assert_ping();
        fixture.shutdown();
    }

    #[test]
    fn serve_rejects_oversized_or_non_utf8_prefix_immediately_without_running_request() {
        use std::time::Duration;

        let mut fixture = ServeFixture::new();

        let mut oversized = b"complete 5 2 80 24\n".to_vec();
        oversized.extend(std::iter::repeat_n(b'a', super::MAX_HEADER_BYTES + 1));
        oversized.extend_from_slice(b"\nalpha\t\tcommand\nEND\nKEY 1\n\r");
        let mut s = fixture.connect(Duration::from_secs(1));
        write_all_allow_early_close(&mut s, &oversized);
        let mut reply = String::new();
        BufReader::new(s).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR invalid prefix\n");

        let mut bad_utf8 = fixture.connect(Duration::from_secs(1));
        bad_utf8
            .write_all(b"complete 5 2 80 24\n\xff\nalpha\t\tcommand\nEND\nKEY 1\n\r")
            .unwrap();
        let mut reply = String::new();
        BufReader::new(bad_utf8).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR invalid prefix\n");

        let mut unterminated = fixture.connect(Duration::from_millis(500));
        let mut payload = b"render 0 0 80 24\n".to_vec();
        payload.extend(std::iter::repeat_n(b'p', super::MAX_HEADER_BYTES + 1));
        write_all_allow_early_close(&mut unterminated, &payload);
        let mut reply = String::new();
        BufReader::new(unterminated).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR invalid prefix\n");

        fixture.assert_ping();
        fixture.shutdown();
    }

    #[test]
    fn serve_rejects_oversized_length_lines_invalid_utf8_and_relative_cwd_immediately() {
        use std::time::Duration;

        let mut fixture = ServeFixture::start(|server| {
            server.config.expand_abbreviation_on_enter = true;
        });

        let mut bad_abbr = fixture.connect(Duration::from_millis(500));
        bad_abbr
            .write_all(b"abbreviation shell accept 2\n1\n\xff\n")
            .unwrap();
        let mut reply = String::new();
        BufReader::new(bad_abbr).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR abbreviation-frame\n");

        let mut padded_abbr = fixture.connect(Duration::from_millis(500));
        let mut req = b"abbreviation shell accept 1\n".to_vec();
        req.extend(std::iter::repeat_n(b' ', super::MAX_LENGTH_LINE_BYTES));
        req.extend_from_slice(b"1\na\n");
        padded_abbr.write_all(&req).unwrap();
        let mut reply = String::new();
        BufReader::new(padded_abbr).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR abbreviation-frame\n");

        let mut padded_fs = fixture.connect(Duration::from_millis(500));
        let mut req = b"render-files 0 0 80 24\n1".to_vec();
        req.extend(std::iter::repeat_n(b' ', super::MAX_LENGTH_LINE_BYTES));
        req.extend_from_slice(b"\n/\n0\n\n0\n\n\nEND\n");
        padded_fs.write_all(&req).unwrap();
        let mut reply = String::new();
        BufReader::new(padded_fs).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR invalid filesystem field length\n");

        let mut bad_cand = fixture.connect(Duration::from_millis(500));
        bad_cand
            .write_all(b"render 0 0 80 24\nprefix\n\xff\n")
            .unwrap();
        let mut reply = String::new();
        BufReader::new(bad_cand).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR missing payload\n");

        let mut rel_cwd = fixture.connect(Duration::from_secs(1));
        let mut req = b"render-files 0 0 80 24\n3\nrel\n0\n\n0\n\nprefix\n".to_vec();
        let line = "z".repeat(1023) + "\n";
        for _ in 0..=(super::MAX_CANDIDATE_BYTES / line.len()) {
            req.extend_from_slice(line.as_bytes());
        }
        req.extend_from_slice(b"END\n");
        write_all_allow_early_close(&mut rel_cwd, &req);
        let mut reply = String::new();
        BufReader::new(rel_cwd).read_line(&mut reply).unwrap();
        assert_eq!(reply, "ERROR relative filesystem cwd\n");

        fixture.shutdown();
    }

    #[test]
    fn abandoned_partial_abbreviation_request_invalidates_session() {
        use crate::protocol::AbbreviationObservation as Event;
        use std::time::{Duration, Instant};

        for trigger_pollnval in [false, true] {
            let mut server = test_server();
            server.config.expand_abbreviation_on_enter = true;
            server.abbreviation_event("shell", Event::Reset);
            assert!(server.abbreviation_sessions.contains_key("shell"));

            let (_client, server_end) = UnixStream::pair().unwrap();
            server_end.set_nonblocking(true).unwrap();
            let partial = b"abbreviation shell accept 7\n2\ngs\n".to_vec();
            let mut framer = super::RequestFramer::new();
            assert_eq!(framer.advance(&partial), super::FrameStatus::NeedMore);

            let now = Instant::now();
            let conn = super::PendingConn::Reading(super::ReadingConn {
                stream: server_end,
                buf: partial,
                framer,
                deadline: now - Duration::from_secs(1),
            });
            let mut scratch = vec![0u8; 256];
            let mut response_buf = Vec::new();
            let revents = if trigger_pollnval {
                libc::POLLNVAL
            } else {
                libc::POLLIN
            };
            let (next, shutdown) =
                server.step_pending_conn(conn, revents, now, &mut scratch, &mut response_buf);
            assert!(next.is_none());
            assert!(!shutdown);
            assert!(
                !server.abbreviation_sessions.contains_key("shell"),
                "session should be cleared when trigger_pollnval={trigger_pollnval}"
            );
        }

        let mut fixture = ServeFixture::start(|server| {
            server.config.expand_abbreviation_on_enter = true;
            server
                .config
                .abbreviations
                .push(crate::config::Abbreviation {
                    trigger: "gs".into(),
                    expansion: "git status".into(),
                    description: String::new(),
                    when: Default::default(),
                });
        });

        let send_abbr = |req: &[u8]| -> String {
            let mut s = fixture.connect(Duration::from_secs(1));
            s.write_all(req).unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };

        let valid_accept =
            b"abbreviation shell accept 7\n2\ngs\n1\n1\n2\ngs\n1\n0\n1\n2\n1\n1\n2\ngs\n";
        send_abbr(b"abbreviation shell reset 0\n");
        assert!(send_abbr(valid_accept).contains("git status"));

        send_abbr(b"abbreviation shell reset 0\n");
        {
            let mut aborted = fixture.connect(Duration::from_secs(1));
            aborted
                .write_all(b"abbreviation shell accept 7\n2\ngs\n")
                .unwrap();
        }
        fixture.assert_ping();
        std::thread::sleep(Duration::from_millis(20));
        fixture.assert_ping();

        let after_abort = send_abbr(valid_accept);
        assert!(
            !after_abort.contains("git status"),
            "aborted abbreviation request left stale session: {after_abort:?}"
        );
        assert!(after_abort.starts_with("DONE 1\n"), "{after_abort:?}");

        fixture.shutdown();
    }

    #[test]
    fn pending_writing_resumes_and_completes_after_partial_nonblocking_write() {
        use std::os::fd::AsRawFd;
        use std::time::{Duration, Instant};

        let (mut reader_end, mut writer_end) = UnixStream::pair().unwrap();
        writer_end.set_nonblocking(true).unwrap();
        reader_end
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let small_buf: libc::c_int = 4096;
        let rc = unsafe {
            libc::setsockopt(
                writer_end.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_SNDBUF,
                (&small_buf as *const libc::c_int).cast(),
                std::mem::size_of::<libc::c_int>() as libc::socklen_t,
            )
        };
        assert_eq!(rc, 0);

        let payload: Vec<u8> = (0..131_072).map(|i| (i % 251) as u8).collect();
        let initial_offset = match super::try_write_nonblocking(&mut writer_end, &payload, 0) {
            super::WriteProgress::Pending(offset) => offset,
            super::WriteProgress::Complete => {
                panic!("expected partial write against 4096-byte send buffer")
            }
            super::WriteProgress::Failed => panic!("unexpected write failure"),
        };
        assert!(initial_offset > 0 && initial_offset < payload.len());

        let reader_thread = std::thread::spawn(move || {
            let mut received = Vec::new();
            reader_end.read_to_end(&mut received).unwrap();
            received
        });

        let mut server = test_server();
        let mut scratch = vec![0u8; 1024];
        let mut response_buf = Vec::new();
        let mut conn = Some(super::PendingConn::Writing {
            stream: writer_end,
            buf: payload[initial_offset..].to_vec(),
            offset: 0,
            deadline: Instant::now() + Duration::from_secs(2),
        });
        while let Some(pending) = conn.take() {
            let mut pfd = libc::pollfd {
                fd: pending.fd(),
                events: pending.events(),
                revents: 0,
            };
            let rc = unsafe { libc::poll(&mut pfd, 1, 2000) };
            assert!(rc > 0, "poll failed or timed out: {rc}");
            let (next, shutdown) = server.step_pending_conn(
                pending,
                pfd.revents,
                Instant::now(),
                &mut scratch,
                &mut response_buf,
            );
            assert!(!shutdown);
            conn = next;
        }

        let received = reader_thread.join().unwrap();
        assert_eq!(received, payload);
    }

    #[test]
    fn dialogue_text_requests_framer_and_async_worker_helpers() {
        use super::{
            AskInput, Candidate, CollectionError, DaemonServer, EngineInstruction, SupplyInput,
            SupplyPrep, TextAskRequest, TextSupplyRequest, handle_ask, io, prepare_supply,
            protocol, run_stdio_complete,
        };
        use std::time::{Duration, Instant};

        let mut server = test_server();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("only.txt"), "").unwrap();
        let cwd = dir.path().to_str().unwrap();

        let lex = crate::domain::LexicalFacts::from_encoded(
            "cat on".into(),
            6,
            crate::domain::OffsetEncoding::Utf8Bytes,
            4,
            6,
            crate::domain::CommandPosition::Argument,
            Some("cat".into()),
            crate::domain::QuoteState::Unquoted,
            crate::domain::TokenTopology::BareWord,
            crate::domain::ContextSupport::Verified,
        )
        .unwrap();
        let make_snap = |sess: &str, before: &str, after: &str| {
            protocol::Snapshot::from_fields(
                ["zsh", sess, cwd, "/home/u", "", before, after].map(|s| s.as_bytes().to_vec()),
            )
        };
        let ask_hdr = TextAskRequest {
            session_id: "ds1".into(),
            seq: 1,
            session_epoch: 1,
            action: crate::domain::DialogueAction::Tab,
            encoding: crate::domain::OffsetEncoding::Utf8Bytes,
            cursor_row: 2,
            cursor_col: 6,
            term_cols: 80,
            term_rows: 24,
            accept_single: true,
            filesystem_options: crate::filesystem::FilesystemOptions::default(),
        };

        // 1. Mismatched ask snapshots (session, before_cursor, after_cursor) return ERROR.
        for bad_snap in [
            make_snap("other", "cat on", ""),
            make_snap("ds1", "cat xx", ""),
            make_snap("ds1", "cat on", " tail"),
        ] {
            let mut req = format!("{}\n", ask_hdr.header_line()).into_bytes();
            bad_snap.write_to(&mut req).unwrap();
            protocol::write_lexical_facts(&mut req, &lex).unwrap();
            let out = run_text_request(&mut server, req);
            assert!(
                String::from_utf8_lossy(&out).starts_with("ERROR mismatched ask snapshot"),
                "got: {}",
                String::from_utf8_lossy(&out)
            );
        }

        // 2. Valid Ask + RequestFramer framing check -> GATHER; Supply with 0 candidates -> EDIT.
        let good_snap = make_snap("ds1", "cat on", "");
        let mut ask_req = format!("{}\n", ask_hdr.header_line()).into_bytes();
        good_snap.write_to(&mut ask_req).unwrap();
        protocol::write_lexical_facts(&mut ask_req, &lex).unwrap();
        let mut framer = super::RequestFramer::new();
        assert_eq!(
            framer.advance(&ask_req),
            super::FrameStatus::Complete {
                request_end: ask_req.len()
            }
        );
        let ask_out = run_text_request(&mut server, ask_req);
        assert_eq!(String::from_utf8_lossy(&ask_out), "GATHER seq=1\n");

        let supply_hdr = TextSupplyRequest {
            session_id: "ds1".into(),
            seq: 1,
            cand_count: 0,
            fallback_count: 0,
        };
        let mut supply_req = format!("{}\n", supply_hdr.header_line()).into_bytes();
        good_snap.write_to(&mut supply_req).unwrap();
        let mut supply_framer = super::RequestFramer::new();
        assert_eq!(
            supply_framer.advance(&supply_req),
            super::FrameStatus::Complete {
                request_end: supply_req.len()
            }
        );
        let supply_out = run_text_request(&mut server, supply_req);
        assert!(
            String::from_utf8_lossy(&supply_out).starts_with("EDIT "),
            "got: {}",
            String::from_utf8_lossy(&supply_out)
        );

        // 3. NotifyOnDrop finish + drop, and AsyncWorkerRuntime cancel_session_jobs & shutdown.
        let mut rt = super::AsyncWorkerRuntime::new().unwrap();
        let guard_finish = super::NotifyOnDrop {
            tx: Some(rt.tx.clone()),
            wake: rt.wake.notifier(),
            job_id: 10,
        };
        guard_finish.finish(Ok(None));
        let done1 = rt.rx.try_recv().unwrap();
        assert_eq!(done1.job_id, 10);
        assert!(done1.listing.is_ok());

        let guard_drop = super::NotifyOnDrop {
            tx: Some(rt.tx.clone()),
            wake: rt.wake.notifier(),
            job_id: 11,
        };
        drop(guard_drop);
        let done2 = rt.rx.try_recv().unwrap();
        assert_eq!(done2.job_id, 11);
        assert!(matches!(done2.listing, Err(CollectionError::Cancelled)));

        // Drain async results: active timeout -> CLEAR, cancelled timeout -> NOTHING.
        let make_prepared = |sid: &str, seq: u64, srv: &mut DaemonServer| {
            let mut h = ask_hdr.clone();
            h.session_id = sid.into();
            h.seq = seq;
            let snap = make_snap(sid, "cat on", "");
            let _ = srv.with_engine_ctx(|ctx| {
                handle_ask(
                    ctx,
                    AskInput {
                        session_id: sid.into(),
                        seq,
                        session_epoch: 1,
                        action: crate::domain::DialogueAction::Tab,
                        snapshot: snap.clone(),
                        lexical: lex.clone(),
                        fs_options: Default::default(),
                        cursor_row: 2,
                        cursor_col: 6,
                        term_cols: 80,
                        term_rows: 24,
                        accept_single: true,
                    },
                    Instant::now(),
                )
            });
            match srv.with_engine_ctx(|ctx| {
                prepare_supply(
                    ctx,
                    SupplyInput {
                        session_id: sid.into(),
                        seq,
                        post_snapshot: snap,
                        native_candidates: Vec::new(),
                        fallback_symbols: Vec::new(),
                    },
                    Instant::now(),
                )
            }) {
                SupplyPrep::Ready(p) => *p,
                other => panic!("expected Ready, got {other:?}"),
            }
        };

        let prep_active = make_prepared("t-act", 1, &mut server);
        let prep_cancel = make_prepared("t-can", 1, &mut server);
        let prep_high = make_prepared("t-can", 5, &mut server);
        let (s1_a, mut s1_b) = UnixStream::pair().unwrap();
        let (s2_a, mut s2_b) = UnixStream::pair().unwrap();
        let (s3_a, _s3_b) = UnixStream::pair().unwrap();
        s1_a.set_nonblocking(true).unwrap();
        s2_a.set_nonblocking(true).unwrap();
        s3_a.set_nonblocking(true).unwrap();
        let past = Instant::now() - Duration::from_secs(1);
        rt.in_flight.insert(
            1,
            super::InFlightSupply {
                stream: s1_a,
                prepared: prep_active,
                dir_path: dir.path().to_path_buf(),
                deadline: past,
            },
        );
        rt.in_flight.insert(
            2,
            super::InFlightSupply {
                stream: s2_a,
                prepared: prep_cancel,
                dir_path: dir.path().to_path_buf(),
                deadline: past,
            },
        );
        rt.in_flight.insert(
            3,
            super::InFlightSupply {
                stream: s3_a,
                prepared: prep_high,
                dir_path: dir.path().to_path_buf(),
                deadline: Instant::now() + Duration::from_secs(30),
            },
        );
        // Cancel only t-can seq <= 1 (job 2); job 1 (other session) and job 3 (seq 5) stay uncancelled.
        rt.cancel_session_jobs("t-can", Some(1));
        assert!(
            !rt.in_flight[&1]
                .prepared
                .pending
                .cancel_token
                .is_cancelled()
        );
        assert!(
            rt.in_flight[&2]
                .prepared
                .pending
                .cancel_token
                .is_cancelled()
        );
        assert!(
            !rt.in_flight[&3]
                .prepared
                .pending
                .cancel_token
                .is_cancelled()
        );

        s1_b.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        s2_b.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();

        // Also test completed-on-time job (EDIT) and completed-past-deadline job (CLEAR) via rx.
        let prep_done_ok = make_prepared("t-ok", 1, &mut server);
        let prep_done_late = make_prepared("t-late", 1, &mut server);
        let (s4_a, mut s4_b) = UnixStream::pair().unwrap();
        let (s5_a, mut s5_b) = UnixStream::pair().unwrap();
        s4_a.set_nonblocking(true).unwrap();
        s5_a.set_nonblocking(true).unwrap();
        s4_b.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        s5_b.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        rt.in_flight.insert(
            4,
            super::InFlightSupply {
                stream: s4_a,
                prepared: prep_done_ok,
                dir_path: dir.path().to_path_buf(),
                deadline: Instant::now() + Duration::from_secs(30),
            },
        );
        rt.in_flight.insert(
            5,
            super::InFlightSupply {
                stream: s5_a,
                prepared: prep_done_late,
                dir_path: dir.path().to_path_buf(),
                deadline: past,
            },
        );
        let listing = crate::filesystem::DirectoryListing::read_cancellable(dir.path(), &|| false)
            .unwrap()
            .unwrap();
        rt.tx
            .send(super::AsyncSupplyResult {
                job_id: 4,
                listing: Ok(Some(listing.clone())),
            })
            .unwrap();
        rt.tx
            .send(super::AsyncSupplyResult {
                job_id: 5,
                listing: Ok(Some(listing)),
            })
            .unwrap();

        // Expired job whose cancel_token was cancelled while seq is STILL current must still reply NOTHING.
        let prep_can_cur = make_prepared("t-can-cur", 1, &mut server);
        prep_can_cur.pending.cancel_token.cancel();
        let (s6_a, mut s6_b) = UnixStream::pair().unwrap();
        s6_a.set_nonblocking(true).unwrap();
        s6_b.set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        rt.in_flight.insert(
            6,
            super::InFlightSupply {
                stream: s6_a,
                prepared: prep_can_cur,
                dir_path: dir.path().to_path_buf(),
                deadline: past,
            },
        );

        server.async_runtime = Some(rt);
        let mut pending_conns = Vec::new();
        let mut resp_buf = Vec::new();
        server.drain_async_results(Instant::now(), &mut pending_conns, &mut resp_buf);
        let mut got1 = String::new();
        let mut got2 = String::new();
        let mut got4 = String::new();
        let mut got5 = String::new();
        let mut got6 = String::new();
        s1_b.read_to_string(&mut got1).unwrap();
        s2_b.read_to_string(&mut got2).unwrap();
        s4_b.read_to_string(&mut got4).unwrap();
        s5_b.read_to_string(&mut got5).unwrap();
        s6_b.read_to_string(&mut got6).unwrap();
        assert_eq!(got1, "CLEAR\n");
        assert_eq!(got2, "NOTHING\n");
        assert!(got4.starts_with("EDIT "), "got4: {got4:?}");
        assert_eq!(got5, "CLEAR\n");
        assert_eq!(got6, "NOTHING\n");

        // Dispatch Ask with stale seq must NOT cancel in-flight job 3 (t-can seq 5),
        // while newer seq=6 MUST cancel job 3.
        let mut stale_ask_hdr = ask_hdr.clone();
        stale_ask_hdr.session_id = "t-can".into();
        stale_ask_hdr.seq = 4;
        let stale_snap = make_snap("t-can", "cat on", "");
        let mut stale_req = format!("{}\n", stale_ask_hdr.header_line()).into_bytes();
        stale_snap.write_to(&mut stale_req).unwrap();
        protocol::write_lexical_facts(&mut stale_req, &lex).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&run_text_request(&mut server, stale_req)),
            "NOTHING\n"
        );
        assert!(
            !server.async_runtime.as_ref().unwrap().in_flight[&3]
                .prepared
                .pending
                .cancel_token
                .is_cancelled()
        );
        stale_ask_hdr.seq = 6;
        let mut newer_req = format!("{}\n", stale_ask_hdr.header_line()).into_bytes();
        stale_snap.write_to(&mut newer_req).unwrap();
        protocol::write_lexical_facts(&mut newer_req, &lex).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&run_text_request(&mut server, newer_req)),
            "GATHER seq=6\n"
        );
        assert!(
            server.async_runtime.as_ref().unwrap().in_flight[&3]
                .prepared
                .pending
                .cancel_token
                .is_cancelled()
        );

        // Uncached directory in Supply offloads to worker pool with incrementing job_id & future deadline;
        // once cached fresh in directory_cache, a second Supply responds synchronously.
        let fresh_dir = tempfile::tempdir().unwrap();
        std::fs::write(fresh_dir.path().join("only.txt"), "").unwrap();
        let fresh_cwd = fresh_dir.path().to_str().unwrap();
        let make_fresh_snap = |sess: &str| {
            protocol::Snapshot::from_fields(
                ["zsh", sess, fresh_cwd, "/home/u", "", "cat on", ""]
                    .map(|s| s.as_bytes().to_vec()),
            )
        };
        for (sess, expected_job_id) in [("off1", 1u64), ("off2", 2u64)] {
            let mut ah = ask_hdr.clone();
            ah.session_id = sess.into();
            ah.seq = 1;
            let snap = make_fresh_snap(sess);
            let mut ar = format!("{}\n", ah.header_line()).into_bytes();
            snap.write_to(&mut ar).unwrap();
            protocol::write_lexical_facts(&mut ar, &lex).unwrap();
            assert_eq!(
                String::from_utf8_lossy(&run_text_request(&mut server, ar)),
                "GATHER seq=1\n"
            );
            let sh = TextSupplyRequest {
                session_id: sess.into(),
                seq: 1,
                cand_count: 0,
                fallback_count: 0,
            };
            let mut sr = format!("{}\n", sh.header_line()).into_bytes();
            snap.write_to(&mut sr).unwrap();
            let (sock_a, _sock_b) = UnixStream::pair().unwrap();
            let mut rdr = BufReader::new(sr.as_slice());
            let mut out = Vec::new();
            let outcome = server
                .dispatch_text_request(&mut rdr, &mut out, None, &sock_a, |r| r.buffer().to_vec());
            assert_eq!(outcome, super::RequestOutcome::HandedOff);
            let rt_ref = server.async_runtime.as_ref().unwrap();
            assert!(rt_ref.in_flight.contains_key(&expected_job_id));
            assert!(rt_ref.in_flight[&expected_job_id].deadline > Instant::now());
        }
        // Now populate directory_cache for fresh_dir so the next Supply stays synchronous (Respond).
        let _ = server
            .directory_cache
            .get_or_read(fresh_dir.path(), &|| false);
        let mut ah3 = ask_hdr.clone();
        ah3.session_id = "off3".into();
        ah3.seq = 1;
        let snap3 = make_fresh_snap("off3");
        let mut ar3 = format!("{}\n", ah3.header_line()).into_bytes();
        snap3.write_to(&mut ar3).unwrap();
        protocol::write_lexical_facts(&mut ar3, &lex).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&run_text_request(&mut server, ar3)),
            "GATHER seq=1\n"
        );
        let sh3 = TextSupplyRequest {
            session_id: "off3".into(),
            seq: 1,
            cand_count: 0,
            fallback_count: 0,
        };
        let mut sr3 = format!("{}\n", sh3.header_line()).into_bytes();
        snap3.write_to(&mut sr3).unwrap();
        let (sock_a3, _sock_b3) = UnixStream::pair().unwrap();
        let mut rdr3 = BufReader::new(sr3.as_slice());
        let mut out3 = Vec::new();
        assert_eq!(
            server.dispatch_text_request(&mut rdr3, &mut out3, None, &sock_a3, |r| {
                r.buffer().to_vec()
            }),
            super::RequestOutcome::Respond
        );
        assert!(String::from_utf8_lossy(&out3).starts_with("EDIT "));

        let rt_ref = server.async_runtime.as_mut().unwrap();
        let tok1 = Arc::clone(&rt_ref.in_flight[&1].prepared.pending.cancel_token);
        assert!(!tok1.is_cancelled());
        rt_ref.shutdown();
        assert!(tok1.is_cancelled());
        assert!(rt_ref.in_flight.is_empty());

        // Event-loop helper boundary checks (accept slots, poll timeout, wake readiness).
        assert!(super::accept_slots_available(0, 0, 0));
        assert!(super::accept_slots_available(
            super::MAX_PENDING_CONNS - 1,
            0,
            super::MAX_ACCEPTS_PER_POLL - 1
        ));
        assert!(!super::accept_slots_available(
            super::MAX_PENDING_CONNS,
            0,
            0
        ));
        assert!(!super::accept_slots_available(
            super::MAX_PENDING_CONNS - 2,
            2,
            0
        ));
        assert!(!super::accept_slots_available(
            0,
            0,
            super::MAX_ACCEPTS_PER_POLL
        ));
        let base_now = Instant::now();
        assert_eq!(
            super::compute_poll_timeout_ms(std::iter::empty(), base_now),
            -1
        );
        assert_eq!(
            super::compute_poll_timeout_ms(std::iter::once(base_now), base_now),
            0
        );
        assert!(
            super::compute_poll_timeout_ms(
                std::iter::once(base_now + Duration::from_millis(50)),
                base_now
            ) >= 40
        );
        assert!(!super::should_drain_async(0, false));
        assert!(!super::should_drain_async(libc::POLLOUT, false));
        assert!(super::should_drain_async(libc::POLLIN, false));
        assert!(super::should_drain_async(0, true));

        // 4. reply_error, write_instruction_or_error (with invalid Edit missing buffer), and run_stdio_complete.
        let mut err_buf = Vec::new();
        super::reply_error(&mut err_buf, "bad");
        assert_eq!(err_buf, b"ERROR bad\n");

        let mut enc_err = Vec::new();
        super::write_instruction_or_error(
            &mut enc_err,
            &EngineInstruction::Edit {
                span: crate::domain::EditSpan { start: 0, end: 1 },
                encoding: crate::domain::OffsetEncoding::Utf8Bytes,
                payload: crate::domain::InsertionPayload::PreQuotedNative { text: "x".into() },
                chain: false,
                execute: false,
            },
            None,
        );
        assert_eq!(enc_err, b"ERROR internal encoding error\n");

        let mut stdio_out = Vec::new();
        run_stdio_complete(
            &mut io::Cursor::new(b""),
            &mut stdio_out,
            "al".into(),
            2,
            2,
            80,
            24,
            false,
            None,
            true,
            None,
            None,
            None,
            "alpha\tdesc\tfile\n",
            Vec::new(),
        );
        assert!(String::from_utf8_lossy(&stdio_out).starts_with("DONE 0 alpha"));

        // 5. setup_session_parsed distinguishes non-empty filesystem or parsed candidates with no match (cancel) vs empty (no_candidates).
        let mut out_fs = Vec::new();
        let fs_only: Arc<[Candidate]> = Arc::from(vec![Candidate::parse_line("beta\t\tfile")]);
        assert!(
            server
                .setup_session_parsed(
                    &mut out_fs,
                    "zzz".into(),
                    2,
                    3,
                    80,
                    24,
                    &[],
                    false,
                    None,
                    fs_only,
                )
                .is_none()
        );
        assert!(String::from_utf8_lossy(&out_fs).starts_with("DONE 1"));

        let mut out_parsed = Vec::new();
        let parsed_only = vec![
            Candidate::parse_line("alpha\t\tfile"),
            Candidate::parse_line("beta\t\tfile"),
        ];
        assert!(
            server
                .setup_session_parsed(
                    &mut out_parsed,
                    "zzz".into(),
                    2,
                    3,
                    80,
                    24,
                    &parsed_only,
                    false,
                    None,
                    Arc::default(),
                )
                .is_none()
        );
        assert!(String::from_utf8_lossy(&out_parsed).starts_with("DONE 1"));
    }
}
