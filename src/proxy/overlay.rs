//! The popup as an overlay on a terminal the proxy only forwards to.
//!
//! The proxy keeps a model of the screen (the mirror) that is fed every byte
//! the shell writes. The popup is written to the real terminal only, never to
//! the mirror, so the mirror always holds what is underneath. Removing the
//! popup is repainting those cells from the mirror.
//!
//! The adapter has the engine render the popup and hands the frame over
//! between two reports. Each read from the shell becomes one write to the
//! terminal: the popup removed, the shell's bytes, the popup drawn again if
//! the line is still where the frame was placed for. The proxy writes bytes
//! of its own only where the shell's stream is between sequences.

use super::stream::{Scanner, Segment};
use std::ffi::OsStr;
use std::num::NonZeroU16;
use std::ops::Range;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

const SYNC_BEGIN: &[u8] = b"\x1b[?2026h";
const SYNC_END: &[u8] = b"\x1b[?2026l";
/// Asks the terminal where the cursor is.
const CURSOR_QUERY: &[u8] = b"\x1b[6n";
/// A frame longer than this is not kept.
pub const MAX_FRAME: usize = 2 * 1024 * 1024;

/// The rows a popup is on. A frame clears its rows from edge to edge, so
/// they are put back whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rows {
    pub first: u16,
    pub count: u16,
}

/// A popup as the engine answers with it: where it is, the cursor row after
/// any scrolling to make room, and the bytes that draw it.
#[derive(Debug, PartialEq, Eq)]
pub struct EngineFrame {
    pub row: u16,
    pub height: u16,
    pub cursor_row: u16,
    pub bytes: Vec<u8>,
}

/// What a read from the shell or from the terminal turns into.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Output {
    /// Bytes for the terminal.
    pub terminal: Vec<u8>,
    /// Bytes for the shell to read as input.
    pub shell: Vec<u8>,
}

/// A popup the engine rendered, to be shown.
struct HandedFrame {
    bytes: Vec<u8>,
    rows: Rows,
    /// The cursor row and terminal size the frame was placed for. Its bytes
    /// move absolutely, so it is good for those only.
    cursor_row: u16,
    size: (u16, u16),
    /// The cursor column the adapter had the frame rendered for.
    rendered_for: Option<u16>,
}

/// A frame the adapter has started to hand over.
struct Incoming {
    row: u16,
    height: u16,
    scrolled: u16,
    /// Nothing once the frame is not to be shown: the terminal changed size
    /// under it, or it is too long. It is still read to its end mark.
    bytes: Option<Vec<u8>>,
    request: Option<Replay>,
}

/// What the proxy needs to ask the engine again for the popup the adapter
/// handed over, at another cursor or size, without a call into the shell.
/// The engine remembers the rest under the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// The engine's socket.
    pub socket: PathBuf,
    /// The key the engine keeps the shell's last popup under.
    pub popup_key: String,
    /// The text the candidates are narrowed by. The screen shows it before
    /// the cursor for as long as the request is about the line.
    pub prefix: Vec<u8>,
}

impl Replay {
    /// Reads `<socket> US <popup key> US <prefix>`. The fields are apart by
    /// the unit separator, which a terminal driver passes on as it is.
    fn parse(payload: &[u8]) -> Option<Self> {
        let mut fields = payload.splitn(3, |&byte| byte == 0x1f);
        let socket = fields.next().filter(|socket| !socket.is_empty())?;
        let popup_key = std::str::from_utf8(fields.next()?).ok()?;
        let prefix = fields.next()?;
        // The key becomes a word of a request line.
        if popup_key.is_empty() || !popup_key.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return None;
        }
        Some(Self {
            socket: PathBuf::from(OsStr::from_bytes(socket)),
            popup_key: popup_key.to_string(),
            prefix: prefix.to_vec(),
        })
    }
}

/// A cursor and a terminal size, each (row, column) and (rows, columns).
pub type Place = ((u16, u16), (u16, u16));

/// The screen as the shell has drawn it, without the popup.
pub struct Mirror {
    parser: vt100::Parser,
}

fn non_zero(value: u16) -> NonZeroU16 {
    NonZeroU16::new(value).unwrap_or(NonZeroU16::MIN)
}

impl Mirror {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self {
            parser: vt100::Parser::new(non_zero(rows), non_zero(cols), 0),
        }
    }

    pub fn process(&mut self, bytes: &[u8]) {
        self.parser.process(bytes);
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.parser.set_size(non_zero(rows), non_zero(cols));
    }

    pub fn size(&self) -> (u16, u16) {
        let (rows, cols) = self.parser.screen().size();
        (rows.get(), cols.get())
    }

    pub fn cursor(&self) -> (u16, u16) {
        self.parser.screen().cursor_position()
    }

    fn alternate_screen(&self) -> bool {
        self.parser.screen().alternate_screen()
    }

    #[cfg(test)]
    fn contents(&self) -> String {
        self.parser.screen().contents()
    }

    /// The text of the line the cursor is on, to the left of the cursor. A
    /// line the terminal wrapped is read from the row it starts on.
    pub fn text_before_cursor(&self) -> String {
        let screen = self.parser.screen();
        let (row, col) = screen.cursor_position();
        let cols = self.size().1;
        let mut first = row;
        while first > 0 && screen.row_wrapped(first - 1) {
            first -= 1;
        }
        let mut text = String::new();
        for r in first..=row {
            let end = if r == row { col.min(cols) } else { cols };
            for c in 0..end {
                match screen.cell(r, c) {
                    Some(cell) if cell.is_wide_continuation() => {}
                    Some(cell) if cell.has_contents() => text.push_str(cell.contents()),
                    _ => text.push(' '),
                }
            }
        }
        text
    }

    /// Bytes that put `rows` back as the shell drew them. The cursor and the
    /// drawing attributes are left anywhere; `restore_state` follows.
    fn repaint(&self, rows: Rows, out: &mut Vec<u8>) {
        let screen = self.parser.screen();
        let (height, cols) = self.size();
        let (first, count) = (usize::from(rows.first), usize::from(rows.count));
        // `rows_formatted` continues a wrapped line from the row above when
        // asked for a whole row. Rows are placed here one by one, so the last
        // column is asked for separately.
        let body = screen.rows_formatted(0, cols.saturating_sub(1).max(1));
        let edge = screen.rows_formatted(cols - 1, 1);
        for (row, (body, edge)) in (rows.first..height).zip(body.zip(edge).skip(first).take(count))
        {
            // Blank the row, then draw what the mirror has in it.
            out.extend(format!("\x1b[{};1H\x1b[m\x1b[2K", row + 1).as_bytes());
            out.extend(body.as_bytes());
            // The second half of a wide character came with its first half.
            // Asked for alone, it is an erase that takes the character away.
            let half = screen
                .cell(row, cols - 1)
                .is_some_and(vt100::Cell::is_wide_continuation);
            if cols > 1 && !half {
                out.extend(format!("\x1b[{};{}H\x1b[m", row + 1, cols).as_bytes());
                out.extend(edge.as_bytes());
            }
        }
    }

    /// Bytes that put the cursor, its visibility and the drawing attributes
    /// back to what the shell left.
    fn restore_state(&self, out: &mut Vec<u8>) {
        let screen = self.parser.screen();
        out.extend(b"\x1b[m");
        out.extend(screen.cursor_state_formatted().as_bytes());
        out.extend(screen.attributes_formatted().as_bytes());
    }
}

