//! The popup as an overlay on a terminal the proxy only forwards to.
//!
//! The proxy keeps a model of the screen (the mirror) that is fed every byte
//! the shell writes. The popup is written to the real terminal only, never to
//! the mirror, so the mirror always holds what is underneath. Removing the
//! popup is repainting those cells from the mirror.
//!
//! The adapter has the engine render the popup, which comes between two
//! reports ([`Handover`]), and passes it on to the proxy. Each read from the
//! shell becomes one write to the terminal: the popup removed, the shell's
//! bytes, the popup drawn again if the line is still where the frame was
//! placed for. The proxy writes bytes of its own only where the shell's
//! stream is between sequences.
//!
//! What waits for time keeps its own deadline here. Every event comes with
//! the time it happened at; the proxy wakes at [`Overlay::next_deadline`] and
//! calls [`Overlay::on_tick`].

use super::stream::{MAX_REPORT, Scanner, Segment, US, report};
use crate::protocol::is_plain_word;
use std::collections::VecDeque;
use std::ffi::OsStr;
use std::num::NonZeroU16;
use std::ops::Range;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const SYNC_BEGIN: &[u8] = b"\x1b[?2026h";
const SYNC_END: &[u8] = b"\x1b[?2026l";
/// Asks the terminal where the cursor is.
const CURSOR_QUERY: &[u8] = b"\x1b[6n";
/// A frame longer than this is not kept.
pub const MAX_FRAME: usize = 2 * 1024 * 1024;
/// How long the terminal has to say where its cursor is.
const CURSOR_REPLY_TIMEOUT: Duration = Duration::from_millis(300);
/// How long after that an answer is still taken for one and not for a key.
const CURSOR_REPLY_LATE: Duration = Duration::from_secs(3);
/// How long the start of what may be the terminal's answer is kept from the
/// shell while the rest has not come.
const INPUT_HELD: Duration = Duration::from_millis(20);
/// How long after a popup was drawn or removed a resize may still be heard
/// of that the terminal had seen before.
const RESIZE_LATE: Duration = Duration::from_millis(250);
/// How long a frame may be on its way. The adapter writes it at once, so a
/// frame whose end mark has not come by then never will: the adapter was cut
/// off while writing it. What the shell wrote since is held until then.
const FRAME_LATE: Duration = Duration::from_secs(1);
/// How long the shell has to be quiet before a request is sent again for a
/// popup that went when its line moved, or the engine's answer to one kept
/// until then is drawn.
const REPLAY_QUIET: Duration = Duration::from_millis(30);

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

/// What came due by a time.
#[derive(Default, Debug)]
pub struct Tick {
    pub output: Output,
    /// A request for the popup again, for the loop to send: what to ask
    /// with, and the cursor and size to ask for. The loop passes whether its
    /// exchange is still going to every tick and deadline, and a frame it
    /// brings to [`Overlay::on_replayed`].
    pub request: Option<(Replay, Place)>,
    /// What happened, for the debug log.
    pub events: Vec<&'static str>,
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

/// An answer from the terminal about where its cursor is, for the debug log.
pub struct Answer {
    row: u16,
    /// The mirror's cursor when the terminal was asked.
    asked_at: (u16, u16),
    taken: bool,
}

impl std::fmt::Display for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the terminal's cursor is on row {}, asked with the mirror's at {:?}, {}",
            self.row,
            self.asked_at,
            if self.taken { "taken" } else { "not wanted" }
        )
    }
}

/// A frame the adapter has started to hand over.
struct Incoming {
    row: u16,
    height: u16,
    scrolled: u16,
    /// False once the frame is not to be shown: the terminal changed size
    /// under it. It is still read to its end mark.
    fits: bool,
    /// What came since the start mark. Without an end mark, it was the
    /// shell's output after all.
    bytes: Vec<u8>,
    request: Option<Replay>,
    /// When the start mark came.
    since: Instant,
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
        let mut fields = payload.splitn(3, |&byte| byte == US);
        let socket = fields.next().filter(|socket| !socket.is_empty())?;
        let popup_key = std::str::from_utf8(fields.next()?).ok()?;
        let prefix = fields.next()?;
        if !is_plain_word(popup_key) {
            return None;
        }
        Some(Self {
            socket: PathBuf::from(OsStr::from_bytes(socket)),
            popup_key: popup_key.to_string(),
            prefix: prefix.to_vec(),
        })
    }

    /// What [`Replay::parse`] reads. `None` for a request a report cannot
    /// carry, as one ends at a control character; the popup then comes back
    /// with the next key instead.
    fn to_report(&self) -> Option<Vec<u8>> {
        let socket = self.socket.as_os_str().as_bytes();
        let carried = |text: &[u8]| {
            std::str::from_utf8(text).is_ok_and(|text| !text.chars().any(char::is_control))
        };
        if socket.is_empty()
            || !carried(socket)
            || !carried(&self.prefix)
            || !is_plain_word(&self.popup_key)
        {
            return None;
        }
        let mut payload = socket.to_vec();
        for field in [self.popup_key.as_bytes(), &self.prefix] {
            payload.push(US);
            payload.extend_from_slice(field);
        }
        Some(payload)
    }
}

/// How the engine hands a frame over to the proxy a shell runs under: between
/// a `frame-begin` and a `frame-end` report with the proxy's key, which the
/// adapter passes on as they are. See "How the adapter is heard" in
/// `docs/proxy.md`.
pub struct Handover {
    /// The proxy's key.
    pub key: String,
    /// How to ask the engine for the popup again, if it can.
    pub replay: Option<Replay>,
}

impl Handover {
    /// `frame` as the proxy takes it, rendered for the cursor on `asked_row`
    /// in a terminal of `(rows, cols)`.
    pub fn frame(&self, frame: EngineFrame, asked_row: u16, (rows, cols): (u16, u16)) -> Vec<u8> {
        // The engine scrolled the screen by as many rows as it moved the
        // cursor up.
        let scrolled = asked_row.saturating_sub(frame.cursor_row);
        let mut begin = format!(
            "frame-begin;{};{};{scrolled};{rows};{cols}",
            frame.row, frame.height
        )
        .into_bytes();
        // A start mark too long for the proxy would be dropped, and the
        // frame taken for the shell's output. The request is what can go.
        if let Some(request) = self.replay.as_ref().and_then(Replay::to_report)
            && begin.len() + 1 + request.len() <= MAX_REPORT
        {
            begin.push(US);
            begin.extend(request);
        }
        let mut bytes = report(self.key.as_bytes(), &begin);
        bytes.extend(frame.bytes);
        bytes.extend(report(self.key.as_bytes(), b"frame-end"));
        bytes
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
        // A terminal that loses rows keeps the line the cursor is on and
        // lets the top go.
        let below = (self.cursor().0 + 1).saturating_sub(rows);
        if below > 0 && !self.alternate_screen() {
            self.process(format!("\x1b[{below}S\x1b[{below}A").as_bytes());
        }
        self.parser.set_size(non_zero(rows), non_zero(cols));
    }

