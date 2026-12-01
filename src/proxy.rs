//! Experimental: a process between the terminal and the shell that draws the
//! automatic popup itself (issue #246).
//!
//! The shell runs on a pseudo-terminal. Every byte goes through this process
//! in both directions. It sees everything the shell draws and hears about a
//! resize directly, which the adapter inside the shell cannot.
//!
//! What this prototype does not do yet: it is started by hand, not from the
//! shell's startup files; candidates are command names read from `PATH`, not
//! gathered by the adapter; no key is taken from the shell.

pub mod overlay;
pub mod stream;

use crate::app::App;
use crate::candidate::Candidate;
use crate::config::{Config, Theme};
use crate::fuzzy::FuzzyMatcher;
use crate::ui;
use filedescriptor::{FileDescriptor, POLLIN, pollfd};
use overlay::{Engine, Frame, Overlay, Rect, Replay};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use signal_hook::consts::SIGWINCH;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, IsTerminal, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::time::{Duration, Instant};

/// Set in the shell's environment, so that a shell inside does not start
/// another proxy and the adapter knows whom it reports to.
pub const ENV_ACTIVE: &str = "ZACRS_PROXY";
/// How long the terminal has to say where its cursor is after a resize.
const CURSOR_REPLY_TIMEOUT: Duration = Duration::from_millis(300);
/// How long the shell has to be quiet before a request is sent again for a
/// popup that went when its line moved.
const REPLAY_QUIET: Duration = Duration::from_millis(30);
/// How long the engine has to answer a request sent again. The proxy passes
/// nothing on while it waits.
const REPLAY_TIMEOUT: Duration = Duration::from_millis(200);
/// A frame larger than this is not read.
const MAX_FRAME: usize = 2 * 1024 * 1024;
/// Candidates handed to the engine for one word at most.
const MAX_CANDIDATES: usize = 2000;

/// Stand-in for the adapter's gathering: the names of the files in `PATH`.
struct PathCommands {
    names: Vec<String>,
}

impl PathCommands {
    fn load() -> Self {
        let mut names: Vec<String> = std::env::var_os("PATH")
            .iter()
            .flat_map(std::env::split_paths)
            .filter_map(|dir| std::fs::read_dir(dir).ok())
            .flatten()
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .collect();
        names.sort_unstable();
        names.dedup();
        Self { names }
    }

    /// The engine expects candidates the source has already narrowed to the
    /// word, as native completion does.
    fn starting_with(&self, word: &str) -> Vec<Candidate> {
        let from = self.names.partition_point(|name| name.as_str() < word);
        self.names[from..]
            .iter()
            .take_while(|name| name.starts_with(word))
            .take(MAX_CANDIDATES)
            .map(|name| Candidate::parse_line(&format!("{name}\t\tcommand")))
            .collect()
    }
}

/// The engine's own popup, decided and rendered as it is for the adapter.
struct PopupEngine {
    commands: PathCommands,
    theme: Theme,
    max_rows: usize,
    fuzzy: Option<FuzzyMatcher>,
}

impl Engine for PopupEngine {
    fn frame(
        &mut self,
        word: &str,
        (row, col): (u16, u16),
        (rows, cols): (u16, u16),
    ) -> Option<Frame> {
        if !ui::popup::is_safe_prefix(word) {
            return None;
        }
        let candidates = self.commands.starting_with(word);
        if candidates.is_empty() {
            return None;
        }
        let mut app = App::new_with_matcher(
            candidates,
            word.to_string(),
            row,
            col,
            cols,
            rows,
            self.fuzzy.take().unwrap_or_default(),
        )
        .with_max_rows(self.max_rows);
        let frame = (|| {
            if app.filtered_indices().is_empty() || !app.popup_fits() {
                return None;
            }
            let (_, scroll) = ui::render::scroll_for_popup(&mut app);
            let (bytes, popup) = ui::render::render_popup_to_bytes(&app, &self.theme).ok()?;
            Some(Frame {
                scroll,
                bytes,
                rect: Rect {
                    row: popup.row,
                    col: popup.col,
                    width: popup.width,
                    height: popup.height,
                },
            })
        })();
        self.fuzzy = Some(app.take_fuzzy());
        frame
    }
}