/// Finds the terminal's answer to a cursor question, `ESC [ row ; col R`, and
/// returns where it is and the zero-based position it gives.
fn find_cursor_report(input: &[u8]) -> Option<(Range<usize>, (u16, u16))> {
    let mut from = 0;
    while let Some(at) = input[from..].windows(2).position(|w| w == b"\x1b[") {
        let start = from + at;
        let body = &input[start + 2..];
        let end = body
            .iter()
            .position(|b| !(b.is_ascii_digit() || *b == b';'))?;
        if body[end] == b'R'
            && let Ok(text) = std::str::from_utf8(&body[..end])
            && let Some((row, col)) = text.split_once(';')
            && let (Ok(row), Ok(col)) = (row.parse::<u16>(), col.parse::<u16>())
            && row > 0
            && col > 0
        {
            return Some((start..start + 2 + end + 1, (row - 1, col - 1)));
        }
        from = start + 2;
    }
    None
}

/// Where the end of `input` may be the start of an answer that the next read
/// completes: `ESC`, `ESC [`, and digits with at most one `;` after those.
fn unfinished_report(input: &[u8]) -> usize {
    let Some(start) = input.iter().rposition(|&byte| byte == 0x1b) else {
        return input.len();
    };
    let complete = match &input[start + 1..] {
        [] => false,
        [b'[', digits @ ..] => {
            digits.iter().any(|b| !(b.is_ascii_digit() || *b == b';'))
                || digits.iter().filter(|&&b| b == b';').count() > 1
        }
        _ => true,
    };
    if complete { input.len() } else { start }
}

pub struct Overlay {
    mirror: Mirror,
    scanner: Scanner,
    shown: Option<Rows>,
    /// The frame to show while the line stays where it was placed for.
    handed: Option<HandedFrame>,
    incoming: Option<Incoming>,
    /// The request behind the popup the adapter last handed over. It stands
    /// until the adapter hands another or takes the popup away.
    wanted: Option<Replay>,
    /// Where `wanted` was last sent again, so that one place asks once.
    replayed_at: Option<Place>,
    /// How far the column the adapter had a frame rendered for is from where
    /// the cursor came to rest. The adapter asks for a frame before the shell
    /// has drawn the key, so the two differ, and a request sent again keeps
    /// the difference: the popup comes back in the column it was in.
    column_lead: i32,
    /// The popup is held back until the terminal says where its cursor is.
    holding: bool,
    /// The terminal is to be asked as soon as the shell's stream allows it.
    ask_due: bool,
    /// The mirror's cursor when the terminal was last asked for its own.
    asked_at: (u16, u16),
    /// Answers the terminal still owes. Each is kept from the shell.
    questions: usize,
    /// The row the terminal answered, until the shell's stream is between
    /// sequences and the mirror can be moved.
    answer_due: Option<u16>,
    /// The end of the last read from the terminal, where it may be the start
    /// of an answer.
    input_held: Vec<u8>,
    /// Why the last attempt to draw ended as it did, for the debug log.
    outcome: &'static str,
    /// What the terminal last answered and what was done with it, for the
    /// debug log.
    answered: Option<String>,
}

impl Overlay {
    /// `key` is what the adapter's reports carry; see [`Scanner::new`].
    pub fn new(rows: u16, cols: u16, key: &[u8]) -> Self {
        Self {
            mirror: Mirror::new(rows, cols),
            scanner: Scanner::new(key),
            shown: None,
            handed: None,
            incoming: None,
            wanted: None,
            replayed_at: None,
            column_lead: 0,
            holding: false,
            ask_due: false,
            asked_at: (0, 0),
            questions: 0,
            answer_due: None,
            input_held: Vec::new(),
            outcome: "nothing handed over",
            answered: None,
        }
    }

    pub fn mirror(&self) -> &Mirror {
        &self.mirror
    }

    pub fn popup(&self) -> Option<Rows> {
        self.shown
    }

