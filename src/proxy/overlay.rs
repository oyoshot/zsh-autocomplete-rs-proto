//! The popup as an overlay on a terminal the proxy only forwards to.
//!
//! The proxy keeps a model of the screen (the mirror) that is fed every byte
//! the shell writes. The popup is written to the real terminal only, never to
//! the mirror, so the mirror always holds what is underneath. Removing the
//! popup is repainting those cells from the mirror.
//!
//! Each read from the shell becomes one write to the terminal:
//! the popup removed, the shell's bytes, the popup drawn again where the
//! cursor is now. The proxy writes bytes of its own only where the shell's
//! stream is between sequences.

use super::stream::{Scanner, Segment};
use std::ffi::OsStr;
use std::num::NonZeroU16;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

const SYNC_BEGIN: &[u8] = b"\x1b[?2026h";
const SYNC_END: &[u8] = b"\x1b[?2026l";
/// Asks the terminal where the cursor is.
pub const CURSOR_QUERY: &[u8] = b"\x1b[6n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub row: u16,
    pub col: u16,
    pub width: u16,
    pub height: u16,
}

/// What the engine decided to show for a word at a cursor position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Rows to scroll the screen up first, to make room below the cursor.
    pub scroll: u16,
    /// Bytes that draw the popup, placed for the cursor row after the scroll.
    pub bytes: Vec<u8>,
    pub rect: Rect,
}

/// What one read from the shell turns into.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Output {
    /// Bytes for the terminal.
    pub terminal: Vec<u8>,
    /// Bytes for the shell to read as input: answers to what the adapter asked.
    pub shell: Vec<u8>,
}

/// A popup the adapter had the engine render, handed over to be shown.
struct HandedFrame {
    bytes: Vec<u8>,
    rect: Rect,
    /// The cursor row and terminal size the frame was placed for. Its bytes
    /// move absolutely, so it is good for those only.
    cursor_row: u16,
    size: (u16, u16),
    /// The cursor column the frame was rendered for.
    cursor_col: u16,
}

/// A frame the adapter has started to hand over.
struct Incoming {
    row: u16,
    height: u16,
    scrolled: u16,
    bytes: Vec<u8>,
}

/// What the adapter asked the engine for the popup it handed over, less the
/// candidates: the engine remembers those of each shell's last popup. With it
/// the proxy can ask again for another cursor or size without a call into
/// the shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// The engine's socket.
    pub socket: PathBuf,
    /// The request's options, after the cursor and the size.
    pub options: String,
    /// The text the candidates are narrowed by. The screen shows it before
    /// the cursor for as long as the request is about the line.
    pub prefix: Vec<u8>,
}

impl Replay {
    /// Reads `<socket> US <options> US <prefix>`. The fields are apart by
    /// the unit separator, which a terminal driver passes on as it is.
    fn parse(payload: &[u8]) -> Option<Self> {
        let mut fields = payload.splitn(3, |&byte| byte == 0x1f);
        let socket = fields.next().filter(|socket| !socket.is_empty())?;
        let options = std::str::from_utf8(fields.next()?).ok()?;
        let prefix = fields.next()?;
        Some(Self {
            socket: PathBuf::from(OsStr::from_bytes(socket)),
            options: options.to_string(),
            prefix: prefix.to_vec(),
        })
    }
}

/// A cursor and a terminal size, each (row, column) and (rows, columns).
pub type Place = ((u16, u16), (u16, u16));