    /// Bytes that make the terminal show what the mirror holds, whatever it
    /// showed before.
    fn repaint_all(&self, out: &mut Vec<u8>) {
        out.extend(b"\x1b[m\x1b[H\x1b[2J");
        let count = self.size().0;
        self.repaint(Rows { first: 0, count }, out);
        self.restore_state(out);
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

/// The request behind the popup the adapter last handed over, and what came
/// of sending it again.
struct Wanted {
    replay: Replay,
    /// Where the request last went, and the engine's frame for there once it
    /// has come and has not been drawn.
    sent: Option<Sent>,
}

/// A place the engine was asked for. It is not asked for again until a
/// request goes for another place or a popup drawn from the answer goes: the
/// answer for the same place and text would be the same.
struct Sent {
    place: Place,
    /// The engine's frame for `place`, kept until the line can take it.
    frame: Option<EngineFrame>,
}

pub struct Overlay {
    mirror: Mirror,
    scanner: Scanner,
    shown: Option<Rows>,
    /// The frame to show while the line stays where it was placed for.
    handed: Option<HandedFrame>,
    incoming: Option<Incoming>,
    /// The request behind the popup the adapter last handed over. It stands
    /// until the adapter asks where the cursor is, hands another over or
    /// takes the popup away, and what came of sending it goes with it.
    wanted: Option<Wanted>,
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
    /// When the terminal was last asked.
    asked_when: Instant,
    /// When each question the terminal still owes an answer to was asked,
    /// oldest first: the terminal answers in order. Each answer is kept from
    /// the shell, until the question is too old to be answered.
    questions: VecDeque<Instant>,
    /// The row the terminal answered, until the shell's stream is between
    /// sequences and the mirror can be moved.
    answer_due: Option<u16>,
    /// The end of the last read from the terminal, where it may be the start
    /// of an answer.
    input_held: Vec<u8>,
    /// When that read came.
    held_since: Instant,
    /// The whole screen is to be drawn again from the mirror as soon as the
    /// shell's stream allows it.
    repaint_due: bool,
    /// How often a popup was drawn or removed. A terminal has its new size
    /// a moment before the proxy hears of it, and what is drawn or removed
    /// in that moment lands on other rows than the mirror's.
    touches: u64,
    /// `touches` when the terminal and the mirror were last known to agree.
    settled_touches: u64,
    /// When a popup was last drawn or removed.
    touched_when: Instant,
    /// When the shell last wrote or the terminal last changed size.
    quiet_since: Instant,
    /// When the event being handled happened, or between events, the last
    /// one.
    now: Instant,
    /// Why the last attempt to draw ended as it did, for the debug log.
    outcome: &'static str,
    /// What the terminal last answered and what was done with it, for the
    /// debug log.
    answered: Option<Answer>,
}

impl Overlay {
    /// `key` is what the adapter's reports carry; see [`Scanner::new`].
    pub fn new(rows: u16, cols: u16, key: &[u8], now: Instant) -> Self {
        Self {
            mirror: Mirror::new(rows, cols),
            scanner: Scanner::new(key),
            shown: None,
            handed: None,
            incoming: None,
            wanted: None,
            column_lead: 0,
            holding: false,
            ask_due: false,
            asked_at: (0, 0),
            asked_when: now,
            questions: VecDeque::new(),
            answer_due: None,
            input_held: Vec::new(),
            held_since: now,
            repaint_due: false,
            touches: 0,
            settled_touches: 0,
            touched_when: now,
            quiet_since: now,
            now,
            outcome: "nothing handed over",
            answered: None,
        }
    }

    /// When something is next due, if anything is: call [`Self::on_tick`]
    /// then. `request_out` is whether the exchange for a request a tick
    /// handed over has yet to end; no other request is due until it has.
    pub fn next_deadline(&self, request_out: bool) -> Option<Instant> {
        [
            self.awaiting_cursor()
                .then(|| self.asked_when + CURSOR_REPLY_TIMEOUT),
            self.questions
                .front()
                .map(|&asked| asked + CURSOR_REPLY_TIMEOUT + CURSOR_REPLY_LATE),
            (!self.input_held.is_empty()).then(|| self.held_since + INPUT_HELD),
            self.incoming
                .as_ref()
                .map(|incoming| incoming.since + FRAME_LATE),
            self.replay_due(request_out),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// Does what has come due by `now`. `request_out` is as for
    /// [`Self::next_deadline`].
    pub fn on_tick(&mut self, now: Instant, request_out: bool) -> Tick {
        self.now = now;
        let mut tick = Tick::default();
        self.forget_old_questions();
        if self.awaiting_cursor() && now >= self.asked_when + CURSOR_REPLY_TIMEOUT {
            // The terminal has not answered in time: go on with the mirror
            // as it is. A late answer is still kept from the shell.
            self.stop_holding();
            tick.output.terminal.extend(self.redraw());
            tick.events.push("no answer from the terminal");
        }
        if !self.input_held.is_empty() && now >= self.held_since + INPUT_HELD {
            // Nothing more came: what was kept is keys for the shell.
            tick.output.shell.append(&mut self.input_held);
        }
        if self
            .incoming
            .as_ref()
            .is_some_and(|incoming| now >= incoming.since + FRAME_LATE)
        {
            // The adapter was cut off while writing the frame. A popup is
            // not drawn while a frame is open, but one may be left from
            // before it.
            self.erase(&mut tick.output.terminal);
            self.give_up_frame(&mut tick.output.terminal);
            // A resize while the frame was open left the whole screen to be
            // drawn again, and no more of the shell's output may come.
            self.repaint_if_due(&mut tick.output.terminal);
            tick.events.push("gave up a frame without its end");
        }
        if self.replay_due(request_out).is_some_and(|due| now >= due)
            && let Some(wanted) = self.wanted.take()
        {
            self.wanted = Some(self.replay(wanted, &mut tick));
        }
        tick
    }

    /// The terminal will not answer questions this old any more. Past that,
    /// what looks like an answer to one is a key.
    fn forget_old_questions(&mut self) {
        let window = CURSOR_REPLY_TIMEOUT + CURSOR_REPLY_LATE;
        while self
            .questions
            .front()
            .is_some_and(|&asked| self.now >= asked + window)
        {
            self.questions.pop_front();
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
    pub fn take_answered(&mut self) -> Option<Answer> {
        self.answered.take()
    }

    /// Takes bytes the shell wrote and returns what to write where.
    pub fn on_output(&mut self, data: &[u8], now: Instant) -> Output {
        self.now = now;
        self.quiet_since = now;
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
                        match incoming.bytes.is_empty() {
                            true => incoming.bytes = bytes,
                            false => incoming.bytes.extend(bytes),
                        }
                        if incoming.bytes.len() > MAX_FRAME {
                            // Longer than any frame: its end mark was lost.
                            self.give_up_frame(&mut body);
                        }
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
            self.hold();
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
        if self.repaint_if_due(&mut terminal) {
            // The popup comes after the screen it is drawn on.
            terminal.extend(self.redraw());
        }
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
        let (report, request) = match report.iter().position(|&byte| byte == US) {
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
                // The adapter is to hand a frame over for there, or take
                // the popup away: the request behind the one before is not
                // sent again, nor an answer to it drawn, which could scroll
                // the screen from under the frame.
                self.wanted = None;
            }
            "frame-begin" => {
                let mut number = || fields.next().and_then(|field| field.parse::<u16>().ok());
                let (row, height, scrolled) = (number(), number(), number());
                // The shell may not have heard of a resize yet and have had
                // the frame rendered for the size before. Such a frame is
                // not shown; its request is sent again for the size now.
                let fits = (number(), number()) == {
                    let (rows, cols) = self.mirror.size();
                    (Some(rows), Some(cols))
                };
                self.give_up_frame(body);
                self.incoming = match (row, height, scrolled) {
                    (Some(row), Some(height), Some(scrolled)) => Some(Incoming {
                        row,
                        height,
                        scrolled,
                        fits,
                        bytes: Vec::new(),
                        request,
                        since: self.now,
                    }),
                    _ => None,
                };
            }
            "frame-end" => {
                if let Some(incoming) = self.incoming.take() {
                    self.wanted = incoming.request.map(|replay| Wanted { replay, sent: None });
                    // One that is not to be shown leaves its request, which
                    // is sent again.
                    self.handed = None;
                    if incoming.fits {
                        let frame = EngineFrame {
                            row: incoming.row,
                            height: incoming.height,
                            cursor_row: self.mirror.cursor().0.saturating_sub(incoming.scrolled),
                            bytes: incoming.bytes,
                        };
                        let rendered_for = self.mirror.cursor().1;
                        self.take_frame(frame, Some(rendered_for), body);
                    }
                }
            }
            "clear" => {
                self.give_up_frame(body);
                self.handed = None;
                self.wanted = None;
            }
            _ => {}
        }
    }

    /// Ends the frame being handed over, if any, without its end mark: what
    /// came since its start mark goes on to the mirror and to `body` as the
    /// shell's output. The popup it was to replace is not shown again.
    fn give_up_frame(&mut self, body: &mut Vec<u8>) {
        let Some(incoming) = self.incoming.take() else {
            return;
        };
        self.handed = None;
        self.wanted = None;
        self.outcome = "a frame's end mark did not come";
        self.mirror.process(&incoming.bytes);
        body.extend(incoming.bytes);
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

    /// The terminal changed size. Returns bytes for the terminal, because a
    /// terminal moves its content on a resize in ways the mirror does not
    /// follow: a question about where its cursor is now, or, with a popup up
    /// or just drawn or removed, the whole screen drawn again.
    pub fn on_resize(&mut self, rows: u16, cols: u16, now: Instant) -> Vec<u8> {
        self.now = now;
        self.quiet_since = now;
        // No resize was heard of for a while after the last popup was drawn
        // or removed: the terminal had the mirror's size then.
        if now >= self.touched_when + RESIZE_LATE {
            self.settled_touches = self.touches;
        }
        // A signal without a new size (a multiplexer attaching, for one)
        // makes the shell redraw nothing, so a popup that is up stays up.
        // The size may have gone and come back in between, though.
        let resized = (rows, cols) != self.mirror.size();
        if resized {
            // The frame was placed for the old size. The request behind it
            // stands, and is sent again once the shell has redrawn its
            // line. One on its way is read to its end and dropped.
            self.handed = None;
            if let Some(incoming) = &mut self.incoming {
                incoming.fits = false;
            }
            self.mirror.resize(rows, cols);
        }
        if self.shown.is_none() && !self.touched() {
            // Nothing of the proxy's is on the terminal: only where the line
            // is has to be found out.
            return self.ask_cursor(now);
        }
        // The terminal has rearranged its content, and the shell redraws
        // from the prompt down only. A popup drawn or removed since the
        // terminal changed may be anywhere, above the prompt too. So the
        // screen is drawn again from the mirror, which then needs no answer
        // from the terminal about where the line is.
        self.shown = None;
        self.repaint_due = true;
        self.stop_holding();
        let mut out = Vec::new();
        if self.repaint_if_due(&mut out) {
            out.extend(self.redraw());
        }
        out
    }

    /// Whether a popup was drawn or removed since the terminal and the
    /// mirror were last known to agree.
    fn touched(&self) -> bool {
        self.touches != self.settled_touches
    }

    /// A popup was drawn or removed.
    fn touch(&mut self) {
        self.touches += 1;
        self.touched_when = self.now;
    }

    /// Draws the whole screen again from the mirror if that is due and the
    /// shell's stream allows it. Returns whether it did.
    fn repaint_if_due(&mut self, out: &mut Vec<u8>) -> bool {
        let now = self.repaint_due
            && self.scanner.at_boundary()
            && self.incoming.is_none()
            && !self.mirror.alternate_screen();
        if now {
            self.repaint_due = false;
            // The terminal shows the mirror now, so where it had its cursor
            // when asked before no longer matters. An answer still on its
            // way is kept from the shell, and moves nothing.
            self.stop_holding();
            self.settled_touches = self.touches;
            let mut screen = Vec::new();
            self.mirror.repaint_all(&mut screen);
            out.extend(synchronized(screen, true));
        }
        now
    }

    /// Holds the popup back until the terminal has said where its cursor is,
    /// or does not in time. Returns the question for the terminal, or
    /// nothing if it has to wait: it is written once the shell's stream is
    /// between sequences and the shell's own screen is the one shown.
    /// Asked once at the start too: the mirror begins as an empty screen with
    /// the cursor at the top, and the terminal the proxy starts in does not.
    pub fn ask_cursor(&mut self, now: Instant) -> Vec<u8> {
        self.now = now;
        self.hold();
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
            self.asked_when = self.now;
            self.questions.push_back(self.now);
        }
    }

    /// Whether the terminal has been asked and has not answered.
    fn awaiting_cursor(&self) -> bool {
        self.holding && !self.ask_due
    }

    /// Takes bytes the terminal sent and returns what to write where. The
    /// terminal's answers to the proxy's own questions are taken out; the
    /// keys around them go on to the shell in order.
    pub fn on_input(&mut self, data: &[u8], now: Instant) -> Output {
        self.now = now;
        self.forget_old_questions();
        if self.questions.is_empty() && self.input_held.is_empty() {
            return Output {
                terminal: Vec::new(),
                shell: data.to_vec(),
            };
        }
        let mut out = Output::default();
        let mut input = std::mem::take(&mut self.input_held);
        input.extend_from_slice(data);
        let mut rest = &input[..];
        while !self.questions.is_empty()
            && let Some((range, (row, _))) = find_cursor_report(rest)
        {
            out.shell.extend(&rest[..range.start]);
            rest = &rest[range.end..];
            self.questions.pop_front();
            // Only the answer to the last question is about the size the
            // mirror has now, and only while the popup still waits for it.
            let wanted = self.questions.is_empty() && self.holding && !self.ask_due;
            self.answered = Some(Answer {
                row,
                asked_at: self.asked_at,
                taken: wanted,
            });
            if wanted {
                self.answer_due = Some(row);
                self.settle_answer();
                out.terminal = self.redraw();
            }
        }
        // An answer may be cut in two by the read.
        let keep = match self.questions.is_empty() {
            true => rest.len(),
            false => unfinished_report(rest),
        };
        out.shell.extend(&rest[..keep]);
        self.input_held = rest[keep..].to_vec();
        self.held_since = now;
        out
    }

    /// Holds the popup back until the terminal says where its cursor is.
    fn hold(&mut self) {
        self.holding = true;
        self.answer_due = None;
    }

    /// Goes on without the terminal's answer.
    fn stop_holding(&mut self) {
        self.holding = false;
        self.ask_due = false;
        self.answer_due = None;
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

    /// When `wanted` is next due, once the shell is quiet: with the engine's
    /// frame for where the line is kept, to draw it; otherwise to ask for
    /// there, unless that place was asked for last. Nothing is due while a
    /// frame could not be taken, or while `request_out`, however that
    /// request will end: the daemon serves one connection at a time, and
    /// renders a request the proxy has stopped waiting for before the next,
    /// so a second request would only wait behind the first. Whether the
    /// screen shows the request's text is only known once it is time.
    fn replay_due(&self, request_out: bool) -> Option<Instant> {
        if request_out {
            return None;
        }
        let wanted = self.wanted.as_ref()?;
        if !self.can_take_replay() {
            return None;
        }
        let here = self.here();
        if let Some(sent) = &wanted.sent
            && sent.place == here
            && sent.frame.is_none()
        {
            return None;
        }
        let due = self.quiet_since + REPLAY_QUIET;
        // The screen is read only once it is time, not while the shell
        // writes on.
        (due > self.now || self.shows_text_of(&wanted.replay)).then_some(due)
    }

    /// Whether a frame from the engine could be taken for the popup the
    /// adapter asked for, the text aside: the popup is off the screen, the
    /// shell's stream between sequences, no frame being handed over, the
    /// terminal's cursor known, the screen not to be drawn again, and no
    /// program having the whole screen.
    fn can_take_replay(&self) -> bool {
        self.handed.is_none()
            && self.incoming.is_none()
            && !self.holding
            && !self.repaint_due
            && self.scanner.at_boundary()
            && !self.mirror.alternate_screen()
    }

    /// Where the line is now: the mirror's cursor and size.
    fn here(&self) -> Place {
        (self.mirror.cursor(), self.mirror.size())
    }

    /// The request is about the line only while the screen shows its text.
    /// Otherwise the line is changing, and the adapter will say so if it
    /// has changed.
    fn shows_text_of(&self, replay: &Replay) -> bool {
        self.mirror
            .text_before_cursor()
            .as_bytes()
            .ends_with(&replay.prefix)
    }

    /// Does what `wanted` is due for: draws the engine's frame kept for where
    /// the line is, or hands `tick` a request for there, with the cursor and
    /// the size to send it for. Returns `wanted` with what came of it.
    fn replay(&mut self, mut wanted: Wanted, tick: &mut Tick) -> Wanted {
        let here = self.here();
        match wanted.sent.take() {
            Some(Sent {
                place,
                frame: Some(frame),
            }) if place == here => {
                self.take_frame(frame, None, &mut tick.output.terminal);
                tick.output.terminal.extend(self.redraw());
                // A popup drawn from an answer is like one the adapter handed
                // over: once it goes, its place may be asked again. A frame
                // not drawn would be the same if asked for again.
                wanted.sent = self.shown.is_none().then_some(Sent { place, frame: None });
                tick.events.push("the line takes the engine's answer");
            }
            // A frame kept for another place goes.
            _ => {
                wanted.sent = Some(Sent {
                    place: here,
                    frame: None,
                });
                self.outcome = "the engine is asked for the popup here";
                let ((row, col), size) = here;
                let column = (i32::from(col) + self.column_lead).clamp(0, i32::from(size.1) - 1);
                let cursor = (row, u16::try_from(column).unwrap_or(col));
                tick.request = Some((wanted.replay.clone(), (cursor, size)));
            }
        }
        wanted
    }

    /// The engine answered the request the last tick handed over with a
    /// frame. It is kept for [`Self::on_tick`] to draw once the line is
    /// where it was asked for and can take it, unless the adapter has spoken
    /// since the request: the popup it was for is no longer wanted.
    pub fn on_replayed(&mut self, frame: EngineFrame) {
        match &mut self.wanted {
            Some(Wanted {
                sent: Some(sent), ..
            }) => {
                // The request left `sent` without a frame, and no tick
                // replays while it is out.
                debug_assert!(sent.frame.is_none(), "a frame kept with a request out");
                sent.frame = Some(frame);
                self.outcome = "the engine answered: kept until the line takes it";
            }
            _ => self.outcome = "the engine answered after the adapter spoke",
        }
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
        self.touch();
        true
    }

    fn draw(&mut self, out: &mut Vec<u8>) -> bool {
        let Some(frame) = &self.handed else {
            self.outcome = "no frame to show";
            return false;
        };
        if self.holding || self.repaint_due {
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
        self.touch();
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
    /// Long past anything the overlay waits for by itself.
    const LONG: Duration = Duration::from_secs(10);
    thread_local! {
        /// The size of the test's session, which its frames say they were
        /// rendered for.
        static SIZE: std::cell::Cell<(u16, u16)> = const { std::cell::Cell::new((0, 0)) };
    }

    fn report(payload: &[u8]) -> Vec<u8> {
        stream::report(KEY, payload)
    }

    /// A frame as the proxy takes it, put together by hand in the form
    /// `docs/proxy.md` gives.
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
        let mut bytes = frame_begin(row, height, scrolled, SIZE.get(), request);
        bytes.extend(popup.as_bytes());
        bytes.extend(report(b"frame-end"));
        bytes
    }

    /// A frame's start mark, for a frame rendered for the terminal size
    /// `(rows, cols)`.
    fn frame_begin(
        row: u16,
        height: u16,
        scrolled: u16,
        (rows, cols): (u16, u16),
        request: &str,
    ) -> Vec<u8> {
        report(format!("frame-begin;{row};{height};{scrolled};{rows};{cols}{request}").as_bytes())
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

    const POPUP_ROWS: u16 = 2;

    /// The engine's popup for a place: two rows of `[pop]` under the cursor,
    /// the screen scrolled first if there is no room below. `None` for a
    /// terminal with no room for one.
    fn engine((cursor, (rows, _)): Place) -> Option<EngineFrame> {
        if rows < POPUP_ROWS + 1 {
            return None;
        }
        let scrolled = (cursor.0 + 1 + POPUP_ROWS).saturating_sub(rows);
        let cursor_row = cursor.0 - scrolled;
        let mut bytes = match scrolled {
            0 => Vec::new(),
            n => format!("\x1b[{n}S").into_bytes(),
        };
        for row in cursor_row + 1..=cursor_row + POPUP_ROWS {
            bytes.extend(format!("\x1b[{};1H\x1b[2K\x1b[{};3H[pop]", row + 1, row + 1).bytes());
        }
        Some(EngineFrame {
            row: cursor_row + 1,
            height: POPUP_ROWS,
            cursor_row,
            bytes,
        })
    }

    /// A proxy between a shell and a terminal, both played by the test, on
    /// a clock the test moves.
    struct Session {
        overlay: Overlay,
        terminal: vt100::Parser,
        /// What the proxy has written for the shell to read.
        to_shell: Vec<u8>,
        /// A request the proxy handed its loop has not ended.
        out: bool,
        /// The last request the proxy handed its loop, until the test takes
        /// it.
        asked: Option<(Replay, Place)>,
        now: Instant,
    }

    impl Session {
        fn new(rows: u16, cols: u16) -> Self {
            SIZE.set((rows, cols));
            let now = Instant::now();
            Self {
                overlay: Overlay::new(rows, cols, KEY, now),
                terminal: vt100::Parser::new(non_zero(rows), non_zero(cols), 0),
                to_shell: Vec::new(),
                out: false,
                asked: None,
                now,
            }
        }

        fn shell_writes(&mut self, bytes: &[u8]) {
            let out = self.overlay.on_output(bytes, self.now);
            self.terminal.process(&out.terminal);
            self.to_shell.extend(out.shell);
        }

        fn terminal_sends(&mut self, bytes: &[u8]) {
            let out = self.overlay.on_input(bytes, self.now);
            self.terminal.process(&out.terminal);
            self.to_shell.extend(out.shell);
        }

        /// Time passes with nothing written either way, and the proxy does
        /// what came due.
        fn wait(&mut self, by: Duration) {
            self.now += by;
            let tick = self.overlay.on_tick(self.now, self.out);
            self.terminal.process(&tick.output.terminal);
            self.to_shell.extend(tick.output.shell);
            if let Some(request) = tick.request {
                assert!(!self.out, "a request for {:?} with one out", request.1);
                self.out = true;
                self.asked = Some(request);
            }
        }

        /// The request the proxy hands its loop once the shell has been
        /// quiet, or has handed it since the test last took one.
        fn request(&mut self) -> Option<(Replay, Place)> {
            self.wait(REPLAY_QUIET);
            self.asked.take()
        }

        /// The exchange for the request out ends: with the engine's frame,
        /// or without one, as when the engine has no popup, does not answer
        /// in time or cannot be reached. The proxy then does what is due.
        fn request_ends(&mut self, answer: Option<EngineFrame>) {
            assert!(std::mem::take(&mut self.out), "no request is out");
            if let Some(frame) = answer {
                self.overlay.on_replayed(frame);
            }
            self.wait(Duration::ZERO);
        }

        /// Nothing is left to do at once: the proxy hands over no request,
        /// and would not wake again before time passes.
        fn assert_idle(&mut self) {
            self.wait(Duration::ZERO);
            assert!(self.asked.is_none(), "a request: {:?}", self.asked);
            if let Some(at) = self.overlay.next_deadline(self.out) {
                assert!(at > self.now, "due {:?} ago", self.now - at);
            }
        }

        fn resize(&mut self, rows: u16, cols: u16) {
            self.terminal
                .screen_mut()
                .set_size(non_zero(rows), non_zero(cols));
            let out = self.overlay.on_resize(rows, cols, self.now);
            self.terminal.process(&out);
        }

        /// The screen is cleared and the shell draws the line `P> g` on
        /// `row`, as a widget that clears the screen has it do, without the
        /// adapter.
        fn line_drawn_on(&mut self, row: u16) {
            let down = "\r\n".repeat(usize::from(row));
            self.shell_writes(format!("\x1b[H\x1b[2J{down}P> g").as_bytes());
        }

        /// The adapter hands a popup over for the line `P> g` on the second
        /// row, and the line is then drawn on `row`, another one, without
        /// the adapter. Once the shell has been quiet, the request behind
        /// the popup goes for there. Returns the place it went for.
        fn request_out_on(&mut self, row: u16) -> Place {
            self.shell_writes(b"\r\nP> g");
            self.shell_writes(&requested("g", 1));
            self.line_drawn_on(row);
            let (_, place) = self.request().expect("a request to send");
            assert_eq!(place, ((row, 4), SIZE.get()));
            place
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
        let out = s.overlay.on_output(&report(b"cursor?"), s.now);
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
    fn the_engine_hands_a_frame_over_in_the_form_the_proxy_reads() {
        SIZE.set((4, 30));
        let popup = "\x1b[2S\x1b[3;4H[git]\x1b[4;4H[gist]\x1b[2;5H";
        let handover = Handover {
            key: String::from_utf8(KEY.to_vec()).unwrap(),
            replay: Some(Replay {
                socket: PathBuf::from("/run/zacrs.sock"),
                popup_key: "77".to_string(),
                prefix: b"g".to_vec(),
            }),
        };
        // Rendered for the cursor on the last row, which the engine moved two
        // rows up to make room.
        let rendered = EngineFrame {
            row: 2,
            height: 2,
            cursor_row: 1,
            bytes: popup.as_bytes().to_vec(),
        };
        assert_eq!(
            handover.frame(rendered, 3, (4, 30)),
            frame(2, 2, 2, popup, "\x1f/run/zacrs.sock\x1f77\x1fg")
        );
    }

    #[test]
    fn a_request_goes_with_a_frame_only_if_a_report_can_carry_it() {
        let replay = |socket: &str, popup_key: &str, prefix: &[u8]| Replay {
            socket: PathBuf::from(socket),
            popup_key: popup_key.to_string(),
            prefix: prefix.to_vec(),
        };
        let fine = replay("/run/zacrs.sock", "77", "gi 日本".as_bytes());
        assert_eq!(Replay::parse(&fine.to_report().unwrap()), Some(fine));
        SIZE.set((8, 30));
        let popup = "\x1b[2;4H[git]\x1b[1;5H";
        for unfit in [
            replay("", "77", b"g"),
            replay("/run/z\x07.sock", "77", b"g"),
            replay("/run/zacrs.sock", "7-7", b"g"),
            replay("/run/zacrs.sock", "77", b"g\x1b"),
            replay("/run/zacrs.sock", "77", "g\u{9c}".as_bytes()),
            replay("/run/zacrs.sock", "77", b"g\xff"),
        ] {
            assert_eq!(unfit.to_report(), None, "{unfit:?}");
            // The frame still goes, without a request.
            let handover = Handover {
                key: String::from_utf8(KEY.to_vec()).unwrap(),
                replay: Some(unfit),
            };
            let rendered = engine_frame(1, 0, popup.as_bytes());
            assert_eq!(handover.frame(rendered, 0, (8, 30)), handed(1, 1, 0, popup));
        }
    }

    #[test]
    fn a_request_too_long_for_a_report_is_left_out_and_the_frame_is_shown() {
        let begin = "frame-begin;1;1;0;8;30";
        let fixed = format!("{begin}\x1f/run/zacrs.sock\x1f77\x1f").len();
        let popup = "\x1b[2;4H[git]\x1b[1;5H";
        // A start mark of the longest a report can be, and one byte longer.
        for (prefix_len, carried) in [
            (stream::MAX_REPORT - fixed, true),
            (stream::MAX_REPORT - fixed + 1, false),
        ] {
            let prefix = "g".repeat(prefix_len);
            let handover = Handover {
                key: String::from_utf8(KEY.to_vec()).unwrap(),
                replay: Some(Replay {
                    socket: PathBuf::from("/run/zacrs.sock"),
                    popup_key: "77".to_string(),
                    prefix: prefix.clone().into_bytes(),
                }),
            };
            let mut s = Session::new(8, 30);
            s.shell_writes(b"P> g");
            let bytes = handover.frame(engine_frame(1, 0, popup.as_bytes()), 0, (8, 30));
            let request = format!("\x1f/run/zacrs.sock\x1f77\x1f{prefix}");
            let expected = frame(1, 1, 0, popup, if carried { &request } else { "" });
            assert!(bytes == expected, "prefix of {prefix_len} bytes");
            s.shell_writes(&bytes);
            assert_eq!(s.screen(), "P> g\n   [git]");
            assert_eq!(s.overlay.mirror().contents(), "P> g");
        }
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
        let out = s.overlay.on_output(b"\x1b[3", s.now).terminal;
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
        s.line_drawn_on(0);
        assert!(s.overlay.popup().is_none());
        assert_eq!(s.screen(), "P> g");
        s.shell_writes(&git_under(0));
        assert!(s.overlay.popup().is_some());
        // A resize takes it off the terminal wherever the terminal put it.
        s.resize(6, 20);
        assert!(s.overlay.popup().is_none());
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> g");
    }

    #[test]
    fn what_comes_after_a_frame_without_its_end_reaches_the_screen() {
        // The adapter was cut off while writing a frame. What the shell
        // writes next is held until the proxy gives the frame up, and then
        // shown, not lost.
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&frame_begin(1, 1, 0, SIZE.get(), ""));
        s.shell_writes(b"\x1b[2;1H");
        s.shell_writes(b"\r\nP> next");
        // Counted from the start mark.
        s.wait(FRAME_LATE - Duration::from_millis(1));
        assert!(s.overlay.incoming.is_some());
        assert_eq!(s.screen(), "P> g");
        s.wait(Duration::from_millis(1));
        assert!(s.overlay.incoming.is_none());
        assert!(s.overlay.popup().is_none());
        s.assert_terminal_is_the_mirror();
        assert!(s.screen().ends_with("P> next"), "{:?}", s.screen());
        // Nothing of it is drawn again.
        s.shell_writes(&report(b"frame-end"));
        s.shell_writes(b"x");
        assert!(s.overlay.popup().is_none());
        s.assert_terminal_is_the_mirror();
    }

    #[test]
    fn a_resize_while_a_frame_is_on_its_way_draws_the_screen_once_the_frame_is_given_up() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&git_under(0));
        // The adapter is cut off while handing the next frame over, and the
        // terminal changes size with the popup up. It has put the popup
        // somewhere the mirror does not know. The screen cannot be drawn
        // again while the frame is open.
        s.shell_writes(&frame_begin(1, 1, 0, SIZE.get(), ""));
        s.terminal.screen_mut().set_size(non_zero(6), non_zero(20));
        s.terminal.process(b"\x1b[3;1H[git] stray");
        let out = s.overlay.on_resize(6, 20, s.now);
        s.terminal.process(&out);
        assert!(s.screen().contains("stray"), "{:?}", s.screen());
        // Once the frame is given up, it is, with no more of the shell's
        // output to wait for.
        s.wait(FRAME_LATE);
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> g");
    }

    #[test]
    fn an_answer_asked_for_before_the_screen_is_drawn_again_moves_nothing() {
        // The terminal answers before the screen is drawn again, or after.
        for late in [false, true] {
            let mut s = Session::new(8, 30);
            s.shell_writes(b"P> g");
            s.shell_writes(&git_under(0));
            // The adapter is cut off while handing the next frame over, and
            // the terminal changes size just after the popup went up: the
            // screen is to be drawn again once the frame ends.
            s.shell_writes(&frame_begin(1, 1, 0, SIZE.get(), ""));
            s.resize(6, 20);
            // Another signal, long after the popup went: only the cursor is
            // asked for.
            s.wait(Duration::from_millis(800));
            let out = s.overlay.on_resize(6, 20, s.now);
            assert!(out.ends_with(CURSOR_QUERY), "{out:?}");
            s.terminal.process(&out);
            // The terminal had moved its content two rows down.
            s.terminal.process(b"\x1b[2T\x1b[3;5H");
            if !late {
                s.terminal_sends(b"\x1b[3;5R");
            }
            // The frame is given up and the screen drawn again from the
            // mirror, within the 300 ms the answer has.
            s.wait(Duration::from_millis(200));
            if late {
                s.wait(Duration::from_millis(50));
                s.terminal_sends(b"\x1b[3;5R");
            }
            // The shell redraws its line after the resize.
            s.shell_writes(b"\r\x1b[KP> g");
            s.assert_terminal_is_the_mirror();
            assert!(s.to_shell.is_empty(), "late: {late}: {:?}", s.to_shell);
        }
    }

    #[test]
    fn a_report_after_a_frame_without_its_end_gives_back_what_it_held() {
        // The adapter was cut off while writing a frame, and its next report
        // comes before the proxy gives the frame up.
        for next in ["clear", "frame"] {
            let mut s = Session::new(8, 30);
            s.shell_writes(b"P> g");
            s.shell_writes(&frame_begin(1, 1, 0, SIZE.get(), ""));
            s.shell_writes(b"\x1b[2;1H\r\nP> next");
            match next {
                "clear" => {
                    s.shell_writes(&report(b"clear"));
                    s.assert_terminal_is_the_mirror();
                }
                _ => {
                    s.shell_writes(&git_under(2));
                    assert!(s.overlay.popup().is_some(), "the next frame is shown");
                }
            }
            assert!(s.screen().contains("P> next"), "{next}: {:?}", s.screen());
            assert!(s.overlay.incoming.is_none());
        }
    }

    #[test]
    fn a_frame_too_long_is_taken_for_the_shells_output() {
        // Longer than any frame the engine renders: its end mark was lost.
        // The shell's output is not held any longer, and none of it is lost.
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&frame_begin(1, 1, 0, SIZE.get(), ""));
        let chunk = vec![b'x'; 64 * 1024];
        for _ in 0..=MAX_FRAME / chunk.len() {
            s.shell_writes(&chunk);
        }
        assert!(s.overlay.incoming.is_none());
        s.shell_writes(b"\x1b[H\x1b[2JP> after");
        s.shell_writes(&report(b"frame-end"));
        assert!(s.overlay.popup().is_none());
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> after");
    }

    #[test]
    fn a_report_without_the_key_is_not_the_adapters() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        // A recording of another session, shown with `cat`.
        s.shell_writes(&stream::report(b"other", b"frame-begin;1;1;0"));
        s.shell_writes(b"\r\nnext");
        assert_eq!(s.overlay.mirror().contents(), "P> g\nnext");
        let out = s
            .overlay
            .on_output(&stream::report(b"other", b"cursor?"), s.now);
        assert!(out.shell.is_empty());
    }

    #[test]
    fn the_request_behind_a_frame_is_sent_again_where_the_line_has_moved() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&requested("g", 1));
        // The frame is up: nothing to ask.
        assert!(s.overlay.replay_due(s.out).is_none());
        // A widget clears the screen without telling the adapter.
        s.line_drawn_on(0);
        assert!(s.overlay.popup().is_none());
        // Not while the shell may still be moving the line: the proxy wakes
        // once it has been quiet for a moment.
        s.assert_idle();
        assert_eq!(s.overlay.next_deadline(s.out), Some(s.now + REPLAY_QUIET));
        let (replay, place) = s.request().expect("a request to send");
        assert_eq!(replay.socket, PathBuf::from("/run/zacrs.sock"));
        assert_eq!(replay.popup_key, "77");
        assert_eq!(replay.prefix, b"g");
        assert_eq!(place, ((0, 4), (8, 30)));
        s.request_ends(engine(place));
        assert_eq!(s.screen(), "P> g\n  [pop]\n  [pop]");
        assert_eq!(s.overlay.mirror().contents(), "P> g");
        assert_eq!(s.terminal.screen().cursor_position(), (0, 4));
        assert!(s.overlay.next_deadline(s.out).is_none());
    }

    #[test]
    fn an_answer_for_a_line_that_has_moved_or_changed_is_not_shown() {
        // What happens between the request and its answer.
        type Meanwhile = (&'static str, fn(&mut Session));
        let cases: [Meanwhile; 6] = [
            ("the line moves to another row", |s| s.line_drawn_on(0)),
            (
                "the line moves with other text, and gets its text back",
                |s| {
                    s.shell_writes(b"\x1b[H\x1b[2JP> l");
                    s.wait(REPLAY_QUIET);
                    s.shell_writes(b"\x08g");
                },
            ),
            ("the terminal is resized", |s| s.resize(9, 30)),
            ("the line has other text", |s| s.shell_writes(b"\x08h")),
            ("the adapter hands another frame over", |s| {
                s.shell_writes(&requested("g", 2))
            }),
            ("the adapter takes the popup away", |s| {
                s.shell_writes(&report(b"clear"))
            }),
        ];
        for (what, meanwhile) in cases {
            let mut s = Session::new(8, 30);
            let place = s.request_out_on(2);
            meanwhile(&mut s);
            let shown_before = s.screen();
            s.request_ends(engine(place));
            // Nor later, where the line is now, however quiet the shell.
            s.wait(REPLAY_QUIET * 10);
            assert_eq!(s.screen(), shown_before, "{what}");
        }
        // Nothing in between, however long it took: it is shown.
        let mut s = Session::new(8, 30);
        let place = s.request_out_on(2);
        s.wait(LONG);
        s.request_ends(engine(place));
        assert_eq!(s.screen(), "\n\nP> g\n  [pop]\n  [pop]");
    }

    #[test]
    fn no_request_goes_while_one_is_out_and_the_line_is_asked_for_once_it_ends() {
        // With the engine's frame, or without one.
        for answers in [true, false] {
            let mut s = Session::new(8, 30);
            let first = s.request_out_on(0);
            // The line moves while the engine is at it, and is not asked for
            // there however long the engine takes.
            s.line_drawn_on(2);
            s.wait(LONG);
            assert!(s.request().is_none(), "answers: {answers}");
            // Once it ends, the line is asked for where it is, at once: the
            // shell has long been quiet.
            s.request_ends(engine(first).filter(|_| answers));
            assert!(!s.screen().contains("[pop]"), "answers: {answers}");
            let (_, place) = s.asked.take().expect("a request for where the line is");
            assert_eq!(place, ((2, 4), (8, 30)), "answers: {answers}");
            s.request_ends(engine(place));
            assert_eq!(
                s.screen(),
                "\n\nP> g\n  [pop]\n  [pop]",
                "answers: {answers}"
            );
        }
    }

    #[test]
    fn a_place_is_asked_for_once_until_a_request_goes_for_another() {
        let mut s = Session::new(8, 30);
        let first = s.request_out_on(0);
        // No answer comes in time. However long the shell is quiet, and
        // however often it draws the line again in the same place, the
        // engine is not asked again.
        s.request_ends(None);
        s.wait(LONG);
        s.assert_idle();
        s.line_drawn_on(0);
        assert!(s.request().is_none());
        // Nor when the line comes back from where it had other text, and no
        // request went.
        s.shell_writes(b"\x1b[H\x1b[2J\r\nP> l");
        assert!(s.request().is_none());
        s.line_drawn_on(0);
        assert!(s.request().is_none());
        s.assert_idle();
        // Where the line moves with its text, it is asked for there; and
        // back where it was first, it is asked for there again, a request
        // having gone elsewhere since.
        s.line_drawn_on(2);
        let (_, there) = s.request().expect("a request for the new place");
        assert_eq!(there, ((2, 4), (8, 30)));
        s.request_ends(None);
        s.line_drawn_on(0);
        let (_, back) = s.request().expect("a request for the first place");
        assert_eq!(back, first);
        s.request_ends(engine(back));
        assert_eq!(s.screen(), "P> g\n  [pop]\n  [pop]");
    }

    #[test]
    fn an_answer_the_line_cannot_take_yet_is_drawn_once_it_can() {
        // What keeps the line from taking the answer when it comes, and what
        // brings it back. The line is on the last row: the popup needs the
        // screen scrolled, which must land between the shell's sequences.
        type Meanwhile = (&'static str, fn(&mut Session), fn(&mut Session));
        let cases: [Meanwhile; 5] = [
            (
                "the shell's output stops inside a sequence",
                |s| s.shell_writes(b"\x1b["),
                |s| s.shell_writes(b"m"),
            ),
            (
                "the shell has the cursor elsewhere while it draws the line",
                |s| s.shell_writes(b"\r"),
                |s| s.shell_writes(b"\x1b[KP> g"),
            ),
            (
                "the terminal is asked where its cursor is",
                |s| {
                    // Long after the popup went: only the cursor is asked.
                    s.wait(RESIZE_LATE);
                    s.resize(4, 30);
                },
                |s| s.terminal_sends(b"\x1b[4;5R"),
            ),
            (
                // With the line's text where the line was, so that only
                // the screen being the program's keeps the answer back.
                "a widget's program has the screen",
                |s| s.shell_writes(b"\x1b[?1049h\x1b[H\x1b[2J\x1b[4;1HP> g"),
                |s| {
                    s.shell_writes(b"\x1b[?1049l");
                    s.wait(REPLAY_QUIET * 2);
                    assert!(s.overlay.popup().is_none(), "before the terminal answered");
                    s.terminal_sends(b"\x1b[4;5R");
                },
            ),
            (
                "the terminal changes size and back",
                |s| s.shell_writes(b"\r"),
                |s| {
                    s.wait(RESIZE_LATE);
                    s.resize(4, 20);
                    s.resize(4, 30);
                    s.terminal_sends(b"\x1b[4;1R\x1b[4;1R");
                },
            ),
        ];
        for (what, before, after) in cases {
            let mut s = Session::new(4, 30);
            let place = s.request_out_on(3);
            before(&mut s);
            s.request_ends(engine(place));
            s.wait(REPLAY_QUIET * 2);
            assert!(s.overlay.popup().is_none(), "{what}");
            after(&mut s);
            s.assert_terminal_is_the_mirror();
            // The shell draws the line again. Once it has been quiet, the
            // proxy wakes, draws the answer, and does not ask the engine
            // again.
            s.shell_writes(b"\r\x1b[KP> g");
            s.wait(REPLAY_QUIET - Duration::from_millis(1));
            assert!(s.overlay.popup().is_none(), "{what}");
            let due = s.now + Duration::from_millis(1);
            assert_eq!(s.overlay.next_deadline(s.out), Some(due), "{what}");
            s.wait(Duration::from_millis(1));
            assert_eq!(s.screen(), "\nP> g\n  [pop]\n  [pop]", "{what}");
            assert_eq!(s.terminal.screen().cursor_position(), (1, 4), "{what}");
            s.assert_idle();
            s.shell_writes(&report(b"clear"));
            s.assert_terminal_is_the_mirror();
        }
        // The terminal says the line is two rows lower than the mirror has
        // it: the answer is not drawn, and the line is asked for there.
        let mut s = Session::new(8, 30);
        let place = s.request_out_on(2);
        s.wait(RESIZE_LATE);
        s.resize(8, 30);
        s.request_ends(engine(place));
        s.terminal_sends(b"\x1b[5;5R");
        assert_eq!(s.overlay.mirror().cursor(), (4, 4));
        let (_, there) = s.request().expect("a request for where the line is");
        assert_eq!(there, ((4, 4), (8, 30)));
        assert!(!s.screen().contains("[pop]"), "{:?}", s.screen());
    }

    #[test]
    fn a_kept_answer_is_drawn_once_the_terminal_answers_with_nothing_more_from_the_shell() {
        // A resize signal without a new size: the shell draws nothing, and
        // only the terminal is asked where its cursor is. Its answer alone
        // lets the line take the engine's answer, at an idle prompt.
        let mut s = Session::new(4, 30);
        let place = s.request_out_on(3);
        s.wait(RESIZE_LATE);
        s.resize(4, 30);
        let due = s.now + REPLAY_QUIET;
        s.request_ends(engine(place));
        assert!(s.overlay.popup().is_none());
        s.terminal_sends(b"\x1b[4;5R");
        assert_eq!(s.overlay.next_deadline(s.out), Some(due));
        s.wait(REPLAY_QUIET);
        assert_eq!(s.screen(), "\nP> g\n  [pop]\n  [pop]");
        assert_eq!(s.terminal.screen().cursor_position(), (1, 4));
        s.assert_idle();
    }

    #[test]
    fn a_kept_answer_goes_when_a_request_goes_elsewhere_or_the_adapter_speaks() {
        // What happens meanwhile, and whether a request behind a popup still
        // stands to be sent for the line once it is back.
        type Meanwhile = (&'static str, fn(&mut Session), bool);
        let cases: [Meanwhile; 4] = [
            (
                "a request goes for the line on another row",
                |s| {
                    s.line_drawn_on(2);
                    assert!(s.request().is_some());
                    s.request_ends(None);
                },
                true,
            ),
            (
                "the adapter asks where the cursor is",
                |s| s.shell_writes(&report(b"cursor?")),
                false,
            ),
            (
                "the adapter takes the popup away",
                |s| s.shell_writes(&report(b"clear")),
                false,
            ),
            (
                "the adapter hands a popup over for the line on another row",
                |s| {
                    s.line_drawn_on(2);
                    s.shell_writes(&requested("g", 2));
                },
                true,
            ),
        ];
        for (what, meanwhile, stands) in cases {
            let mut s = Session::new(8, 30);
            let place = s.request_out_on(0);
            // The answer comes with the cursor elsewhere for a moment, and is
            // kept.
            s.shell_writes(b"\r");
            s.request_ends(engine(place));
            assert!(s.overlay.popup().is_none(), "{what}");
            meanwhile(&mut s);
            // Back where the answer was for, the line does not get it, and
            // is asked for there if a request stands.
            s.line_drawn_on(0);
            s.wait(REPLAY_QUIET * 2);
            assert!(!s.screen().contains("[pop]"), "{what}: {:?}", s.screen());
            let asked = s.asked.take().map(|(_, place)| place);
            assert_eq!(asked, stands.then_some(place), "{what}");
        }
    }

    #[test]
    fn a_popup_drawn_from_an_answer_comes_back_like_a_handed_one() {
        let mut s = Session::new(8, 30);
        let place = s.request_out_on(0);
        s.request_ends(engine(place));
        assert_eq!(s.screen(), "P> g\n  [pop]\n  [pop]");
        // The shell takes the cursor to another row and back, in two writes:
        // the popup goes, and is asked for again where the line is.
        s.shell_writes(b"\x1b[3;1H");
        s.shell_writes(b"\x1b[1;5H");
        assert_eq!(s.screen(), "P> g");
        let (_, again) = s.request().expect("the request again");
        assert_eq!(again, place);
    }

    #[test]
    fn a_kept_answer_that_cannot_be_drawn_is_not_asked_for_again() {
        let mut s = Session::new(4, 30);
        let place = s.request_out_on(3);
        // The answer comes inside a sequence, and is kept. It needs the
        // screen scrolled but does not start by scrolling it, so it cannot
        // be drawn again and again.
        s.shell_writes(b"\x1b[");
        let mut frame = engine(place).unwrap();
        assert!(frame.bytes.starts_with(b"\x1b[2S"));
        frame.bytes.drain(..4);
        s.request_ends(Some(frame));
        s.shell_writes(b"m");
        s.wait(REPLAY_QUIET);
        assert!(s.overlay.popup().is_none());
        s.assert_terminal_is_the_mirror();
        // The answer would be the same if asked for again.
        s.wait(LONG);
        s.assert_idle();
    }

    #[test]
    fn an_answer_that_comes_while_the_adapter_has_a_frame_rendered_is_not_shown() {
        let mut s = Session::new(4, 30);
        // The line goes to the last row: a popup needs the screen scrolled.
        let place = s.request_out_on(3);
        // A key: the adapter asks where the cursor is, to have a frame
        // rendered for there, and the engine's answer comes meanwhile.
        // Nothing is due until the adapter's frame comes: neither the
        // request again nor the answer, which would scroll the screen from
        // under that frame.
        s.shell_writes(&report(b"cursor?"));
        s.request_ends(engine(place));
        assert!(s.overlay.next_deadline(s.out).is_none());
        assert!(s.request().is_none());
        assert!(!s.screen().contains("[pop]"), "{:?}", s.screen());
        // The frame the adapter hands over scrolls the screen once.
        s.shell_writes(&frame(3, 1, 1, "\x1b[1S\x1b[4;4H[git]\x1b[3;5H", ""));
        s.shell_writes(b"i");
        assert_eq!(s.screen(), "\n\nP> gi\n   [git]");
        assert_eq!(s.terminal.screen().cursor_position(), (2, 5));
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
            let (_, place) = s.request().expect("a request to send");
            assert_eq!(place.0, (0, 4), "one column before the cursor, as at first");
            s.request_ends(engine(place));
            assert_eq!(s.screen(), "P> gi\n  [pop]\n  [pop]");
            assert_eq!(s.terminal.screen().cursor_position(), (0, 5));
            // Moved again, it is asked again the same way.
            s.shell_writes(b"\x1b[H\x1b[2J\r\nP> gi");
            let (_, place) = s.request().expect("a request to send");
            assert_eq!(place.0, (1, 4));
            s.request_ends(engine(place));
            assert_eq!(s.screen(), "\nP> gi\n  [pop]\n  [pop]");
        }
    }

    #[test]
    fn a_request_is_sent_again_for_a_line_the_terminal_wrapped() {
        let mut s = Session::new(8, 10);
        s.shell_writes(b"\r\nP> ls a-long-na");
        s.shell_writes(&requested("a-long-na", 2));
        s.shell_writes(b"\x1b[H\x1b[2JP> ls a-long-na");
        assert_eq!(s.overlay.mirror().cursor(), (1, 5));
        assert!(s.request().is_some());
    }

    #[test]
    fn a_request_is_not_sent_again_for_a_line_that_has_changed_or_gone() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&requested("g", 1));
        // The line is drawn elsewhere with other text.
        s.shell_writes(b"\x1b[H\x1b[2JP> ls");
        assert!(s.request().is_none());
        // With its text, it would be asked for once the shell is quiet. The
        // adapter takes the popup away first, and the request goes with it.
        s.line_drawn_on(0);
        assert_eq!(s.overlay.next_deadline(s.out), Some(s.now + REPLAY_QUIET));
        s.shell_writes(&report(b"clear"));
        assert!(s.overlay.next_deadline(s.out).is_none());
        assert!(s.request().is_none());
        // A frame handed without a request leaves nothing to send again.
        s.shell_writes(&requested("g", 0));
        s.shell_writes(&git_under(0));
        s.line_drawn_on(1);
        assert!(s.request().is_none());
    }

    #[test]
    fn a_resize_with_the_popup_up_draws_the_screen_again_and_asks_the_engine() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"one\r\ntwo\r\nP> g");
        s.shell_writes(&requested("g", 2));
        // The terminal has its new size before the proxy hears of it, and
        // has put the popup's rows somewhere the mirror does not know.
        s.terminal.screen_mut().set_size(non_zero(6), non_zero(20));
        s.terminal.process(b"\x1b[1;1H[git] stray");
        let out = s.overlay.on_resize(6, 20, s.now);
        assert!(
            !out.ends_with(CURSOR_QUERY),
            "the mirror is what is shown now"
        );
        s.terminal.process(&out);
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "one\ntwo\nP> g");
        s.shell_writes(b"\r\x1b[JP> g");
        let (_, (cursor, size)) = s.request().expect("a request to send");
        assert_eq!((cursor, size), ((2, 4), (6, 20)));
    }