    pub fn outcome(&self) -> &'static str {
        self.outcome
    }

    /// What the terminal answered since this was last called.
    pub fn take_answered(&mut self) -> Option<String> {
        self.answered.take()
    }

    /// Takes bytes the shell wrote and returns what to write where.
    pub fn on_output(&mut self, data: &[u8]) -> Output {
        // Where the last read ended inside a sequence or a character, this
        // one starts inside it, and nothing of ours may come first.
        let starts_clean = self.scanner.at_boundary();
        let was_alternate = self.mirror.alternate_screen();
        let scanned = self.scanner.feed(data);
        let mut erase = Vec::new();
        let erased = self.erase(&mut erase);
        let mut body = Vec::new();
        let mut shell = Vec::new();
        for segment in scanned.segments {
            match segment {
                Segment::Bytes(bytes) => match &mut self.incoming {
                    // Between the marks of a handed frame: the popup itself,
                    // which neither the terminal nor the mirror gets as it is.
                    Some(incoming) => {
                        incoming.bytes = incoming.bytes.take().and_then(|mut kept| {
                            kept.extend(&bytes);
                            (kept.len() <= MAX_FRAME).then_some(kept)
                        });
                    }
                    None => {
                        self.mirror.process(&bytes);
                        match body.is_empty() {
                            true => body = bytes,
                            false => body.extend(bytes),
                        }
                    }
                },
                Segment::Report(report) => self.on_report(&report, &mut body, &mut shell),
            }
        }
        if was_alternate && !self.mirror.alternate_screen() {
            // The shell's own screen is back. What happened to it meanwhile,
            // a resize for one, the mirror may not have followed: ask.
            self.holding = true;
            self.answer_due = None;
            self.ask_due = true;
        }
        self.settle_answer();
        let mut draw = Vec::new();
        let drawn = self.draw(&mut draw);
        let mut terminal = if drawn && starts_clean {
            // Removal, the shell's bytes and the new popup show as one step.
            [SYNC_BEGIN, &erase, &body, &draw, SYNC_END].concat()
        } else if erased || drawn {
            // The shell's bytes may start or end inside a sequence. A popup
            // is only up where a read ended between sequences, so its
            // removal comes before them and a new one after them.
            let mut terminal = synchronized(erase, erased);
            terminal.extend(body);
            terminal.extend(synchronized(draw, drawn));
            terminal
        } else {
            body
        };
        if self.ask_due {
            self.ask(&mut terminal);
        }
        Output { terminal, shell }
    }

    /// Acts on one report. `body` is what this read has for the terminal so
    /// far, and `shell` what it has for the shell.
    fn on_report(&mut self, report: &[u8], body: &mut Vec<u8>, shell: &mut Vec<u8>) {
        // A frame's start may be followed by the request behind it, which
        // holds any bytes.
        let (report, request) = match report.iter().position(|&byte| byte == 0x1f) {
            Some(at) => (&report[..at], Replay::parse(&report[at + 1..])),
            None => (report, None),
        };
        let text = String::from_utf8_lossy(report);
        let mut fields = text.split(';');
        match fields.next().unwrap_or_default() {
            // The adapter asks where the cursor is. The mirror knows, so the
            // terminal is not asked; the answer has the terminal's form.
            "cursor?" => {
                let (row, col) = self.mirror.cursor();
                shell.extend(format!("\x1b[{};{}R", row + 1, col + 1).as_bytes());
            }
            "frame-begin" => {
                let mut number = || fields.next().and_then(|field| field.parse::<u16>().ok());
                self.incoming = match (number(), number(), number()) {
                    (Some(row), Some(height), Some(scrolled)) => Some(Incoming {
                        row,
                        height,
                        scrolled,
                        bytes: Some(Vec::new()),
                        request,
                    }),
                    _ => None,
                };
            }
            "frame-end" => {
                if let Some(incoming) = self.incoming.take() {
                    self.wanted = incoming.request;
                    self.replayed_at = None;
                    // One that is not to be shown leaves its request, which
                    // is sent again.
                    self.handed = None;
                    if let Some(bytes) = incoming.bytes {
                        let frame = EngineFrame {
                            row: incoming.row,
                            height: incoming.height,
                            cursor_row: self.mirror.cursor().0.saturating_sub(incoming.scrolled),
                            bytes,
                        };
                        let rendered_for = self.mirror.cursor().1;
                        self.take_frame(frame, Some(rendered_for), body);
                    }
                }
            }
            "clear" => {
                self.handed = None;
                self.incoming = None;
                self.wanted = None;
            }
            _ => {}
        }
    }

    /// Makes a frame the popup to show. `body` gets what has to reach the
    /// terminal before anything the shell writes next.
    fn take_frame(&mut self, frame: EngineFrame, rendered_for: Option<u16>, body: &mut Vec<u8>) {
        let mut bytes = frame.bytes;
        let scrolled = self.mirror.cursor().0.saturating_sub(frame.cursor_row);
        if scrolled > 0 {
            // The engine made room by scrolling the screen, and the line the
            // cursor is on went up with it. That happens once, to the
            // terminal and the mirror alike; the rest of the frame may be
            // drawn again and again.
            let scroll = format!("\x1b[{scrolled}S");
            if !bytes.starts_with(scroll.as_bytes()) {
                // Not a frame that can be drawn twice.
                self.handed = None;
                return;
            }
            bytes.drain(..scroll.len());
            let moved = format!("{scroll}\x1b[{scrolled}A");
            body.extend(moved.as_bytes());
            self.mirror.process(moved.as_bytes());
        }
        self.handed = Some(HandedFrame {
            bytes,
            rows: Rows {
                first: frame.row,
                count: frame.height,
            },
            cursor_row: self.mirror.cursor().0,
            size: self.mirror.size(),
            rendered_for,
        });
    }

    /// The terminal changed size. Returns bytes for the terminal: a question
    /// about where its cursor is now, because a terminal moves its content on
    /// a resize in ways the mirror does not follow.
    pub fn on_resize(&mut self, rows: u16, cols: u16) -> Vec<u8> {
        // A signal without a new size (a multiplexer attaching, for one) makes
        // the shell redraw nothing, so the popup is still up. The size may
        // have gone and come back in between, though, and moved the line:
        // keep the popup, and ask.
        if (rows, cols) == self.mirror.size() {
            return self.ask_cursor();
        }
        // The terminal has rearranged its content, and the shell is about to
        // redraw from the prompt down. What is left of the popup goes then.
        self.shown = None;
        // The frame was placed for the old size. The request behind it
        // stands, and is sent again once the shell has redrawn its line. One
        // on its way is read to its end and dropped.
        self.handed = None;
        if let Some(incoming) = &mut self.incoming {
            incoming.bytes = None;
        }
        self.mirror.resize(rows, cols);
        self.ask_cursor()
    }

    /// Holds the popup back until the terminal has said where its cursor is,
    /// or `on_cursor_timeout`. Returns the question for the terminal, or
    /// nothing if it has to wait: it is written once the shell's stream is
    /// between sequences and the shell's own screen is the one shown.
    /// Asked once at the start too: the mirror begins as an empty screen with
    /// the cursor at the top, and the terminal the proxy starts in does not.
    pub fn ask_cursor(&mut self) -> Vec<u8> {
        self.holding = true;
        self.answer_due = None;
        let mut out = Vec::new();
        self.ask(&mut out);
        out
    }

    fn ask(&mut self, out: &mut Vec<u8>) {
        // On the alternate screen a program of its own may be asking the
        // terminal, and the answer would be about that screen.
        self.ask_due = !self.scanner.at_boundary() || self.mirror.alternate_screen();
        if !self.ask_due {
            out.extend(CURSOR_QUERY);
            self.asked_at = self.mirror.cursor();
            self.questions += 1;
        }
    }

    /// Whether the terminal has been asked and has not answered.
    pub fn awaiting_cursor(&self) -> bool {
        self.holding && !self.ask_due
    }

    /// Takes bytes the terminal sent and returns what to write where. The
    /// terminal's answers to the proxy's own questions are taken out; the
    /// keys around them go on to the shell in order.
    pub fn on_input(&mut self, data: &[u8]) -> Output {
        if self.questions == 0 && self.input_held.is_empty() {
            return Output {
                terminal: Vec::new(),
                shell: data.to_vec(),
            };
        }
        let mut out = Output::default();
        let mut input = std::mem::take(&mut self.input_held);
        input.extend_from_slice(data);
        let mut rest = &input[..];
        while self.questions > 0
            && let Some((range, (row, _))) = find_cursor_report(rest)
        {
            out.shell.extend(&rest[..range.start]);
            rest = &rest[range.end..];
            self.questions -= 1;
            // Only the answer to the last question is about the size the
            // mirror has now, and only while the popup still waits for it.
            let wanted = self.questions == 0 && self.holding && !self.ask_due;
            self.answered = Some(format!(
                "the terminal's cursor is on row {row}, asked with the mirror's at {:?}, {}",
                self.asked_at,
                if wanted { "taken" } else { "not wanted" }
            ));
            if wanted {
                self.answer_due = Some(row);
                self.settle_answer();
                out.terminal = self.redraw();
            }
        }
        // An answer may be cut in two by the read.
        let keep = match self.questions {
            0 => rest.len(),
            _ => unfinished_report(rest),
        };
        out.shell.extend(&rest[..keep]);
        self.input_held = rest[keep..].to_vec();
        out
    }

    /// Whether the end of the last read from the terminal is being kept
    /// until it is known to be a key or an answer.
    pub fn input_held(&self) -> bool {
        !self.input_held.is_empty()
    }

    /// Nothing more came: what was kept is keys for the shell.
    pub fn release_input(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.input_held)
    }

    /// The terminal has not answered in time: go on with the mirror as it
    /// is. A late answer is still kept from the shell.
    pub fn on_cursor_timeout(&mut self) -> Vec<u8> {
        if !self.holding {
            return Vec::new();
        }
        self.holding = false;
        self.ask_due = false;
        self.answer_due = None;
        self.redraw()
    }

    /// The terminal will not answer any more; what looks like an answer from
    /// now on is a key.
    pub fn forget_questions(&mut self) {
        self.questions = 0;
    }

    /// Moves the mirror to where the terminal said its cursor is, once the
    /// shell's stream is between sequences.
    fn settle_answer(&mut self) {
        if !self.scanner.at_boundary() || self.incoming.is_some() {
            return;
        }
        let Some(row) = self.answer_due.take() else {
            return;
        };
        if self.mirror.alternate_screen() {
            // The answer is about the shell's own screen, which is not the
            // one shown any more. Ask again when it is back.
            self.ask_due = true;
            return;
        }
        self.holding = false;
        // The answer is for the moment of the question; the shell may have
        // written since. Move the mirror by the difference in rows. The
        // column is left alone: a shell redraws its line from the left edge,
        // which puts the column right by itself, and counts rows relatively.
        let (now_row, now_col) = self.mirror.cursor();
        let rows = self.mirror.size().0;
        let down = i32::from(row) - i32::from(self.asked_at.0);
        let shift = match down {
            d if d < 0 => format!("\x1b[{}S", -d),
            d if d > 0 => format!("\x1b[{d}T"),
            _ => String::new(),
        };
        let target_row = (i32::from(now_row) + down).clamp(0, i32::from(rows) - 1);
        self.mirror
            .process(format!("{shift}\x1b[{};{}H", target_row + 1, now_col + 1).as_bytes());
    }

    /// Whether the popup the adapter asked for is off the screen and its
    /// request has not been sent again for where the line is now.
    pub fn replay_pending(&self) -> bool {
        self.wanted.is_some()
            && self.handed.is_none()
            && self.incoming.is_none()
            && !self.holding
            && self.scanner.at_boundary()
            && !self.mirror.alternate_screen()
            && self.replayed_at != Some((self.mirror.cursor(), self.mirror.size()))
    }

    /// The request to send the engine again, with the cursor and the size to
    /// send it for. Call when the shell has been quiet for a moment: a frame
    /// goes when the line moves, and the shell may be in the middle of moving
    /// it. Nothing is returned twice for the same place.
    pub fn replay_wanted(&mut self) -> Option<(Replay, Place)> {
        if !self.replay_pending() {
            return None;
        }
        let replay = self.wanted.clone()?;
        let (cursor, size) = (self.mirror.cursor(), self.mirror.size());
        self.replayed_at = Some((cursor, size));
        // The request is about the line only while the screen shows its
        // text. Otherwise the line has changed and the adapter will say so.
        if !self
            .mirror
            .text_before_cursor()
            .as_bytes()
            .ends_with(&replay.prefix)
        {
            self.outcome = "the screen no longer shows what the request was for";
            return None;
        }
        let column = (i32::from(cursor.1) + self.column_lead).clamp(0, i32::from(size.1) - 1);
        let cursor = (cursor.0, u16::try_from(column).unwrap_or(cursor.1));
        Some((replay, (cursor, size)))
    }

    /// The engine answered the request `replay_wanted` returned. Returns
    /// bytes for the terminal.
    pub fn on_replayed(&mut self, frame: EngineFrame) -> Vec<u8> {
        let mut out = Vec::new();
        self.take_frame(frame, None, &mut out);
        out.extend(self.redraw());
        out
    }

    /// Removes the popup and draws it again if it still belongs. A popup is
    /// only up where the shell's stream is between sequences, so this writes
    /// nothing inside one.
    fn redraw(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        let erased = self.erase(&mut out);
        let drawn = self.draw(&mut out);
        synchronized(out, erased || drawn)
    }

    fn erase(&mut self, out: &mut Vec<u8>) -> bool {
        let Some(rows) = self.shown.take() else {
            return false;
        };
        self.mirror.repaint(rows, out);
        self.mirror.restore_state(out);
        true
    }

    fn draw(&mut self, out: &mut Vec<u8>) -> bool {
        let Some(frame) = &self.handed else {
            self.outcome = "no frame to show";
            return false;
        };
        if self.holding {
            self.outcome = "waiting for the terminal's cursor";
            return false;
        }
        if !self.scanner.at_boundary() || self.incoming.is_some() {
            self.outcome = "the shell is inside a sequence";
            return false;
        }
        if self.mirror.alternate_screen()
            || self.mirror.cursor().0 != frame.cursor_row
            || self.mirror.size() != frame.size
        {
            // The line is no longer where the frame was placed for.
            self.handed = None;
            self.outcome = "the frame no longer fits the screen";
            return false;
        }
        out.extend(&frame.bytes);
        self.shown = Some(frame.rows);
        if let Some(column) = frame.rendered_for {
            self.column_lead = i32::from(column) - i32::from(self.mirror.cursor().1);
        }
        self.mirror.restore_state(out);
        self.outcome = "drawn";
        true
    }
}