pub trait Engine {
    /// `cursor` and `size` are (row, column) and (rows, columns), zero-based.
    fn frame(&mut self, word: &str, cursor: (u16, u16), size: (u16, u16)) -> Option<Frame>;
}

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

    pub fn alternate_screen(&self) -> bool {
        self.parser.screen().alternate_screen()
    }

    pub fn contents(&self) -> String {
        self.parser.screen().contents()
    }

    /// The text on the cursor's row to the left of the cursor.
    pub fn text_before_cursor(&self) -> String {
        let screen = self.parser.screen();
        let (row, col) = screen.cursor_position();
        let mut text = String::new();
        for c in 0..col.min(self.size().1) {
            match screen.cell(row, c) {
                Some(cell) if cell.is_wide_continuation() => {}
                Some(cell) if cell.has_contents() => text.push_str(cell.contents()),
                _ => text.push(' '),
            }
        }
        text
    }

    /// Bytes that put back the cells of `rect` as the shell drew them. The
    /// cursor and the drawing attributes are left anywhere; `restore_state`
    /// follows.
    fn repaint(&self, rect: Rect, out: &mut Vec<u8>) {
        let screen = self.parser.screen();
        let (rows, cols) = self.size();
        let last = rect.row.saturating_add(rect.height).min(rows);
        for row in rect.row..last {
            // A wide character half inside the popup is repainted whole.
            let mut col = rect.col.min(cols - 1);
            if screen
                .cell(row, col)
                .is_some_and(vt100::Cell::is_wide_continuation)
            {
                col = col.saturating_sub(1);
            }
            let mut end = rect.col.saturating_add(rect.width).min(cols);
            if end < cols && screen.cell(row, end - 1).is_some_and(vt100::Cell::is_wide) {
                end += 1;
            }
            // Blank the cells, then draw what the mirror has in them.
            // `rows_formatted` continues a wrapped line from the row above
            // when asked for a whole row. Rows are placed here one by one, so
            // ask for the last column separately.
            let whole = col == 0 && end == cols && cols > 1;
            let main_end = if whole { end - 1 } else { end };
            out.extend(
                format!("\x1b[{};{}H\x1b[m\x1b[{}X", row + 1, col + 1, end - col).as_bytes(),
            );
            if let Some(cells) = screen
                .rows_formatted(col, main_end - col)
                .nth(usize::from(row))
            {
                out.extend(cells.as_bytes());
            }
            if whole && let Some(cells) = screen.rows_formatted(cols - 1, 1).nth(usize::from(row)) {
                out.extend(format!("\x1b[{};{}H\x1b[m", row + 1, cols).as_bytes());
                out.extend(cells.as_bytes());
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

/// What a frame was decided for: the word, the cursor and the terminal size.
type FrameKey = (String, (u16, u16), (u16, u16));

/// What the adapter last reported.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reported {
    /// The line is not being edited: a command runs, or nothing was said yet.
    Idle,
    /// The word before the cursor.
    Word(String),
}

pub struct Overlay<E> {
    engine: E,
    mirror: Mirror,
    scanner: Scanner,
    reported: Reported,
    shown: Option<Rect>,
    /// The mirror's cursor when the terminal was asked for its own.
    awaiting_cursor: Option<(u16, u16)>,
    /// The last frame, and what it was decided for.
    cached: Option<(FrameKey, Frame)>,
    /// The frame the adapter handed over, shown in place of the engine's.
    handed: Option<HandedFrame>,
    incoming: Option<Incoming>,
    /// The request the adapter reported for the frame it is about to hand.
    announced: Option<Replay>,
    /// The request behind the popup the adapter last handed over. It stands
    /// until the adapter hands another or takes the popup away.
    wanted: Option<Replay>,
    /// Where `wanted` was last sent again, so that one place asks once.
    replayed_at: Option<Place>,
    /// How far the column a frame was rendered for is from where the cursor
    /// came to rest. The adapter asks for a frame before the shell has drawn
    /// the key, so the two differ, and a request sent again keeps the
    /// difference: the popup comes back in the column it was in.
    column_lead: i32,
    /// Why the last attempt to draw ended as it did, for the debug log.
    outcome: &'static str,
}

impl<E: Engine> Overlay<E> {
    pub fn new(engine: E, rows: u16, cols: u16) -> Self {
        Self {
            engine,
            mirror: Mirror::new(rows, cols),
            scanner: Scanner::new(),
            reported: Reported::Idle,
            shown: None,
            awaiting_cursor: None,
            cached: None,
            handed: None,
            incoming: None,
            announced: None,
            wanted: None,
            replayed_at: None,
            column_lead: 0,
            outcome: "nothing reported",
        }
    }

    pub fn mirror(&self) -> &Mirror {
        &self.mirror
    }

    pub fn popup(&self) -> Option<Rect> {
        self.shown
    }

    pub fn outcome(&self) -> &'static str {
        self.outcome
    }

    pub fn awaiting_cursor(&self) -> bool {
        self.awaiting_cursor.is_some()
    }

    /// Takes bytes the shell wrote and returns what to write where.
    pub fn on_output(&mut self, data: &[u8]) -> Output {
        // Where the last read ended inside a sequence or a character, this
        // one starts inside it, and nothing of ours may come first.
        let starts_clean = self.scanner.at_boundary();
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
                    Some(incoming) => incoming.bytes.extend(bytes),
                    None => {
                        self.mirror.process(&bytes);
                        body.extend(bytes);
                    }
                },
                Segment::Report(report) => self.on_report(&report, &mut body, &mut shell),
            }
        }
        let mut draw = Vec::new();
        let drawn = self.draw(&mut draw);
        let mut terminal = Vec::with_capacity(erase.len() + body.len() + draw.len() + 16);
        if drawn && starts_clean {
            // Removal, the shell's bytes and the new popup show as one step.
            terminal.extend(SYNC_BEGIN);
            terminal.extend(erase);
            terminal.extend(body);
            terminal.extend(draw);
            terminal.extend(SYNC_END);
        } else if drawn {
            // A popup is only up where a read ended clean, so there was none
            // to remove.
            debug_assert!(!erased);
            terminal.extend(body);
            terminal.extend(synchronized(draw, true));
        } else {
            // The shell's bytes may end inside a sequence, where nothing of
            // ours may follow them.
            terminal.extend(synchronized(erase, erased));
            terminal.extend(body);
        }
        Output { terminal, shell }
    }

    /// Acts on one report. `body` is what this read has for the terminal so
    /// far, and `shell` what it has for the shell.
    fn on_report(&mut self, report: &[u8], body: &mut Vec<u8>, shell: &mut Vec<u8>) {
        if let Some(request) = report.strip_prefix(b"request\x1f") {
            self.announced = Replay::parse(request);
            return;
        }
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
                        bytes: Vec::new(),
                    }),
                    _ => None,
                };
            }
            "frame-end" => {
                if let Some(incoming) = self.incoming.take() {
                    self.wanted = self.announced.take();
                    self.replayed_at = None;
                    let rendered_for = self.mirror.cursor().1;
                    self.take_frame(incoming, rendered_for, body);
                }
            }
            "clear" => {
                self.handed = None;
                self.incoming = None;
                self.announced = None;
                self.wanted = None;
            }
            "idle" => self.reported = Reported::Idle,
            other => {
                self.reported = match other.strip_prefix("word=") {
                    // A word may hold a `;`: take it from the whole text.
                    Some(_) if text.len() > "word=".len() => {
                        Reported::Word(text["word=".len()..].to_string())
                    }
                    _ => Reported::Idle,
                };
            }
        }
    }

    /// Makes a handed frame the popup to show. `cursor_col` is the column it
    /// was rendered for.
    fn take_frame(&mut self, incoming: Incoming, cursor_col: u16, body: &mut Vec<u8>) {
        let mut bytes = incoming.bytes;
        if incoming.scrolled > 0 {
            // The engine made room by scrolling the screen. That happens
            // once, to the terminal and the mirror alike; the rest of the
            // frame may be drawn again and again.
            let scroll = format!("\x1b[{}S", incoming.scrolled);
            if let Some(rest) = bytes.strip_prefix(scroll.as_bytes()) {
                bytes = rest.to_vec();
            }
            body.extend(scroll.as_bytes());
            self.mirror.process(scroll.as_bytes());
            self.mirror
                .process(format!("\x1b[{}A", incoming.scrolled).as_bytes());
        }
        let size = self.mirror.size();
        self.handed = Some(HandedFrame {
            bytes,
            rect: Rect {
                row: incoming.row,
                col: 0,
                width: size.1,
                height: incoming.height,
            },
            cursor_row: self.mirror.cursor().0,
            size,
            cursor_col,
        });
    }

    /// The terminal changed size. Returns bytes for the terminal: a question
    /// about where its cursor is now, because a terminal moves its content on
    /// a resize in ways the mirror does not follow.
    pub fn on_resize(&mut self, rows: u16, cols: u16) -> Vec<u8> {
        // The terminal has rearranged its content, and the shell is about to
        // redraw from the prompt down. What is left of the popup goes then.
        self.shown = None;
        self.cached = None;
        // A handed frame was placed for the old size. The request behind it
        // stands, and is sent again once the shell has redrawn its line.
        self.handed = None;
        self.incoming = None;
        self.mirror.resize(rows, cols);
        self.ask_cursor()
    }

    /// Whether the popup the adapter asked for is off the screen and its
    /// request has not been sent again for where the line is now.
    pub fn replay_pending(&self) -> bool {
        self.wanted.is_some()
            && self.handed.is_none()
            && self.incoming.is_none()
            && self.awaiting_cursor.is_none()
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
        let (cursor, size) = (self.mirror.cursor(), self.mirror.size());
        self.replayed_at = Some((cursor, size));
        let column = (i32::from(cursor.1) + self.column_lead).clamp(0, i32::from(size.1) - 1);
        let cursor = (cursor.0, u16::try_from(column).unwrap_or(cursor.1));
        let replay = self.wanted.as_ref()?;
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
        Some((replay.clone(), (cursor, size)))
    }

    /// The engine answered the request `replay_wanted` returned, with a frame
    /// in the form the adapter hands one over, rendered for `cursor_col`.
    /// Returns bytes for the terminal.
    pub fn on_replayed(
        &mut self,
        row: u16,
        height: u16,
        cursor_row: u16,
        cursor_col: u16,
        bytes: Vec<u8>,
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let incoming = Incoming {
            row,
            height,
            scrolled: self.mirror.cursor().0.saturating_sub(cursor_row),
            bytes,
        };
        self.take_frame(incoming, cursor_col, &mut out);
        out.extend(self.redraw());
        out
    }

    /// Returns a question for the terminal about where its cursor is, and
    /// holds the popup back until `on_cursor_report` or `on_cursor_timeout`.
    /// Asked once at the start too: the mirror begins as an empty screen with
    /// the cursor at the top, and the terminal the proxy starts in does not.
    pub fn ask_cursor(&mut self) -> Vec<u8> {
        self.awaiting_cursor = Some(self.mirror.cursor());
        CURSOR_QUERY.to_vec()
    }

    /// The terminal answered `CURSOR_QUERY` with a zero-based position.
    pub fn on_cursor_report(&mut self, row: u16, col: u16) -> Vec<u8> {
        let Some((asked_row, asked_col)) = self.awaiting_cursor.take() else {
            return Vec::new();
        };
        // The answer is for the moment of the question; the shell may have
        // written since. Move the mirror by the difference in rows. The
        // column is left alone: a shell redraws its line from the left edge,
        // which puts the column right by itself, and counts rows relatively.
        let _ = (col, asked_col);
        let (now_row, now_col) = self.mirror.cursor();
        let rows = self.mirror.size().0;
        let down = i32::from(row) - i32::from(asked_row);
        let shift = match down {
            d if d < 0 => format!("\x1b[{}S", -d),
            d if d > 0 => format!("\x1b[{d}T"),
            _ => String::new(),
        };
        let target_row = (i32::from(now_row) + down).clamp(0, i32::from(rows) - 1);
        self.mirror
            .process(format!("{shift}\x1b[{};{}H", target_row + 1, now_col + 1).as_bytes());
        self.redraw()
    }

    /// The terminal did not answer `CURSOR_QUERY`; go on with the mirror as it is.
    pub fn on_cursor_timeout(&mut self) -> Vec<u8> {
        if self.awaiting_cursor.take().is_none() {
            return Vec::new();
        }
        self.redraw()
    }

    fn redraw(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        let erased = self.erase(&mut out);
        let drawn = self.draw(&mut out);
        synchronized(out, erased || drawn)
    }

    fn erase(&mut self, out: &mut Vec<u8>) -> bool {
        let Some(rect) = self.shown.take() else {
            return false;
        };
        self.mirror.repaint(rect, out);
        self.mirror.restore_state(out);
        true
    }

    fn draw(&mut self, out: &mut Vec<u8>) -> bool {
        if self.handed.is_some() {
            return self.draw_handed(out);
        }
        let Reported::Word(word) = &self.reported else {
            self.outcome = "the line is not being edited";
            return false;
        };
        if self.awaiting_cursor.is_some() {
            self.outcome = "waiting for the terminal's cursor";
            return false;
        }
        if !self.scanner.at_boundary() {
            self.outcome = "the shell is inside a sequence";
            return false;
        }
        if self.mirror.alternate_screen() {
            self.outcome = "alternate screen";
            return false;
        }
        // The adapter reports before the shell redraws the line. Until the
        // screen shows the word in front of the cursor, the cursor is not
        // where the popup belongs.
        let before = self.mirror.text_before_cursor();
        let cursor = self.mirror.cursor();
        let width = unicode_width::UnicodeWidthStr::width(word.as_str());
        if usize::from(cursor.1) >= width && !before.ends_with(word.as_str()) {
            self.outcome = "the screen does not show the word yet";
            return false;
        }
        let key = (word.clone(), cursor, self.mirror.size());
        let frame = match &self.cached {
            Some((cached_key, frame)) if *cached_key == key && frame.scroll == 0 => frame.clone(),
            _ => {
                let Some(frame) = self.engine.frame(&key.0, key.1, key.2) else {
                    self.outcome = "the engine shows nothing";
                    return false;
                };
                frame
            }
        };
        if frame.scroll > 0 {
            // The shell's own content moves, so the mirror has to move too.
            // The shell is not told: it keeps no absolute row.
            let scroll = format!("\x1b[{}S", frame.scroll);
            out.extend(scroll.as_bytes());
            self.mirror.process(scroll.as_bytes());
            self.mirror
                .process(format!("\x1b[{}A", frame.scroll).as_bytes());
        }
        out.extend(&frame.bytes);
        self.mirror.restore_state(out);
        self.shown = Some(frame.rect);
        // After a scroll the cursor is on another row, so the next frame is
        // decided again; without one this frame can be used as it is.
        self.cached = Some((key, Frame { scroll: 0, ..frame }));
        self.outcome = "drawn";
        true
    }
}