/// Set to a file to have the proxy write what it does there.
const ENV_LOG: &str = "ZACRS_PROXY_LOG";

struct Log(Option<std::fs::File>);

impl Log {
    fn open() -> Self {
        Self(std::env::var_os(ENV_LOG).and_then(|path| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .ok()
        }))
    }

    fn event<E: Engine>(&mut self, what: &str, overlay: &Overlay<E>) {
        if let Some(file) = &mut self.0 {
            let mirror = overlay.mirror();
            let _ = writeln!(
                file,
                "{what}: size={:?} cursor={:?} before={:?} popup={:?} -> {}",
                mirror.size(),
                mirror.cursor(),
                mirror.text_before_cursor(),
                overlay.popup(),
                overlay.outcome(),
            );
        }
    }
}

/// Puts the terminal back out of raw mode however the proxy ends.
struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        crossterm::terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

fn readable(fd: &impl AsRawFd) -> pollfd {
    pollfd {
        fd: fd.as_raw_fd(),
        events: POLLIN,
        revents: 0,
    }
}

fn poll(fds: &mut [pollfd], timeout: Option<Duration>) -> io::Result<()> {
    loop {
        match filedescriptor::poll(fds, timeout) {
            Ok(_) => return Ok(()),
            Err(filedescriptor::Error::Poll(err) | filedescriptor::Error::Io(err))
                if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(io::Error::other(err.to_string())),
        }
    }
}

/// A frame from the engine: the popup's row and height, the cursor row after
/// any scrolling, and the bytes.
type EngineFrame = (u16, u16, u16, Vec<u8>);

/// Sends the adapter's request to the engine again, without candidates, for
/// `cursor` and `size`. `None` is an engine with no popup for it: nothing
/// remembered, or nothing matching.
fn replay(
    replay: &Replay,
    cursor: (u16, u16),
    size: (u16, u16),
) -> io::Result<Option<EngineFrame>> {
    let stream = UnixStream::connect(&replay.socket)?;
    stream.set_read_timeout(Some(REPLAY_TIMEOUT))?;
    stream.set_write_timeout(Some(REPLAY_TIMEOUT))?;
    let mut request = format!(
        "render {} {} {} {} popup_again=1",
        cursor.0, cursor.1, size.1, size.0
    );
    if !replay.options.is_empty() {
        request.push(' ');
        request.push_str(&replay.options);
    }
    let mut request = request.into_bytes();
    request.push(b'\n');
    request.extend(&replay.prefix);
    request.extend(b"\nEND\n");
    (&stream).write_all(&request)?;
    let mut reader = BufReader::new(&stream);
    let mut header = String::new();
    reader.read_line(&mut header)?;
    let Some((row, height, cursor_row, length)) = parse_frame_header(&header) else {
        return Ok(None);
    };
    let mut bytes = vec![0; length];
    reader.read_exact(&mut bytes)?;
    Ok(Some((row, height, cursor_row, bytes)))
}

/// Reads `OK popup_row=.. popup_height=.. cursor_row=.. tty_len=..`.
fn parse_frame_header(header: &str) -> Option<(u16, u16, u16, usize)> {
    let mut tokens = header.split_whitespace();
    if tokens.next()? != "OK" {
        return None;
    }
    let (mut row, mut height, mut cursor_row, mut length) = (None, None, None, None);
    for token in tokens {
        match token.split_once('=')? {
            ("popup_row", value) => row = value.parse().ok(),
            ("popup_height", value) => height = value.parse().ok(),
            ("cursor_row", value) => cursor_row = value.parse().ok(),
            ("tty_len", value) => length = value.parse().ok().filter(|&n| n <= MAX_FRAME),
            _ => {}
        }
    }
    Some((row?, height?, cursor_row?, length?))
}