fn synchronized(mut out: Vec<u8>, wrap: bool) -> Vec<u8> {
    if !wrap {
        return out;
    }
    let mut wrapped = Vec::with_capacity(out.len() + SYNC_BEGIN.len() + SYNC_END.len());
    wrapped.extend(SYNC_BEGIN);
    wrapped.append(&mut out);
    wrapped.extend(SYNC_END);
    wrapped
}

#[cfg(test)]
mod tests {
    use super::super::stream;
    use super::*;

    const KEY: &[u8] = b"k3y";

    fn report(payload: &[u8]) -> Vec<u8> {
        stream::report(KEY, payload)
    }

    /// What the adapter writes to hand over a frame the engine rendered.
    fn handed(row: u16, height: u16, scrolled: u16, popup: &str) -> Vec<u8> {
        frame(row, height, scrolled, popup, "")
    }

    /// The same with the request behind the frame, for the text `prefix`.
    fn requested(prefix: &str, row: u16) -> Vec<u8> {
        let popup = format!("\x1b[{};4H[git]\x1b[1;1H", row + 2);
        frame(
            row + 1,
            1,
            0,
            &popup,
            &format!("\x1f/run/zacrs.sock\x1f77\x1f{prefix}"),
        )
    }

    fn frame(row: u16, height: u16, scrolled: u16, popup: &str, request: &str) -> Vec<u8> {
        let begin = format!("frame-begin;{row};{height};{scrolled}{request}");
        let mut bytes = report(begin.as_bytes());
        bytes.extend(popup.as_bytes());
        bytes.extend(report(b"frame-end"));
        bytes
    }