impl<E> Overlay<E> {
    fn draw_handed(&mut self, out: &mut Vec<u8>) -> bool {
        let Some(frame) = &self.handed else {
            return false;
        };
        if self.awaiting_cursor.is_some() {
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
            self.outcome = "the handed frame no longer fits the screen";
            return false;
        }
        out.extend(&frame.bytes);
        self.shown = Some(frame.rect);
        self.column_lead = i32::from(frame.cursor_col) - i32::from(self.mirror.cursor().1);
        self.mirror.restore_state(out);
        self.outcome = "drawn as handed";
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
    use super::super::stream::report;
    use super::*;

    /// Shows `<word>` in a box two rows high under the word.
    struct Boxes {
        asked: usize,
    }

    impl Engine for Boxes {
        fn frame(
            &mut self,
            word: &str,
            (row, col): (u16, u16),
            (rows, cols): (u16, u16),
        ) -> Option<Frame> {
            self.asked += 1;
            let width = u16::try_from(word.len()).unwrap() + 2;
            if width >= cols || rows < 3 {
                return None;
            }
            let scroll = (row + 3).saturating_sub(rows);
            let row = row - scroll;
            let left = col.saturating_sub(width - 2).min(cols - width);
            let mut bytes = Vec::new();
            for (i, text) in [format!("<{word}>"), "=".repeat(usize::from(width))]
                .iter()
                .enumerate()
            {
                let line = row + 1 + u16::try_from(i).unwrap();
                bytes.extend(
                    format!("\x1b[{};{}H\x1b[7m{text}\x1b[m", line + 1, left + 1).as_bytes(),
                );
            }
            Some(Frame {
                scroll,
                bytes,
                rect: Rect {
                    row: row + 1,
                    col: left,
                    width,
                    height: 2,
                },
            })
        }
    }

    /// A proxy between a shell and a terminal, both played by the test.
    struct Session {
        overlay: Overlay<Boxes>,
        terminal: vt100::Parser,
        /// What the proxy has written for the shell to read.
        to_shell: Vec<u8>,
    }

    impl Session {
        fn new(rows: u16, cols: u16) -> Self {
            Self {
                overlay: Overlay::new(Boxes { asked: 0 }, rows, cols),
                terminal: vt100::Parser::new(non_zero(rows), non_zero(cols), 0),
                to_shell: Vec::new(),
            }
        }

        fn shell_writes(&mut self, bytes: &[u8]) {
            let out = self.overlay.on_output(bytes);
            self.terminal.process(&out.terminal);
            self.to_shell.extend(out.shell);
        }

        fn types(&mut self, word: &str, echo: &str) {
            let mut bytes = report(format!("word={word}").as_bytes());
            bytes.extend(echo.as_bytes());
            self.shell_writes(&bytes);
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
    fn the_popup_is_on_the_terminal_and_not_in_the_mirror() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        assert_eq!(s.screen(), "P> gi\n   <gi>\n   ====");
        assert_eq!(s.overlay.mirror().contents(), "P> gi");
        assert_eq!(s.terminal.screen().cursor_position(), (0, 5));
    }

    #[test]
    fn what_the_popup_covered_comes_back() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\x1b[2;1Hold \x1b[31mred\x1b[m text\x1b[3;1Hmore\x1b[1;1HP> ");
        s.types("gi", "gi");
        assert!(s.screen().contains("<gi>"));
        s.shell_writes(&report(b"idle"));
        s.assert_terminal_is_the_mirror();
        assert_eq!(s.screen(), "P> gi\nold red text\nmore");
        let red = s.terminal.screen().cell(1, 4).unwrap().fgcolor();
        assert_eq!(red, vt100::Color::Idx(1));
    }

    #[test]
    fn the_popup_follows_the_cursor_and_the_word() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("g", "g");
        s.types("gi", "i");
        s.types("git", "t");
        assert_eq!(s.screen(), "P> git\n   <git>\n   =====");
        s.types("gi", "\x08\x1b[K");
        assert_eq!(s.screen(), "P> gi\n   <gi>\n   ====");
    }

    #[test]
    fn nothing_is_drawn_until_the_screen_shows_the_reported_word() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> g");
        // The report arrives in one read and the redraw in the next.
        s.shell_writes(&report(b"word=gi"));
        assert_eq!(s.screen(), "P> g");
        s.shell_writes(b"i");
        assert_eq!(s.screen(), "P> gi\n   <gi>\n   ====");
    }

    #[test]
    fn output_of_the_shell_is_never_drawn_over_the_popup() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        // A completion list from the shell itself, below the line.
        s.shell_writes(b"\r\n\x1b[Jgit  gist\x1b[A\x1b[6G");
        assert_eq!(s.overlay.mirror().contents(), "P> gi\ngit  gist");
        // The popup is over it on the terminal, and removing it shows the list.
        assert!(s.screen().contains("<gi>"));
        s.shell_writes(&report(b"idle"));
        s.assert_terminal_is_the_mirror();
    }

    #[test]
    fn a_cleared_screen_gets_the_popup_again_without_a_new_report() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\n\r\nP> ");
        s.types("gi", "gi");
        s.shell_writes(b"\x1b[H\x1b[2JP> gi");
        assert_eq!(s.screen(), "P> gi\n   <gi>\n   ====");
    }

    #[test]
    fn room_is_made_at_the_bottom_and_the_mirror_moves_with_it() {
        let mut s = Session::new(4, 30);
        s.shell_writes(b"one\r\ntwo\r\nthree\r\nP> ");
        s.types("gi", "gi");
        assert_eq!(s.screen(), "three\nP> gi\n   <gi>\n   ====");
        assert_eq!(s.overlay.mirror().contents(), "three\nP> gi");
        s.shell_writes(&report(b"idle"));
        s.assert_terminal_is_the_mirror();
    }

    #[test]
    fn nothing_is_written_inside_a_sequence_the_shell_has_not_finished() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        let out = s.overlay.on_output(b"\x1b[3").terminal;
        assert!(s.overlay.popup().is_none());
        assert!(
            out.ends_with(b"\x1b[?2026l\x1b[3"),
            "{:?}",
            String::from_utf8_lossy(&out)
        );
        s.terminal.process(&out);
        s.shell_writes(b"1mt");
        s.types("git", "");
        assert_eq!(s.screen(), "P> git\n   <git>\n   =====");
        assert_eq!(
            s.terminal.screen().cell(0, 5).unwrap().fgcolor(),
            vt100::Color::Idx(1)
        );
    }

    #[test]
    fn nothing_is_drawn_on_the_alternate_screen() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        s.shell_writes(b"\x1b[?1049h\x1b[Hgi");
        assert!(s.overlay.popup().is_none());
        assert_eq!(s.screen(), "gi");
    }