    #[test]
    fn a_terminal_that_loses_rows_keeps_the_line_the_cursor_is_on() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"1\r\n2\r\n3\r\n4\r\n5\r\nP> g");
        s.shell_writes(&git_under(5));
        s.resize(4, 30);
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "3\n4\n5\nP> g");
    }

    #[test]
    fn a_resize_to_the_same_size_keeps_the_popup() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        s.shell_writes(&git_under(0));
        // The size went and came back, and the terminal moved everything a
        // row down meanwhile. The shell redraws nothing.
        s.terminal
            .process(b"\x1b[2J\x1b[2;1HP> g\x1b[3;4H[git]\x1b[2;5H");
        let out = s.overlay.on_resize(8, 30, s.now);
        s.terminal.process(&out);
        assert_eq!(s.screen(), "P> g\n   [git]");
        assert!(s.overlay.popup().is_some());
        s.shell_writes(&report(b"clear"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> g");
    }

    #[test]
    fn a_resize_long_after_the_last_popup_only_asks_where_the_line_is() {
        for (after, repaints) in [
            (RESIZE_LATE - Duration::from_millis(1), true),
            (RESIZE_LATE, false),
        ] {
            let mut s = Session::new(8, 30);
            s.shell_writes(b"P> g");
            s.shell_writes(&git_under(0));
            s.shell_writes(&report(b"clear"));
            // Heard of soon after, the terminal may have had the size
            // already when the popup was removed, and put it elsewhere.
            s.wait(after);
            let out = s.overlay.on_resize(8, 20, s.now);
            assert_eq!(out != CURSOR_QUERY, repaints, "{after:?}: {out:?}");
            assert_eq!(s.overlay.on_resize(8, 20, s.now), CURSOR_QUERY);
        }
    }

    #[test]
    fn the_terminal_is_asked_when_the_shells_own_screen_is_back() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"one\r\nP> vim\r\n");
        let out = s.overlay.on_output(b"\x1b[?1049h\x1b[H~", s.now);
        assert!(!out.terminal.ends_with(CURSOR_QUERY));
        let out = s.overlay.on_output(b"\x1b[?1049l", s.now);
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
        assert_eq!(s.overlay.on_resize(8, 20, s.now), CURSOR_QUERY);
        s.shell_writes(b"\x1b[?1049h\x1b[5;1H");
        s.terminal_sends(b"\x1b[2;4R");
        // Nothing of the program's screen is moved.
        assert_eq!(s.overlay.mirror().cursor(), (4, 0));
        let out = s.overlay.on_output(b"\x1b[?1049l", s.now);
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
        s.overlay.on_resize(8, 20, s.now);
        s.shell_writes(second);
        // Nothing of the frame is taken for the shell's own output.
        assert_eq!(s.overlay.mirror().contents(), "P> g");
        assert!(s.overlay.popup().is_none());
        s.terminal_sends(b"\x1b[1;5R");
        assert!(s.request().is_some());
    }

    #[test]
    fn the_terminal_is_not_asked_inside_a_sequence_or_on_the_alternate_screen() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> \x1b[3");
        assert!(s.overlay.on_resize(8, 20, s.now).is_empty());
        let out = s.overlay.on_output(b"1mg", s.now);
        assert!(out.terminal.ends_with(CURSOR_QUERY), "{:?}", out.terminal);
        s.terminal_sends(b"\x1b[1;5R");

        s.shell_writes(b"\x1b[?1049h");
        assert!(s.overlay.on_resize(8, 30, s.now).is_empty());
        // A program's own question is answered to the program.
        s.terminal_sends(b"\x1b[3;4R");
        assert_eq!(s.to_shell, b"\x1b[3;4R");
        let out = s.overlay.on_output(b"\x1b[?1049l", s.now);
        assert!(out.terminal.ends_with(CURSOR_QUERY), "{:?}", out.terminal);
    }

    #[test]
    fn the_terminals_answer_is_kept_from_the_shell_and_keys_are_not() {
        let mut s = Session::new(8, 30);
        s.overlay.ask_cursor(s.now);
        // Cut in two by the read, with keys on both sides.
        s.terminal_sends(b"ab\x1b[3;");
        assert_eq!(s.to_shell, b"ab");
        assert!(!s.overlay.input_held.is_empty());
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
        s.overlay.ask_cursor(s.now);
        s.terminal_sends(b"\x1b");
        s.wait(INPUT_HELD - Duration::from_millis(1));
        assert!(s.to_shell.is_empty());
        s.wait(Duration::from_millis(1));
        assert_eq!(s.to_shell, b"\x1b");
        // An arrow key is not held at all.
        s.terminal_sends(b"\x1b[A");
        assert_eq!(s.to_shell, b"\x1b\x1b[A");
    }

    #[test]
    fn only_the_answer_to_the_last_question_moves_the_mirror() {
        let mut s = Session::new(8, 30);
        s.overlay.ask_cursor(s.now);
        s.overlay.on_resize(8, 20, s.now);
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
        s.overlay.ask_cursor(s.now);
        s.shell_writes(&git_under(0));
        assert!(s.overlay.popup().is_none(), "no popup before the answer");
        s.wait(CURSOR_REPLY_TIMEOUT - Duration::from_millis(1));
        assert!(s.overlay.popup().is_none(), "no popup before the answer");
        s.wait(Duration::from_millis(1));
        assert_eq!(s.screen(), "P> g\n   [git]");
        // A late answer is still not a key.
        s.wait(CURSOR_REPLY_LATE - Duration::from_millis(1));
        s.terminal_sends(b"\x1b[1;5R");
        assert!(s.to_shell.is_empty());
        // An answer later than its question's window is a key.
        s.overlay.ask_cursor(s.now);
        s.wait(CURSOR_REPLY_TIMEOUT + CURSOR_REPLY_LATE);
        s.terminal_sends(b"\x1b[1;5R");
        assert_eq!(s.to_shell, b"\x1b[1;5R");
    }

    #[test]
    fn a_question_asked_after_a_timeout_outlives_the_late_window() {
        // The first question is not answered in time, and a resize asks
        // again shortly before the first one's late window ends. The answer
        // that then comes is the proxy's, not keys.
        let mut s = Session::new(8, 30);
        s.overlay.ask_cursor(s.now);
        s.wait(CURSOR_REPLY_TIMEOUT + CURSOR_REPLY_LATE - Duration::from_millis(100));
        assert_eq!(s.overlay.on_resize(8, 20, s.now), CURSOR_QUERY);
        s.wait(Duration::from_millis(100));
        s.terminal_sends(b"\x1b[3;1R");
        assert!(s.to_shell.is_empty());
        assert_eq!(s.overlay.mirror().cursor(), (2, 0));
    }

    #[test]
    fn the_popup_is_under_the_prompt_in_a_terminal_that_was_not_empty() {
        let mut s = Session::new(10, 30);
        // What was on the screen before the proxy started; the mirror has
        // not seen it.
        s.terminal.process(b"old 1\r\nold 2\r\nold 3\r\n");
        assert_eq!(s.overlay.ask_cursor(s.now), CURSOR_QUERY);
        s.shell_writes(b"P> g");
        s.terminal_sends(b"\x1b[4;1R");
        // The adapter is told the row the terminal has the line on.
        let out = s.overlay.on_output(&report(b"cursor?"), s.now);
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

    /// A terminal, a shell with the adapter, and a multiplexer that resizes
    /// the terminal, with everything that can be late arriving late: the
    /// resize signal to the proxy and to the shell, and the terminal's
    /// answers. Time passes on a clock of the simulation's own, and the proxy
    /// does what comes due as its loop would. Every choice is taken from
    /// bytes bolero gives, so that a failing run comes back as the shortest
    /// bytes it found to fail.
    ///
    /// The terminal answers within a second, and the proxy hears of a resize
    /// within `SIGNAL_LATE` of the terminal changing: that is what the
    /// 250 ms rule for a repaint after a resize relies on.
    struct Simulation {
        overlay: Overlay,
        terminal: vt100::Parser,
        choices: Vec<u8>,
        /// The next of `choices` to take.
        next: usize,
        now: Instant,
        /// The size the shell believes the terminal has.
        shell_size: (u16, u16),
        line: String,
        in_program: bool,
        /// When the proxy will have heard of a resize it has not yet.
        proxy_signal_by: Option<Instant>,
        shell_signal_due: Option<(u16, u16)>,
        /// The terminal's answers on their way, and when each arrives.
        answers_due: std::collections::VecDeque<(Instant, Vec<u8>)>,
        /// The end of the exchange for the request out, as the proxy's loop
        /// has one at a time: the engine's frame or none, and when it comes.
        engine_due: Option<(Instant, Option<EngineFrame>)>,
        trace: Vec<String>,
    }

    const SIGNAL_LATE: Duration = Duration::from_millis(200);

    impl Simulation {
        fn new(choices: &[u8]) -> Self {
            let (rows, cols) = (10, 30);
            let now = Instant::now();
            let mut sim = Self {
                overlay: Overlay::new(rows, cols, KEY, now),
                terminal: vt100::Parser::new(non_zero(rows), non_zero(cols), 0),
                choices: choices.to_vec(),
                next: 0,
                now,
                shell_size: (rows, cols),
                line: String::new(),
                in_program: false,
                proxy_signal_by: None,
                shell_signal_due: None,
                answers_due: Default::default(),
                engine_due: None,
                trace: Vec::new(),
            };
            let query = sim.overlay.ask_cursor(now);
            sim.terminal_gets(&query);
            sim.shell_writes(b"P> ");
            sim
        }

        /// A choice below `below`, from one byte or, for more than a byte
        /// holds, two. Past the end of the choices, every one is 0.
        fn pick(&mut self, below: u64) -> u64 {
            let bytes = if below > 256 { 2 } else { 1 };
            let mut value = 0;
            for _ in 0..bytes {
                let byte = self.choices.get(self.next).copied().unwrap_or(0);
                value = value << 8 | u64::from(byte);
                self.next += 1;
            }
            value % below
        }

        fn has_choices(&self) -> bool {
            self.next < self.choices.len()
        }

        fn pick_of<T: Copy>(&mut self, values: &[T]) -> T {
            values[usize::try_from(self.pick(values.len() as u64)).unwrap()]
        }

        /// The terminal takes bytes, and answers a cursor question with
        /// where its cursor is when it reads the question. Answers arrive in
        /// order, some soon and some after the proxy has stopped waiting.
        fn terminal_gets(&mut self, bytes: &[u8]) {
            let mut rest = bytes;
            while let Some(at) = rest
                .windows(CURSOR_QUERY.len())
                .position(|window| window == CURSOR_QUERY)
            {
                self.terminal.process(&rest[..at]);
                let (row, col) = self.terminal.screen().cursor_position();
                let late = Duration::from_millis(self.pick_of(&[0, 1, 10, 100, 400, 1000]));
                let arrives = self
                    .answers_due
                    .back()
                    .map_or(self.now + late, |&(last, _)| last.max(self.now + late));
                self.answers_due.push_back((
                    arrives,
                    format!("\x1b[{};{}R", row + 1, col + 1).into_bytes(),
                ));
                rest = &rest[at + CURSOR_QUERY.len()..];
            }
            self.terminal.process(rest);
        }

        /// The shell writes, in one read or cut in two, and the engine may
        /// answer in between. Returns what the proxy answers on the shell's
        /// input.
        fn shell_writes(&mut self, bytes: &[u8]) -> Vec<u8> {
            let cut = match self.pick(3) {
                0 => usize::try_from(self.pick(bytes.len() as u64 + 1)).unwrap(),
                _ => bytes.len(),
            };
            let mut answered = Vec::new();
            for (n, part) in [&bytes[..cut], &bytes[cut..]].into_iter().enumerate() {
                if n == 1 && self.engine_due.is_some() && self.pick(2) == 0 {
                    self.engine_answers();
                }
                if !part.is_empty() {
                    let out = self.overlay.on_output(part, self.now);
                    self.terminal_gets(&out.terminal);
                    answered.extend(out.shell);
                }
            }
            answered
        }

        fn key(&mut self) {
            // The adapter asks where the cursor is, has the engine render,
            // passes the frame on, and then the shell draws the key.
            let answer = self.shell_writes(&report(b"cursor?"));
            let (_, cursor) = find_cursor_report(&answer).expect("an answer for the adapter");
            self.line.push('x');
            let mut bytes = Vec::new();
            match engine((cursor, self.shell_size)) {
                Some(frame) => {
                    let handover = Handover {
                        key: String::from_utf8(KEY.to_vec()).unwrap(),
                        replay: Some(Replay {
                            socket: PathBuf::from("/s"),
                            popup_key: "7".to_string(),
                            prefix: self.line.clone().into_bytes(),
                        }),
                    };
                    bytes.extend(handover.frame(frame, cursor.0, self.shell_size));
                }
                None => bytes.extend(report(b"clear")),
            }
            bytes.push(b'x');
            self.shell_writes(&bytes);
        }

        fn interrupt(&mut self) {
            let mut bytes = report(b"clear");
            bytes.extend(b"\r\nP> ");
            self.line.clear();
            self.shell_writes(&bytes);
        }

        fn redraw_line(&mut self) {
            let line = format!("\r\x1b[JP> {}", self.line);
            self.shell_writes(line.as_bytes());
        }

        fn step(&mut self) {
            match self.pick(10) {
                0..=2 if !self.in_program => {
                    self.trace.push("key".into());
                    self.key();
                }
                3 if !self.in_program => {
                    self.trace.push("interrupt".into());
                    self.interrupt();
                }
                4 => {
                    let rows = 5 + u16::try_from(self.pick(8)).unwrap();
                    let cols = 20 + u16::try_from(self.pick(20)).unwrap();
                    self.trace
                        .push(format!("the terminal becomes {rows}x{cols}"));
                    // Like a real one, and unlike `vt100`, a terminal that
                    // loses rows keeps the line the cursor is on and lets the
                    // top go.
                    let below =
                        (self.terminal.screen().cursor_position().0 + 1).saturating_sub(rows);
                    if below > 0 {
                        self.terminal
                            .process(format!("\x1b[{below}S\x1b[{below}A").as_bytes());
                    }
                    self.terminal
                        .screen_mut()
                        .set_size(non_zero(rows), non_zero(cols));
                    // One signal is on its way for any number of changes.
                    let late = Duration::from_millis(self.pick(SIGNAL_LATE.as_millis() as u64));
                    self.proxy_signal_by.get_or_insert(self.now + late);
                }
                5 if self.proxy_signal_by.is_some() => self.signal_proxy(),
                6 if self.shell_signal_due.is_some() => self.signal_shell(),
                7 if !self.answers_due.is_empty() => self.answer(),
                8 => {
                    let by = Duration::from_millis(self.pick_of(&[1, 10, 40, 100, 260, 400]));
                    self.wait(by);
                }
                9 if !self.in_program => {
                    self.trace.push("a program takes the screen".into());
                    let mut bytes = report(b"clear");
                    bytes.extend(b"\r\n\x1b[?1049h\x1b[H\x1b[2Jprogram");
                    self.line.clear();
                    self.in_program = true;
                    self.shell_writes(&bytes);
                }
                9 => {
                    self.trace.push("the program gives the screen back".into());
                    self.in_program = false;
                    self.shell_writes(b"\x1b[?1049l");
                    // Zsh marks a line without an end and goes to a new one
                    // by writing a row of spaces as wide as it believes the
                    // terminal to be.
                    let spaces = " ".repeat(usize::from(self.shell_size.1) - 1);
                    self.shell_writes(format!("%{spaces}\r \r").as_bytes());
                    self.redraw_line();
                }
                _ => {}
            }
        }

        fn signal_proxy(&mut self) {
            self.trace.push("the proxy hears of the resize".into());
            self.proxy_signal_by = None;
            let (rows, cols) = self.terminal.screen().size();
            let query = self.overlay.on_resize(rows.get(), cols.get(), self.now);
            self.terminal_gets(&query);
            self.shell_signal_due = Some((rows.get(), cols.get()));
        }

        fn signal_shell(&mut self) {
            self.trace.push("the shell hears of the resize".into());
            self.shell_size = self.shell_signal_due.take().unwrap();
            match self.in_program {
                true => drop(self.shell_writes(b"\x1b[H\x1b[2Jprogram")),
                false => self.redraw_line(),
            }
        }

        fn answer(&mut self) {
            self.trace.push("the terminal answers".into());
            let (_, answer) = self.answers_due.pop_front().unwrap();
            let out = self.overlay.on_input(&answer, self.now);
            self.terminal_gets(&out.terminal);
            assert!(out.shell.is_empty(), "an answer reached the shell");
        }

        /// Time passes: what is on its way arrives when it is due, and the
        /// proxy wakes when it asks to and does what came due.
        fn wait(&mut self, by: Duration) {
            self.trace.push(format!("{by:?} pass"));
            let until = self.now + by;
            for turn in 0.. {
                assert!(turn < 1000, "the proxy wakes without end");
                let next = [
                    Some(until),
                    self.proxy_signal_by,
                    self.answers_due.front().map(|&(at, _)| at),
                    self.engine_due.as_ref().map(|&(at, _)| at),
                    self.overlay.next_deadline(self.engine_due.is_some()),
                ]
                .into_iter()
                .flatten()
                .min()
                .unwrap();
                self.now = self.now.max(next);
                if self.proxy_signal_by.is_some_and(|at| at <= self.now) {
                    self.signal_proxy();
                }
                while self
                    .answers_due
                    .front()
                    .is_some_and(|&(at, _)| at <= self.now)
                {
                    self.answer();
                }
                if self
                    .engine_due
                    .as_ref()
                    .is_some_and(|&(at, _)| at <= self.now)
                {
                    self.engine_answers();
                } else {
                    self.turn();
                }
                if self.now >= until {
                    break;
                }
            }
        }

        /// The exchange for the request out ends, at its time or earlier,
        /// and the proxy's loop goes on.
        fn engine_answers(&mut self) {
            if let Some((_, frame)) = self.engine_due.take() {
                self.trace.push("the engine answers".into());
                if let Some(frame) = frame {
                    self.overlay.on_replayed(frame);
                }
            }
            self.turn();
        }

        /// The proxy's loop does what came due, and sends a request if one
        /// is handed over: the exchange ends with a frame, with none, with
        /// no answer in time, or at once with no connection.
        fn turn(&mut self) {
            let tick = self.overlay.on_tick(self.now, self.engine_due.is_some());
            self.terminal_gets(&tick.output.terminal);
            assert!(tick.output.shell.is_empty(), "an answer reached the shell");
            let Some((_, place)) = tick.request else {
                return;
            };
            assert!(
                self.engine_due.is_none(),
                "a request with one out\nsteps:\n  {}",
                self.trace.join("\n  ")
            );
            self.trace.push("the engine is asked again".into());
            self.engine_due = match self.pick(6) {
                0 => {
                    self.trace.push("the engine cannot be reached".into());
                    None
                }
                1 => {
                    self.trace.push("the engine does not answer".into());
                    Some((self.now + super::super::REPLAY_TIMEOUT, None))
                }
                choice => {
                    let frame = match choice {
                        2 => {
                            self.trace.push("the engine has no popup".into());
                            None
                        }
                        _ => engine(place),
                    };
                    let late = Duration::from_millis(self.pick_of(&[0, 5, 50, 300]));
                    Some((self.now + late, frame))
                }
            };
        }

        /// Everything that was late arrives.
        fn settle(&mut self) {
            for _ in 0..8 {
                if self.proxy_signal_by.is_some() {
                    self.signal_proxy();
                }
                if self.engine_due.is_some() {
                    self.engine_answers();
                }
                if self.shell_signal_due.is_some() {
                    self.signal_shell();
                }
                while !self.answers_due.is_empty() {
                    self.answer();
                }
                // Time for what the proxy waits on to come due: a request
                // sent again once the shell is quiet, an answer kept until
                // then, a frame without its end given up.
                self.wait(FRAME_LATE);
            }
        }

        fn popup_rows(&self) -> Vec<u16> {
            let screen = self.terminal.screen();
            (0..screen.size().0.get())
                .filter(|&row| screen.contents_between(row, 0, row, 200).contains("[pop"))
                .collect()
        }

        fn check(&mut self) {
            let fail = |sim: &Self, what: &str| -> ! {
                panic!(
                    "{what}\nsteps:\n  {}\nterminal:\n{}\nmirror:\n{}",
                    sim.trace.join("\n  "),
                    sim.terminal.screen().contents(),
                    sim.overlay.mirror().contents(),
                )
            };
            self.settle();
            if self.in_program {
                self.shell_writes(b"\x1b[?1049l");
                self.in_program = false;
                self.redraw_line();
                self.settle();
            }
            // A popup that is up is right under the line.
            let cursor_row = self.terminal.screen().cursor_position().0;
            let rows = self.popup_rows();
            if !rows.is_empty() && rows != [cursor_row + 1, cursor_row + 2] {
                fail(self, "a popup is not under the line");
            }
            // And nothing of one is left once the adapter takes it away.
            self.interrupt();
            self.settle();
            if !self.popup_rows().is_empty() {
                fail(self, "part of a popup is left on the terminal");
            }
        }
    }

    /// Randomized only.
    #[test]
    fn no_order_of_resizes_answers_and_redraws_leaves_a_popup_behind() {
        bolero::check!()
            .with_generator(bolero::produce::<Vec<u8>>().with().len(0usize..=256))
            .for_each(|choices| {
                let mut sim = Simulation::new(choices);
                while sim.has_choices() {
                    sim.step();
                }
                sim.check();
            });
    }
}