    fn engine_frame(row: u16, cursor_row: u16, bytes: &[u8]) -> EngineFrame {
        EngineFrame {
            row,
            height: 1,
            cursor_row,
            bytes: bytes.to_vec(),
        }
    }

    /// A one-row popup `[git]` under a prompt on `row`, as the engine draws
    /// it: placed absolutely, the cursor left anywhere.
    fn git_under(row: u16) -> Vec<u8> {
        handed(row + 1, 1, 0, &format!("\x1b[{};4H[git]\x1b[1;1H", row + 2))
    }

    /// A proxy between a shell and a terminal, both played by the test.
    struct Session {
        overlay: Overlay,
        terminal: vt100::Parser,
        /// What the proxy has written for the shell to read.
        to_shell: Vec<u8>,
    }

    impl Session {
        fn new(rows: u16, cols: u16) -> Self {
            Self {
                overlay: Overlay::new(rows, cols, KEY),
                terminal: vt100::Parser::new(non_zero(rows), non_zero(cols), 0),
                to_shell: Vec::new(),
            }
        }

        fn shell_writes(&mut self, bytes: &[u8]) {
            let out = self.overlay.on_output(bytes);
            self.terminal.process(&out.terminal);
            self.to_shell.extend(out.shell);
        }

        fn terminal_sends(&mut self, bytes: &[u8]) {
            let out = self.overlay.on_input(bytes);
            self.terminal.process(&out.terminal);
            self.to_shell.extend(out.shell);
        }

        fn screen(&self) -> String {
            self.terminal.screen().contents()
        }

        /// The terminal shows what the shell drew and nothing else, and its
        /// cursor is where the shell left it.
        fn assert_terminal_is_the_mirror(&self) {
            assert_eq!(self.screen(), self.overlay.mirror().contents());
            assert_eq!(
                self.terminal.screen().cursor_position(),
                self.overlay.mirror().cursor()
            );
        }
    }