    #[test]
    fn an_unchanged_frame_is_not_asked_for_again() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        let asked = s.overlay.engine.asked;
        s.shell_writes(b"\x1b[m");
        s.shell_writes(b"\x1b[m");
        assert_eq!(s.overlay.engine.asked, asked);
        assert!(s.screen().contains("<gi>"));
    }

    #[test]
    fn a_resize_asks_the_terminal_and_decides_again_at_the_new_size() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\n\r\nP> ");
        s.types("gi", "gi");
        let asked = s.overlay.engine.asked;
        // The terminal moved its content up by one row; the mirror did not.
        assert_eq!(s.overlay.on_resize(6, 20), CURSOR_QUERY);
        assert!(s.overlay.popup().is_none());
        s.shell_writes(b"\r\x1b[JP> gi");
        assert!(
            s.overlay.popup().is_none(),
            "no popup before the terminal answers"
        );
        let out = s.overlay.on_cursor_report(1, 5);
        assert_eq!(
            s.overlay.popup(),
            Some(Rect {
                row: 2,
                col: 3,
                width: 4,
                height: 2
            })
        );
        assert!(s.overlay.engine.asked > asked);
        assert!(String::from_utf8_lossy(&out).contains("<gi>"));
        assert_eq!(s.overlay.mirror().cursor(), (1, 5));
    }

    #[test]
    fn the_popup_is_under_the_prompt_in_a_terminal_that_was_not_empty() {
        let mut s = Session::new(10, 30);
        // What was on the screen before the proxy started; the mirror has
        // not seen it.
        s.terminal.process(b"old 1\r\nold 2\r\nold 3\r\n");
        assert_eq!(s.overlay.ask_cursor(), CURSOR_QUERY);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        assert!(
            s.overlay.popup().is_none(),
            "no popup before the terminal answers"
        );
        let out = s.overlay.on_cursor_report(3, 0);
        s.terminal.process(&out);
        assert_eq!(s.screen(), "old 1\nold 2\nold 3\nP> gi\n   <gi>\n   ====");
        assert_eq!(s.terminal.screen().cursor_position(), (3, 5));
        s.shell_writes(&report(b"idle"));
        assert_eq!(s.screen(), "old 1\nold 2\nold 3\nP> gi");
    }

    /// What the adapter writes to hand over a frame the engine rendered.
    fn handed(row: u16, height: u16, scrolled: u16, popup: &str) -> Vec<u8> {
        let mut bytes = report(format!("frame-begin;{row};{height};{scrolled}").as_bytes());
        bytes.extend(popup.as_bytes());
        bytes.extend(report(b"frame-end"));
        bytes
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
    fn a_handed_frame_is_shown_and_stays_out_of_the_mirror() {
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
    fn a_handed_frame_that_scrolled_moves_the_mirror_once() {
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
    fn a_handed_frame_goes_when_the_line_moves_or_the_terminal_changes() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&handed(2, 1, 0, "\x1b[3;4H[git]\x1b[2;5H"));
        assert!(s.overlay.popup().is_some());
        // The screen is cleared: the line is on another row now.
        s.shell_writes(b"\x1b[H\x1b[2JP> g");
        assert!(s.overlay.popup().is_none());
        assert_eq!(s.screen(), "P> g");
        s.shell_writes(&handed(1, 1, 0, "\x1b[2;4H[git]\x1b[1;5H"));
        assert!(s.overlay.popup().is_some());
        s.overlay.on_resize(8, 20);
        s.overlay.on_cursor_report(0, 4);
        assert!(s.overlay.popup().is_none());
    }

    /// What the adapter writes before a frame to say what it asked for.
    fn request(prefix: &str) -> Vec<u8> {
        report(format!("request\x1f/run/zacrs.sock\x1fpopup_key=7\x1f{prefix}").as_bytes())
    }

    #[test]
    fn the_request_behind_a_frame_is_sent_again_where_the_line_has_moved() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&request("g"));
        s.shell_writes(&handed(2, 1, 0, "\x1b[3;4H[git]\x1b[2;5H"));
        // The frame is up: nothing to ask.
        assert!(!s.overlay.replay_pending());
        // A widget clears the screen without telling the adapter.
        s.shell_writes(b"\x1b[H\x1b[2JP> g");
        assert!(s.overlay.popup().is_none());
        let (replay, (cursor, size)) = s.overlay.replay_wanted().expect("a request to send");
        assert_eq!(replay.socket, PathBuf::from("/run/zacrs.sock"));
        assert_eq!(replay.options, "popup_key=7");
        assert_eq!(replay.prefix, b"g");
        assert_eq!((cursor, size), ((0, 4), (8, 30)));
        assert_eq!(cursor.1, 4);
        // The same place is not asked about twice, answered or not.
        assert!(s.overlay.replay_wanted().is_none());
        let out = s
            .overlay
            .on_replayed(1, 1, 0, 4, b"\x1b[2;4H[git]\x1b[1;5H".to_vec());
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
        s.shell_writes(&request("gi"));
        s.shell_writes(&handed(2, 1, 0, "\x1b[3;4H[git]\x1b[2;5H"));
        s.shell_writes(b"i");
        for _ in 0..2 {
            s.shell_writes(b"\x1b[H\x1b[2JP> gi");
            let (_, (cursor, _)) = s.overlay.replay_wanted().expect("a request to send");
            assert_eq!(cursor, (0, 4), "one column before the cursor, as at first");
            let frame = b"\x1b[2;4H[git]\x1b[1;5H".to_vec();
            let out = s.overlay.on_replayed(1, 1, 0, cursor.1, frame);
            s.terminal.process(&out);
            assert_eq!(s.terminal.screen().cursor_position(), (0, 5));
            // Moved again, it is asked again the same way.
            s.shell_writes(b"\x1b[H\x1b[2J\r\nP> gi");
            let (_, (cursor, _)) = s.overlay.replay_wanted().expect("a request to send");
            assert_eq!(cursor, (1, 4));
            let out = s.overlay.on_replayed(2, 1, 1, cursor.1, Vec::new());
            s.terminal.process(&out);
        }
    }

    #[test]
    fn a_request_is_sent_again_after_a_resize_once_the_terminal_has_answered() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&request("g"));
        s.shell_writes(&handed(2, 1, 0, "\x1b[3;4H[git]\x1b[2;5H"));
        s.overlay.on_resize(6, 20);
        assert!(!s.overlay.replay_pending(), "the cursor is not known yet");
        s.overlay.on_cursor_report(1, 4);
        let (_, (cursor, size)) = s.overlay.replay_wanted().expect("a request to send");
        assert_eq!((cursor, size), ((1, 4), (6, 20)));
    }

    #[test]
    fn a_request_is_not_sent_again_for_a_line_that_has_changed_or_gone() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"\r\nP> g");
        s.shell_writes(&request("g"));
        s.shell_writes(&handed(2, 1, 0, "\x1b[3;4H[git]\x1b[2;5H"));
        // The line is drawn elsewhere with other text.
        s.shell_writes(b"\x1b[H\x1b[2JP> ls");
        assert!(s.overlay.replay_wanted().is_none());
        // The adapter takes the popup away: the request goes with it.
        s.shell_writes(b"\x1b[H\x1b[2JP> g");
        assert!(s.overlay.replay_pending());
        s.shell_writes(&report(b"clear"));
        assert!(!s.overlay.replay_pending());
        // A frame handed without a request leaves nothing to send again.
        s.shell_writes(&request("g"));
        s.shell_writes(&handed(1, 1, 0, "\x1b[2;4H[git]\x1b[1;5H"));
        s.shell_writes(&handed(1, 1, 0, "\x1b[2;4H[git]\x1b[1;5H"));
        s.shell_writes(b"\x1b[H\x1b[2J\r\nP> g");
        assert!(!s.overlay.replay_pending());
    }

    #[test]
    fn a_terminal_too_narrow_shows_nothing_and_a_wider_one_shows_it_again() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        s.overlay.on_resize(8, 4);
        s.overlay.on_cursor_report(0, 3);
        assert!(s.overlay.popup().is_none());
        s.overlay.on_resize(8, 30);
        s.shell_writes(b"\rP> gi");
        s.overlay.on_cursor_report(0, 5);
        assert!(s.overlay.popup().is_some());
    }

    #[test]
    fn a_terminal_that_does_not_answer_is_not_waited_for_forever() {
        let mut s = Session::new(8, 30);
        s.shell_writes(b"P> ");
        s.types("gi", "gi");
        s.overlay.on_resize(8, 40);
        let out = s.overlay.on_cursor_timeout();
        assert!(String::from_utf8_lossy(&out).contains("<gi>"));
    }

    #[test]
    fn the_terminal_ends_up_the_same_however_the_output_is_cut() {
        let mut stream = b"one\r\ntwo \x1b[32mgreen\x1b[m\r\nP> ".to_vec();
        for (word, echo) in [("g", "g"), ("gi", "i"), ("git", "t")] {
            stream.extend(report(format!("word={word}").as_bytes()));
            stream.extend(echo.as_bytes());
        }
        stream.extend("\r\n\x1b[J日本語 list\x1b[A\x1b[7G".as_bytes());
        stream.extend(report(b"idle"));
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
        }
    }
}