/// Finds the terminal's answer to a cursor question, `ESC [ row ; col R`, and
/// returns where it is and the zero-based position it gives.
fn find_cursor_report(input: &[u8]) -> Option<(std::ops::Range<usize>, (u16, u16))> {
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

fn exec_shell(shell: &[OsString]) -> io::Error {
    std::process::Command::new(&shell[0])
        .args(&shell[1..])
        .exec()
}

/// Runs `shell` under the proxy and returns its exit status.
pub fn run(shell: Vec<OsString>, config: &Config) -> io::Result<i32> {
    let shell = if shell.is_empty() {
        vec![std::env::var_os("SHELL").unwrap_or_else(|| "sh".into())]
    } else {
        shell
    };
    // Without a terminal on both sides, or inside another proxy, there is
    // nothing to draw on: be the shell.
    if !io::stdin().is_terminal()
        || !io::stdout().is_terminal()
        || std::env::var_os(ENV_ACTIVE).is_some()
    {
        return Err(exec_shell(&shell));
    }

    let (cols, rows) = crossterm::terminal::size()?;
    let pty = native_pty_system()
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(io::Error::other)?;
    let mut command = CommandBuilder::from_argv(shell);
    command.env(ENV_ACTIVE, "1");
    if let Ok(dir) = std::env::current_dir() {
        command.cwd(dir);
    }
    let mut child = pty.slave.spawn_command(command).map_err(io::Error::other)?;
    drop(pty.slave);

    let master_fd = pty
        .master
        .as_raw_fd()
        .ok_or_else(|| io::Error::other("the pty has no file descriptor"))?;
    let mut from_shell = FileDescriptor::dup(&master_fd).map_err(io::Error::other)?;
    let mut to_shell = pty.master.take_writer().map_err(io::Error::other)?;
    let mut from_terminal = FileDescriptor::dup(&io::stdin()).map_err(io::Error::other)?;
    let mut to_terminal = FileDescriptor::dup(&io::stdout()).map_err(io::Error::other)?;

    let (mut resized, resize_writer) = UnixStream::pair()?;
    resized.set_nonblocking(true)?;
    resize_writer.set_nonblocking(true)?;
    let resize_signal = signal_hook::low_level::pipe::register(SIGWINCH, resize_writer)?;

    let engine = PopupEngine {
        commands: PathCommands::load(),
        theme: config.theme(),
        max_rows: config.max_rows,
        fuzzy: None,
    };
    let mut overlay = Overlay::new(engine, rows, cols);
    let raw = RawMode::enable()?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut log = Log::open();
    // The terminal is not empty and its cursor is not at the top when the
    // proxy starts. Ask where it is before anything is drawn.
    to_terminal.write_all(&overlay.ask_cursor())?;
    let mut cursor_asked = Some(Instant::now());
    // Questions the terminal has not answered yet. Two resizes in a row ask
    // twice, and every answer has to be kept from the shell.
    let mut cursor_questions = 1usize;
    // When the shell last wrote or the screen last changed.
    let mut quiet_since = Instant::now();

    let result: io::Result<()> = (|| {
        loop {
            let mut fds = [
                readable(&from_shell),
                readable(&from_terminal),
                readable(&resized),
            ];
            let cursor_wait =
                cursor_asked.map(|at| CURSOR_REPLY_TIMEOUT.saturating_sub(at.elapsed()));
            let replay_wait = overlay
                .replay_pending()
                .then(|| REPLAY_QUIET.saturating_sub(quiet_since.elapsed()));
            let timeout = match (cursor_wait, replay_wait) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
            poll(&mut fds, timeout)?;
            if fds[0].revents != 0 || fds[2].revents != 0 {
                quiet_since = Instant::now();
            }

            if fds[2].revents != 0 {
                while matches!(resized.read(&mut buffer), Ok(n) if n > 0) {}
                let (cols, rows) = crossterm::terminal::size()?;
                pty.master
                    .resize(PtySize {
                        rows,
                        cols,
                        pixel_width: 0,
                        pixel_height: 0,
                    })
                    .map_err(io::Error::other)?;
                to_terminal.write_all(&overlay.on_resize(rows, cols))?;
                cursor_asked = Some(Instant::now());
                cursor_questions += 1;
                log.event(&format!("resize to {rows}x{cols}"), &overlay);
            }

            if fds[1].revents != 0 {
                let n = from_terminal.read(&mut buffer)?;
                if n == 0 {
                    return Ok(());
                }
                let mut input = &buffer[..n];
                while cursor_questions > 0
                    && let Some((range, (row, col))) = find_cursor_report(input)
                {
                    // Keys typed around the answer go on to the shell in order.
                    to_shell.write_all(&input[..range.start])?;
                    input = &input[range.end..];
                    cursor_questions -= 1;
                    if cursor_questions == 0 {
                        // Only the answer to the last question is about the
                        // size the mirror has now.
                        to_terminal.write_all(&overlay.on_cursor_report(row, col))?;
                        cursor_asked = None;
                        log.event(&format!("terminal cursor {row},{col}"), &overlay);
                    }
                }
                to_shell.write_all(input)?;
                to_shell.flush()?;
            }

            if fds[0].revents != 0 {
                match from_shell.read(&mut buffer) {
                    // The shell and everything else on the pty has gone.
                    Ok(0) => return Ok(()),
                    Err(err) if err.raw_os_error() == Some(libc::EIO) => return Ok(()),
                    Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
                    Err(err) => return Err(err),
                    Ok(n) => {
                        let output = overlay.on_output(&buffer[..n]);
                        to_terminal.write_all(&output.terminal)?;
                        if !output.shell.is_empty() {
                            to_shell.write_all(&output.shell)?;
                            to_shell.flush()?;
                        }
                        log.event(
                            &format!("output {:?}", String::from_utf8_lossy(&buffer[..n])),
                            &overlay,
                        );
                    }
                }
            }

            if cursor_asked.is_some_and(|at| at.elapsed() >= CURSOR_REPLY_TIMEOUT) {
                to_terminal.write_all(&overlay.on_cursor_timeout())?;
                cursor_asked = None;
                cursor_questions = 0;
                log.event("no answer from the terminal", &overlay);
            }

            if quiet_since.elapsed() >= REPLAY_QUIET
                && let Some((request, (cursor, size))) = overlay.replay_wanted()
            {
                let event = match replay(&request, cursor, size) {
                    Ok(Some((row, height, cursor_row, bytes))) => {
                        to_terminal.write_all(
                            &overlay.on_replayed(row, height, cursor_row, cursor.1, bytes),
                        )?;
                        "asked the engine again"
                    }
                    Ok(None) => "asked the engine again: no popup",
                    Err(_) => "asked the engine again: no answer",
                };
                log.event(event, &overlay);
            }
        }
    })();

    signal_hook::low_level::unregister(resize_signal);
    drop(raw);
    result?;
    let status = child.wait()?;
    Ok(i32::try_from(status.exit_code()).unwrap_or(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_report_is_found_among_keys() {
        let (range, position) = find_cursor_report(b"ab\x1b[12;34Rcd").unwrap();
        assert_eq!(range, 2..10);
        assert_eq!(position, (11, 33));
    }

    #[test]
    fn keys_that_look_alike_are_not_a_cursor_report() {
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
    fn a_frame_header_gives_the_place_and_the_length() {
        let header = "OK popup_row=5 popup_height=3 cursor_row=4 tty_len=120\n";
        assert_eq!(parse_frame_header(header), Some((5, 3, 4, 120)));
        for header in ["EMPTY\n", "CACHE_MISS\n", "OK popup_row=5 tty_len=1\n", ""] {
            assert_eq!(parse_frame_header(header), None, "{header:?}");
        }
    }

    #[test]
    fn candidates_are_the_names_starting_with_the_word() {
        let commands = PathCommands {
            names: ["cargo", "cat", "git", "gitk", "gzip"]
                .map(String::from)
                .to_vec(),
        };
        let texts = |word| -> Vec<String> {
            commands
                .starting_with(word)
                .into_iter()
                .map(|c| c.text)
                .collect()
        };
        assert_eq!(texts("gi"), ["git", "gitk"]);
        assert_eq!(texts("ca"), ["cargo", "cat"]);
        assert!(texts("x").is_empty());
    }
}