    #[test]
    fn the_adapter_is_told_the_cursor_without_asking_the_terminal() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"one\r\nP> gi");
        let out = s.overlay.on_output(&report(b"cursor?"));
        assert_eq!(out.shell, b"\x1b[2;6R");
        assert!(out.terminal.is_empty(), "{:?}", out.terminal);
    }

    #[test]
    fn a_frame_is_shown_and_stays_out_of_the_mirror() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&handed(1, 2, 0, "\x1b[2;4H[git]\x1b[3;4H[gist]\x1b[1;5H"));
        assert_eq!(s.screen(), "P> g\n   [git]\n   [gist]");
        assert_eq!(s.overlay.mirror().contents(), "P> g");
        // The shell draws the key after the adapter handed the frame.
        s.shell_writes(b"i");
        assert_eq!(s.screen(), "P> gi\n   [git]\n   [gist]");
        assert_eq!(s.terminal.screen().cursor_position(), (0, 5));
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> gi");
    }

    #[test]
    fn what_the_popup_covered_comes_back() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\x1b[2;1Hold \x1b[31mred\x1b[m text\x1b[3;1Hmore\x1b[1;1HP> gi");
        s.shell_writes(&git_under(0));
        assert_eq!(s.screen(), "P> gi\nold[git]text\nmore");
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> gi\nold red text\nmore");
        let red = s.terminal.screen().cell(1, 4).unwrap().fgcolor();
        assert_eq!(red, vt100::Color::Idx(1));
    }

    #[test]
    fn a_wide_character_at_the_edge_comes_back_whole() {
        let mut s = Session::new(4, 10);
        // The last two columns of the second row hold one wide character.
        s.shell_writes("\x1b[2;1H12345678日\x1b[1;1HP> g".as_bytes());
        s.shell_writes(&git_under(0));
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> g\n12345678日");
    }

    #[test]
    fn output_of_the_shell_is_never_drawn_over_the_popup() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> gi");
        s.shell_writes(&git_under(0));
        // A completion list from the shell itself, below the line.
        s.shell_writes(b"\r\n\x1b[Jgit  gist\x1b[A\x1b[6G");
        assert_eq!(s.overlay.mirror().contents(), "P> gi\ngit  gist");
        // The popup is over it on the terminal, and removing it shows the list.
        assert_eq!(s.screen(), "P> gi\ngit[git]t");
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
    }

    #[test]
    fn a_frame_that_scrolled_moves_the_mirror_once() {
        let mut s = Session::new(4, 30);
        s.shell_writes(b"one\r\ntwo\r\nthree\r\nP> g");
        s.shell_writes(&handed(
            2,
            2,
            2,
            "\x1b[2S\x1b[3;4H[git]\x1b[4;4H[gist]\x1b[2;5H",
        ));
        assert_eq!(s.screen(), "three\nP> g\n   [git]\n   [gist]");
        assert_eq!(s.overlay.mirror().contents(), "three\nP> g");
        // Drawing it again does not scroll again.
        s.shell_writes(b"i");
        assert_eq!(s.screen(), "three\nP> gi\n   [git]\n   [gist]");
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
    }

    #[test]
    fn a_key_drawn_in_the_same_read_as_a_frame_that_scrolled_is_on_the_line() {
        let mut s = Session::new(4, 30);
        s.shell_writes(b"one\r\ntwo\r\nthree\r\nP> g");
        let mut read = handed(2, 2, 2, "\x1b[2S\x1b[3;4H[git]\x1b[4;4H[gist]\x1b[2;5H");
        // The read ends inside a sequence, so the popup is not drawn in it.
        read.extend(b"i\x1b[");
        s.shell_writes(&read);
        s.shell_writes(b"m");
        assert_eq!(s.screen(), "three\nP> gi\n   [git]\n   [gist]");
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "three\nP> gi");
    }

    #[test]
    fn nothing_is_written_inside_a_sequence_the_shell_has_not_finished() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> gi");
        s.shell_writes(&git_under(0));
        let out = s.overlay.on_output(b"\x1b[3").terminal;
        assert!(s.overlay.popup().is_none());
        assert!(
            out.ends_with(b"\x1b[?2026l\x1b[3"),
            "{:?}",
            String::from_utf8_lossy(&out)
        );
        s.terminal.process(&out);
        s.shell_writes(b"1mt");
        assert_eq!(s.screen(), "P> git\n   [git]");
        assert_eq!(
            s.terminal.screen().cell(0, 5).unwrap().fgcolor(),
            vt100::Color::Idx(1)
        );
    }

    #[test]
    fn nothing_is_drawn_on_the_alternate_screen() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> gi");
        s.shell_writes(&git_under(0));
        s.shell_writes(b"\x1b[?1049h\x1b[Hgi");
        assert!(s.overlay.popup().is_none());
        assert_eq!(s.screen(), "gi");
    }

    #[test]
    fn a_frame_goes_when_the_line_moves_or_the_terminal_changes() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&git_under(1));
        assert!(s.overlay.popup().is_some());
        // The screen is cleared: the line is on another row now.
        s.shell_writes(b"\x1b[H\x1b[2JP> g");
        assert!(s.overlay.popup().is_none());
        assert_eq!(s.screen(), "P> g");
        s.shell_writes(&git_under(0));
        assert!(s.overlay.popup().is_some());
        let query = s.overlay.on_resize(8, 20);
        assert_eq!(query, CURSOR_QUERY);
        s.terminal_sends(b"\x1b[1;5R");
        assert!(s.overlay.popup().is_none());
    }

    #[test]
    fn a_frame_too_long_or_without_its_end_is_not_kept() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&report(b"frame-begin;1;1;0"));
        let chunk = vec![b'x'; 64 * 1024];
        for _ in 0..=MAX_FRAME / chunk.len() {
            s.shell_writes(&chunk);
        }
        assert!(s.overlay.incoming.as_ref().unwrap().bytes.is_none());
        s.shell_writes(&report(b"frame-end"));
        assert!(s.overlay.popup().is_none());
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> g");
    }

    #[test]
    fn a_report_without_the_key_is_not_the_adapters() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        // A recording of another session, shown with `cat`.
        s.shell_writes(&stream::report(b"other", b"frame-begin;1;1;0"));
        s.shell_writes(b"\r\nnext");
        assert_eq!(s.overlay.mirror().contents(), "P> g\nnext");
        let out = s.overlay.on_output(&stream::report(b"other", b"cursor?"));
        assert!(out.shell.is_empty());
    }

    #[test]
    fn the_request_behind_a_frame_is_sent_again_where_the_line_has_moved() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&requested("g", 1));
        // The frame is up: nothing to ask.
        assert!(!s.overlay.replay_pending());
        // A widget clears the screen without telling the adapter.
        s.shell_writes(b"\x1b[H\x1b[2JP> g");
        assert!(s.overlay.popup().is_none());
        let (replay, (cursor, size)) = s.overlay.replay_wanted().expect("a request to send");
        assert_eq!(replay.socket, PathBuf::from("/run/zacrs.sock"));
        assert_eq!(replay.popup_key, "77");
        assert_eq!(replay.prefix, b"g");
        assert_eq!((cursor, size), ((0, 4), (8, 30)));
        // The same place is not asked about twice, answered or not.
        assert!(s.overlay.replay_wanted().is_none());
        let out = s
            .overlay
            .on_replayed(engine_frame(1, 0, b"\x1b[2;4H[git]\x1b[1;5H"));
        s.terminal.process(&out);
        assert_eq!(s.screen(), "P> g\n   [git]");
        assert_eq!(s.overlay.mirror().contents(), "P> g");
        assert_eq!(s.terminal.screen().cursor_position(), (0, 4));
        assert!(!s.overlay.replay_pending());
    }

    #[test]
    fn a_request_sent_again_is_for_the_column_the_adapter_asked_for() {
        let mut s = Session::new(8, 30);
        // The adapter asks before the shell has drawn the key.
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&requested("gi", 1));
        s.shell_writes(b"i");
        for _ in 0..2 {
            s.shell_writes(b"\x1b[H\x1b[2JP> gi");
            let (_, (cursor, _)) = s.overlay.replay_wanted().expect("a request to send");
            assert_eq!(cursor, (0, 4), "one column before the cursor, as at first");
            let frame = engine_frame(1, 0, b"\x1b[2;4H[git]\x1b[1;5H");
            let out = s.overlay.on_replayed(frame);
            s.terminal.process(&out);
            assert_eq!(s.terminal.screen().cursor_position(), (0, 5));
            // Moved again, it is asked again the same way.
            s.shell_writes(b"\x1b[H\x1b[2J\r\nP> gi");
            let (_, (cursor, _)) = s.overlay.replay_wanted().expect("a request to send");
            assert_eq!(cursor, (1, 4));
            let out = s.overlay.on_replayed(engine_frame(2, 1, b""));
            s.terminal.process(&out);
        }
    }

    #[test]
    fn a_request_is_sent_again_for_a_line_the_terminal_wrapped() {
        let mut s = Session::new(8, 10);
        s.shell_writes(b"\r\nP> ls a-long-na");
        s.shell_writes(&requested("a-long-na", 2));
        s.shell_writes(b"\x1b[H\x1b[2JP> ls a-long-na");
        assert_eq!(s.overlay.mirror().cursor(), (1, 5));
        assert!(s.overlay.replay_wanted().is_some());
    }

    #[test]
    fn a_request_is_not_sent_again_for_a_line_that_has_changed_or_gone() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&requested("g", 1));
        // The line is drawn elsewhere with other text.
        s.shell_writes(b"\x1b[H\x1b[2JP> ls");
        assert!(s.overlay.replay_wanted().is_none());
        // The adapter takes the popup away: the request goes with it.
        s.shell_writes(b"\x1b[H\x1b[2JP> g");
        assert!(s.overlay.replay_pending());
        s.shell_writes(&report(b"clear"));
        assert!(!s.overlay.replay_pending());
        // A frame handed without a request leaves nothing to send again.
        s.shell_writes(&requested("g", 0));
        s.shell_writes(&git_under(0));
        s.shell_writes(b"\x1b[H\x1b[2J\r\nP> g");
        assert!(!s.overlay.replay_pending());
    }

    #[test]
    fn a_resize_asks_the_terminal_before_the_request_is_sent_again() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\n\r\nP> g");
        s.shell_writes(&requested("g", 2));
        // The terminal moved its content up by one row; the mirror did not.
        assert_eq!(s.overlay.on_resize(6, 20), CURSOR_QUERY);
        assert!(s.overlay.popup().is_none());
        s.shell_writes(b"\r\x1b[JP> g");
        assert!(!s.overlay.replay_pending(), "the cursor is not known yet");
        s.terminal_sends(b"\x1b[2;5R");
        assert_eq!(s.overlay.mirror().cursor(), (1, 4));
        let (_, (cursor, size)) = s.overlay.replay_wanted().expect("a request to send");
        assert_eq!((cursor, size), ((1, 4), (6, 20)));
        assert!(s.to_shell.is_empty(), "the answer is not for the shell");
    }

    #[test]
    fn a_resize_to_the_same_size_keeps_the_popup_and_asks_where_the_line_is() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&git_under(0));
        assert_eq!(s.overlay.on_resize(8, 30), CURSOR_QUERY);
        // The shell redraws nothing, and the popup is still known to be up.
        assert!(s.overlay.popup().is_some());
        s.terminal_sends(b"\x1b[1;5R");
        assert_eq!(s.screen(), "P> g\n   [git]");
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> g");
    }

    #[test]
    fn a_line_that_moved_while_the_size_came_back_is_found_again() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&requested("g", 0));
        // The terminal has the line one row lower than the mirror.
        s.terminal.process(b"\x1b[2J\x1b[2;1HP> g");
        s.overlay.on_resize(8, 30);
        s.terminal_sends(b"\x1b[2;5R");
        assert_eq!(s.overlay.mirror().cursor(), (1, 4));
        // The frame was for the row above: it is asked for again.
        assert!(s.overlay.popup().is_none());
        let (_, (cursor, _)) = s.overlay.replay_wanted().expect("a request to send");
        assert_eq!(cursor, (1, 4));
    }

    #[test]
    fn the_terminal_is_asked_when_the_shells_own_screen_is_back() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"one\r\nP> vim\r\n");
        let out = s.overlay.on_output(b"\x1b[?1049h\x1b[H~");
        assert!(!out.terminal.ends_with(CURSOR_QUERY));
        let out = s.overlay.on_output(b"\x1b[?1049l");
        assert!(out.terminal.ends_with(CURSOR_QUERY), "{:?}", out.terminal);
        // The terminal has the line a row lower than the mirror.
        s.shell_writes(b"P> g");
        s.shell_writes(&git_under(2));
        assert!(s.overlay.popup().is_none(), "no popup before the answer");
        s.terminal_sends(b"\x1b[4;1R");
        assert_eq!(s.overlay.mirror().cursor(), (3, 4));
    }

    #[test]
    fn an_answer_that_comes_on_the_alternate_screen_is_asked_for_again() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"one\r\nP> ");
        assert_eq!(s.overlay.on_resize(8, 20), CURSOR_QUERY);
        s.shell_writes(b"\x1b[?1049h\x1b[5;1H");
        s.terminal_sends(b"\x1b[2;4R");
        // Nothing of the program's screen is moved.
        assert_eq!(s.overlay.mirror().cursor(), (4, 0));
        let out = s.overlay.on_output(b"\x1b[?1049l");
        assert!(out.terminal.ends_with(CURSOR_QUERY), "{:?}", out.terminal);
        assert_eq!(s.overlay.mirror().cursor(), (1, 3));
    }

    #[test]
    fn a_frame_cut_by_a_resize_is_dropped_whole_and_asked_for_again() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        let frame = requested("g", 0);
        let (first, second) = frame.split_at(frame.len() - 30);
        s.shell_writes(first);
        s.overlay.on_resize(8, 20);
        s.shell_writes(second);
        // Nothing of the frame is taken for the shell's own output.
        assert_eq!(s.overlay.mirror().contents(), "P> g");
        assert!(s.overlay.popup().is_none());
        s.terminal_sends(b"\x1b[1;5R");
        assert!(s.overlay.replay_wanted().is_some());
    }

    #[test]
    fn the_terminal_is_not_asked_inside_a_sequence_or_on_the_alternate_screen() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> \x1b[3");
        assert!(s.overlay.on_resize(8, 20).is_empty());
        let out = s.overlay.on_output(b"1mg");
        assert!(out.terminal.ends_with(CURSOR_QUERY), "{:?}", out.terminal);
        s.terminal_sends(b"\x1b[1;5R");

        s.shell_writes(b"\x1b[?1049h");
        assert!(s.overlay.on_resize(8, 30).is_empty());
        // A program's own question is answered to the program.
        s.terminal_sends(b"\x1b[3;4R");
        assert_eq!(s.to_shell, b"\x1b[3;4R");
        let out = s.overlay.on_output(b"\x1b[?1049l");
        assert!(out.terminal.ends_with(CURSOR_QUERY), "{:?}", out.terminal);
    }

    #[test]
    fn the_terminals_answer_is_kept_from_the_shell_and_keys_are_not() {
        let mut s = Session::new(8, 30);
        s.overlay.ask_cursor();
        // Cut in two by the read, with keys on both sides.
        s.terminal_sends(b"ab\x1b[3;");
        assert_eq!(s.to_shell, b"ab");
        assert!(s.overlay.input_held());
        s.terminal_sends(b"1Rcd");
        assert_eq!(s.to_shell, b"abcd");
        assert_eq!(s.overlay.mirror().cursor(), (2, 0));
        // With nothing asked, the same bytes are a key.
        s.terminal_sends(b"\x1b[1;2R");
        assert_eq!(s.to_shell, b"abcd\x1b[1;2R");
    }

    #[test]
    fn a_key_that_starts_like_an_answer_is_passed_on_when_nothing_follows() {
        let mut s = Session::new(8, 30);
        s.overlay.ask_cursor();
        s.terminal_sends(b"\x1b");
        assert!(s.to_shell.is_empty());
        assert_eq!(s.overlay.release_input(), b"\x1b");
        // An arrow key is not held at all.
        s.terminal_sends(b"\x1b[A");
        assert_eq!(s.to_shell, b"\x1b[A");
    }

    #[test]
    fn only_the_answer_to_the_last_question_moves_the_mirror() {
        let mut s = Session::new(8, 30);
        s.overlay.ask_cursor();
        s.overlay.on_resize(8, 20);
        s.terminal_sends(b"\x1b[5;1R");
        assert_eq!(s.overlay.mirror().cursor(), (0, 0));
        assert!(s.overlay.awaiting_cursor());
        s.terminal_sends(b"\x1b[3;1R");
        assert_eq!(s.overlay.mirror().cursor(), (2, 0));
        assert!(!s.overlay.awaiting_cursor());
        assert!(s.to_shell.is_empty());
    }

    #[test]
    fn a_terminal_that_does_not_answer_is_not_waited_for_forever() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.overlay.ask_cursor();
        s.shell_writes(&git_under(0));
        assert!(s.overlay.popup().is_none(), "no popup before the answer");
        let out = s.overlay.on_cursor_timeout();
        s.terminal.process(&out);
        assert_eq!(s.screen(), "P> g\n   [git]");
        // A late answer is still not a key.
        s.terminal_sends(b"\x1b[1;5R");
        assert!(s.to_shell.is_empty());
        s.overlay.forget_questions();
        s.terminal_sends(b"\x1b[1;5R");
        assert_eq!(s.to_shell, b"\x1b[1;5R");
    }

    #[test]
    fn the_popup_is_under_the_prompt_in_a_terminal_that_was_not_empty() {
        let mut s = Session::new(10, 30);
        // What was on the screen before the proxy started; the mirror has
        // not seen it.
        s.terminal.process(b"old 1\r\nold 2\r\nold 3\r\n");
        assert_eq!(s.overlay.ask_cursor(), CURSOR_QUERY);
        s.shell_writes(b"P> g");
        s.terminal_sends(b"\x1b[4;1R");
        // The adapter is told the row the terminal has the line on.
        let out = s.overlay.on_output(&report(b"cursor?"));
        assert_eq!(out.shell, b"\x1b[4;5R");
        s.shell_writes(&git_under(3));
        assert_eq!(s.screen(), "old 1\nold 2\nold 3\nP> g\n   [git]");
        assert_eq!(s.terminal.screen().cursor_position(), (3, 4));
        s.shell_writes(&report(b"clear"));
        assert_eq!(s.screen(), "old 1\nold 2\nold 3\nP> g");
    }

    #[test]
    fn an_answer_is_found_among_keys_and_keys_that_look_alike_are_not_one() {
        let (range, position) = find_cursor_report(b"ab\x1b[12;34Rcd").unwrap();
        assert_eq!((range, position), (2..10, (11, 33)));
        for input in [
            &b"\x1b[A"[..],
            b"\x1b[1;5A",
            b"\x1b[12R",
            b"plain",
            b"\x1b[0;0R",
            b"\x1b[1;2",
        ] {
            assert!(find_cursor_report(input).is_none(), "{input:?}");
        }
        let (range, position) = find_cursor_report(b"\x1b[1;5A\x1b[3;4R").unwrap();
        assert_eq!((range, position), (6..12, (2, 3)));
    }

    #[test]
    fn the_terminal_ends_up_the_same_however_the_output_is_cut() {
        let mut stream = b"one\r\ntwo \x1b[32mgreen\x1b[m\r\nP> ".to_vec();
        for key in ["g", "i", "t"] {
            stream.extend(report(b"cursor?"));
            stream.extend(requested("g", 2));
            stream.extend(key.as_bytes());
        }
        stream.extend("\r\n\x1b[J日本語 list\x1b[A\x1b[7G".as_bytes());
        stream.extend(report(b"clear"));
        stream.extend(b"\r\n\x1b[Jdone\r\n");
        let mut whole = Session::new(6, 24);
        whole.shell_writes(&stream);
        whole.assert_terminal_is_the_mirror();
        for size in [1, 2, 3, 5, 7] {
            let mut s = Session::new(6, 24);
            for chunk in stream.chunks(size) {
                s.shell_writes(chunk);
            }
            s.assert_terminal_is_the_mirror();
            assert_eq!(s.screen(), whole.screen(), "chunks of {size}");
            assert_eq!(s.to_shell, whole.to_shell, "chunks of {size}");
        }
    }
}
