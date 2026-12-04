//! Experimental: a process between the terminal and the shell that shows the
//! automatic popup itself (issue #246).
//!
//! The shell runs on a pseudo-terminal. Every byte goes through this process
//! in both directions. It sees everything the shell draws and hears about a
//! resize directly, which the adapter inside the shell cannot.
//!
//! The adapter still gathers candidates and has the engine render the popup.
//! Under the proxy it hands the frame over instead of writing it to the
//! terminal; see [`overlay`] for what is done with it and [`stream`] for how
//! the adapter is heard.
//!
//! What this prototype does not do yet: no key is taken from the shell, so
//! the picker draws itself as before; without a daemon the adapter shows no
//! popup. `shell/zsh-autocomplete-rs.proxy.zsh` starts it from `.zshrc`.

pub mod herdr;
pub mod overlay;
pub mod stream;

use crate::protocol::{self, TextOkHeader};
use filedescriptor::{FileDescriptor, POLLIN, POLLOUT, pollfd};
use herdr::Herdr;
use overlay::{EngineFrame, MAX_FRAME, Overlay, Place, Replay};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use rustix::termios;
use signal_hook::consts::{SIGCHLD, SIGHUP, SIGTERM, SIGWINCH};
use std::ffi::OsString;
use std::io::{self, IsTerminal, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::time::{Duration, Instant};

/// Set in the shell's environment to the name of the terminal the proxy made
/// for it. The adapter reports to the proxy only on that terminal: a shell
/// that inherits the variable somewhere else, in a terminal emulator started
/// from this one for example, has nobody listening.
pub const ENV_ACTIVE: &str = "ZACRS_PROXY";
/// Set in the shell's environment to the key the adapter's reports carry.
pub const ENV_KEY: &str = "ZACRS_PROXY_KEY";
/// Set to a file to have the proxy write what it does there.
const ENV_LOG: &str = "ZACRS_PROXY_LOG";
/// How long the proxy waits for the engine to answer a request for the popup
/// again. After this the proxy stops waiting, though a whole reply already
/// there when it looks still counts. The overlay hands over no other request
/// while one is out, so this is also how long a request for a new place waits
/// behind one that will not end. Keys and the shell's output pass on
/// meanwhile.
const REPLAY_TIMEOUT: Duration = Duration::from_secs(5);
/// A reply whose first line is longer than this is not the engine's.
const MAX_HEADER: usize = 4096;
/// Reads of what the shell wrote before the loop looks at anything else.
const READS_PER_TURN: usize = 16;
/// Input for the shell kept while it does not read. Beyond this the terminal
/// is not read either, so that what is typed or pasted waits there.
const MAX_PENDING_INPUT: usize = 64 * 1024;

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

    /// `what` is only worked out when there is a log.
    fn event(&mut self, what: impl FnOnce() -> String, overlay: &Overlay) {
        if let Some(file) = &mut self.0 {
            let mirror = overlay.mirror();
            let _ = writeln!(
                file,
                "{}: size={:?} cursor={:?} before={:?} popup={:?} -> {}",
                what(),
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

/// One end of a pipe a signal handler writes a byte to, so that the loop
/// hears of the signal like of anything else it waits for.
struct Signals {
    reader: UnixStream,
    ids: Vec<signal_hook::SigId>,
}

impl Signals {
    fn on(signals: &[i32]) -> io::Result<Self> {
        let (reader, writer) = UnixStream::pair()?;
        reader.set_nonblocking(true)?;
        writer.set_nonblocking(true)?;
        let ids = signals
            .iter()
            .map(|&signal| signal_hook::low_level::pipe::register(signal, writer.try_clone()?))
            .collect::<io::Result<_>>()?;
        Ok(Self { reader, ids })
    }

    fn drain(&mut self) {
        let mut buffer = [0u8; 64];
        while matches!(self.reader.read(&mut buffer), Ok(n) if n > 0) {}
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        for id in self.ids.drain(..) {
            signal_hook::low_level::unregister(id);
        }
    }
}

fn waiting(fd: &impl AsRawFd, events: i16) -> pollfd {
    pollfd {
        fd: fd.as_raw_fd(),
        events,
        revents: 0,
    }
}

fn poll(fds: &mut [pollfd], timeout: Option<Duration>) -> io::Result<()> {
    // Whole milliseconds, rounded up: rounded down, a wait would end just
    // before its deadline, and the loop would spin until it passed.
    let timeout = timeout.map(|left| Duration::from_millis(left.as_micros().div_ceil(1000) as u64));
    loop {
        match filedescriptor::poll(fds, timeout) {
            Ok(_) => return Ok(()),
            Err(filedescriptor::Error::Poll(err) | filedescriptor::Error::Io(err))
                if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(io::Error::other(err.to_string())),
        }
    }
}

/// Connects to the daemon's socket without waiting. A daemon that has stopped
/// accepting leaves connections queued, and once its queue is full, a plain
/// connect waits until there is room: the proxy would pass nothing on. Reads
/// and writes on the stream do not wait either.
fn connect_at_once(path: &Path) -> io::Result<UnixStream> {
    use rustix::io::{FdFlags, fcntl_setfd, ioctl_fionbio};
    use rustix::net::{
        AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with,
    };
    let socket = socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::empty(),
        None,
    )?;
    fcntl_setfd(&socket, FdFlags::CLOEXEC)?;
    ioctl_fionbio(&socket, true)?;
    // A Unix socket connects or fails at once; it is never in progress.
    connect(&socket, &SocketAddrUnix::new(path)?)?;
    Ok(UnixStream::from(socket))
}

/// A request for the popup again, on its way to the engine, and the answer on
/// its way back. The loop goes on meanwhile.
struct Asking {
    stream: UnixStream,
    request: Vec<u8>,
    /// How much of `request` has gone.
    sent: usize,
    reply: Vec<u8>,
    /// The reply's first line, read, and where the frame after it starts.
    header: Option<(TextOkHeader, usize)>,
    deadline: Instant,
}

impl Asking {
    /// Asks the engine again for the popup behind `replay`, at `cursor` and
    /// `size`.
    fn start(replay: &Replay, (cursor, size): Place, now: Instant) -> io::Result<Self> {
        Ok(Self {
            stream: connect_at_once(&replay.socket)?,
            request: protocol::popup_again_request(&replay.popup_key, cursor, size, &replay.prefix),
            sent: 0,
            reply: Vec::new(),
            header: None,
            deadline: now + REPLAY_TIMEOUT,
        })
    }

    fn events(&self) -> i16 {
        if self.sent < self.request.len() {
            POLLOUT
        } else {
            POLLIN
        }
    }

    /// Goes on with the exchange as far as it can without waiting. `None`
    /// while it is not over; then the engine's frame, or `None` for an
    /// engine with no popup for the request: nothing remembered, or
    /// remembered for other text.
    fn advance(&mut self, now: Instant) -> Option<io::Result<Option<EngineFrame>>> {
        match self.exchange() {
            Ok(None) if now >= self.deadline => Some(Err(io::ErrorKind::TimedOut.into())),
            Ok(None) => None,
            Ok(Some(answer)) => Some(Ok(answer)),
            Err(err) => Some(Err(err)),
        }
    }

    fn exchange(&mut self) -> io::Result<Option<Option<EngineFrame>>> {
        let unfinished = |err: &io::Error| {
            matches!(
                err.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            )
        };
        while self.sent < self.request.len() {
            match self.stream.write(&self.request[self.sent..]) {
                Ok(n) => self.sent += n,
                Err(err) if unfinished(&err) => return Ok(None),
                Err(err) => return Err(err),
            }
        }
        let mut chunk = [0u8; 8192];
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => {
                    self.reply.extend(&chunk[..n]);
                    if let Some(answer) = self.answer() {
                        return Ok(Some(answer));
                    }
                }
                Err(err) if unfinished(&err) => return Ok(None),
                Err(err) => return Err(err),
            }
        }
    }

    /// The answer, once the reply holds all of it.
    fn answer(&mut self) -> Option<Option<EngineFrame>> {
        if self.header.is_none() {
            match self.reply.iter().position(|&byte| byte == b'\n') {
                Some(end) => {
                    match TextOkHeader::parse(&String::from_utf8_lossy(&self.reply[..end])) {
                        Some(parsed) if parsed.tty_len <= MAX_FRAME => {
                            self.header = Some((parsed, end + 1));
                        }
                        _ => return Some(None),
                    }
                }
                None if self.reply.len() > MAX_HEADER => return Some(None),
                None => return None,
            }
        }
        let (header, start) = self.header?;
        let end = start + header.tty_len;
        (self.reply.len() >= end).then(|| {
            Some(EngineFrame {
                row: header.popup_row,
                height: header.popup_height,
                cursor_row: header.cursor_row,
                bytes: self.reply[start..end].to_vec(),
            })
        })
    }
}

fn exec_shell(shell: &[OsString]) -> io::Error {
    std::process::Command::new(&shell[0])
        .args(&shell[1..])
        .exec()
}

/// Whether this process is the shell's side of a proxy already: started on
/// the very terminal a proxy made.
fn under_a_proxy() -> bool {
    use std::os::unix::fs::MetadataExt;
    let Some(made) = std::env::var_os(ENV_ACTIVE) else {
        return false;
    };
    let device = |path: &Path| std::fs::metadata(path).map(|file| file.rdev());
    matches!(
        (device(Path::new(&made)), device(Path::new("/dev/stdin"))),
        (Ok(made), Ok(own)) if made == own
    )
}

/// A key for the reports to the proxy that nothing else on the terminal knows.
fn new_key() -> io::Result<String> {
    let mut bytes = [0u8; 8];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Gives the shell's terminal the settings of the one the proxy runs on, so
/// that what the user set there, such as the interrupt key, still holds.
fn copy_settings(settings: &termios::Termios, tty: &Path) -> io::Result<()> {
    let slave = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(tty)?;
    termios::tcsetattr(&slave, termios::OptionalActions::Now, settings)?;
    Ok(())
}

/// Runs `shell` under the proxy and returns its exit status. The status is
/// also written to `done_file` when the proxy ends in order: whoever started
/// the proxy can then tell a shell that exited from a proxy that died, which
/// an exit status alone does not say.
pub fn run(shell: Vec<OsString>, done_file: Option<&Path>) -> io::Result<i32> {
    let shell = if shell.is_empty() {
        vec![std::env::var_os("SHELL").unwrap_or_else(|| "sh".into())]
    } else {
        shell
    };
    // Without a terminal on both sides, or inside another proxy, there is
    // nothing to draw on: be the shell.
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() || under_a_proxy() {
        return Err(exec_shell(&shell));
    }

    let settings = termios::tcgetattr(io::stdin()).ok();
    let (cols, rows) = crossterm::terminal::size()?;
    let pty = native_pty_system()
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(io::Error::other)?;
    let tty = pty
        .master
        .tty_name()
        .ok_or_else(|| io::Error::other("the pty has no name"))?;
    if let Some(settings) = &settings {
        // Without them the shell still runs, on the system's defaults.
        let _ = copy_settings(settings, &tty);
    }
    let key = new_key()?;
    let mut command = CommandBuilder::from_argv(shell);
    command.env(ENV_ACTIVE, &tty);
    command.env(ENV_KEY, &key);
    if let Ok(dir) = std::env::current_dir() {
        command.cwd(dir);
    }
    let mut child = pty.slave.spawn_command(command).map_err(io::Error::other)?;
    drop(pty.slave);

    let master_fd = pty
        .master
        .as_raw_fd()
        .ok_or_else(|| io::Error::other("the pty has no file descriptor"))?;
    // Not blocking: a shell that does not read must not keep the proxy from
    // reading what the shell writes, or each waits for the other.
    let mut shell_io = FileDescriptor::dup(&master_fd).map_err(io::Error::other)?;
    shell_io.set_non_blocking(true).map_err(io::Error::other)?;
    let mut from_terminal = FileDescriptor::dup(&io::stdin()).map_err(io::Error::other)?;
    let mut to_terminal = FileDescriptor::dup(&io::stdout()).map_err(io::Error::other)?;

    let mut resized = Signals::on(&[SIGWINCH])?;
    let mut child_changed = Signals::on(&[SIGCHLD])?;
    // Asked to end: leave the loop, so that the terminal is put back.
    let stopped = Signals::on(&[SIGTERM, SIGHUP])?;

    let mut overlay = Overlay::new(rows, cols, key.as_bytes(), Instant::now());
    // A workaround for herdr; nothing elsewhere.
    let mut herdr = Herdr::inside(child.process_id());
    let raw = RawMode::enable()?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut log = Log::open();
    // Input the shell has not taken yet.
    let mut pending: Vec<u8> = Vec::new();
    // The terminal is not empty and its cursor is not at the top when the
    // proxy starts. Ask where it is before anything is drawn.
    to_terminal.write_all(&overlay.ask_cursor(Instant::now()))?;
    let mut exited = None;
    // The request for the popup again whose exchange with the engine has not
    // ended. The overlay is told whether there is one, and hands over no
    // other until it ends.
    let mut asking: Option<Asking> = None;

    let result: io::Result<Ended> = (|| {
        loop {
            let shell_events = if pending.is_empty() {
                POLLIN
            } else {
                POLLIN | POLLOUT
            };
            // With too much kept for the shell, leave the rest in the
            // terminal until the shell has read.
            let terminal_events = if pending.len() < MAX_PENDING_INPUT {
                POLLIN
            } else {
                0
            };
            let mut fds = [
                waiting(&shell_io, shell_events),
                waiting(&from_terminal, terminal_events),
                waiting(&resized.reader, POLLIN),
                waiting(&child_changed.reader, POLLIN),
                waiting(&stopped.reader, POLLIN),
                // poll(2) passes over a negative descriptor.
                asking.as_ref().map_or(
                    pollfd {
                        fd: -1,
                        events: 0,
                        revents: 0,
                    },
                    |asking| waiting(&asking.stream, asking.events()),
                ),
            ];
            let now = Instant::now();
            let timeout = [
                overlay
                    .next_deadline(asking.is_some())
                    .map(|at| at.saturating_duration_since(now)),
                asking
                    .as_ref()
                    .map(|asking| asking.deadline.saturating_duration_since(now)),
                herdr.as_ref().map(Herdr::wait),
            ]
            .into_iter()
            .flatten()
            .min();
            poll(&mut fds, timeout)?;
            let [
                shell_fd,
                terminal_fd,
                resized_fd,
                child_fd,
                stopped_fd,
                asking_fd,
            ] = fds;

            if stopped_fd.revents != 0 {
                return Ok(Ended::Stopped);
            }

            if resized_fd.revents != 0 {
                resized.drain();
                let (cols, rows) = crossterm::terminal::size()?;
                pty.master
                    .resize(PtySize {
                        rows,
                        cols,
                        pixel_width: 0,
                        pixel_height: 0,
                    })
                    .map_err(io::Error::other)?;
                to_terminal.write_all(&overlay.on_resize(rows, cols, Instant::now()))?;
                log.event(|| format!("resize to {rows}x{cols}"), &overlay);
            }

            if terminal_fd.revents != 0 {
                let n = from_terminal.read(&mut buffer)?;
                if n == 0 {
                    // The terminal has gone.
                    return Ok(Ended::Stopped);
                }
                let input = overlay.on_input(&buffer[..n], Instant::now());
                to_terminal.write_all(&input.terminal)?;
                pending.extend(input.shell);
                if let Some(answered) = overlay.take_answered() {
                    log.event(|| answered.to_string(), &overlay);
                }
            }

            // After the shell has exited, read what it left and go: whatever
            // else holds its terminal open is not waited for.
            if child_fd.revents != 0 {
                child_changed.drain();
                exited = child.try_wait()?;
            }

            if shell_fd.revents & !POLLOUT != 0 || exited.is_some() {
                for turn in 0.. {
                    match shell_io.read(&mut buffer) {
                        // The shell and everything else on the pty has gone.
                        Ok(0) => return Ok(Ended::Shell),
                        Err(err) if err.raw_os_error() == Some(libc::EIO) => {
                            return Ok(Ended::Shell);
                        }
                        Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                        Err(err) => return Err(err),
                        Ok(n) => {
                            let output = overlay.on_output(&buffer[..n], Instant::now());
                            to_terminal.write_all(&output.terminal)?;
                            pending.extend(output.shell);
                            log.event(
                                || format!("output {:?}", String::from_utf8_lossy(&buffer[..n])),
                                &overlay,
                            );
                        }
                    }
                    if exited.is_none() && turn + 1 >= READS_PER_TURN {
                        break;
                    }
                }
                if exited.is_some() {
                    return Ok(Ended::Shell);
                }
            }

            // The exchange with the engine ends before the tick, which draws
            // the frame it brings if the line can take it, and may hand the
            // next request over at once.
            let mut exchanged = None;
            if let Some(request) = &mut asking
                && (asking_fd.revents != 0 || Instant::now() >= request.deadline)
                && let Some(answer) = request.advance(Instant::now())
            {
                asking = None;
                exchanged = Some(match answer {
                    Ok(Some(frame)) => {
                        overlay.on_replayed(frame);
                        "the engine answered"
                    }
                    Ok(None) => "the engine answered: no popup",
                    Err(_) => "the engine did not answer",
                });
            }

            let tick = overlay.on_tick(Instant::now(), asking.is_some());
            to_terminal.write_all(&tick.output.terminal)?;
            pending.extend(tick.output.shell);
            // Logged after the tick, to say what came of the answer.
            if let Some(event) = exchanged {
                log.event(|| event.into(), &overlay);
            }
            for event in tick.events {
                log.event(|| event.into(), &overlay);
            }

            if !pending.is_empty() {
                match shell_io.write(&pending) {
                    Ok(n) => drop(pending.drain(..n)),
                    Err(err)
                        if matches!(
                            err.kind(),
                            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                        ) => {}
                    Err(err) if err.raw_os_error() == Some(libc::EIO) => return Ok(Ended::Shell),
                    Err(err) => return Err(err),
                }
            }

            // Keys are written to the shell, as far as it takes them, before
            // the proxy connects to the engine.
            if let Some((request, place)) = tick.request {
                asking = Asking::start(&request, place, Instant::now()).ok();
                let failed = if asking.is_none() {
                    ": no connection"
                } else {
                    ""
                };
                log.event(
                    || format!("asked the engine again for {place:?}{failed}"),
                    &overlay,
                );
            }

            if let Some(herdr) = &mut herdr
                && let Some(news) = herdr.update(|| pty.master.process_group_leader())
            {
                log.event(|| news, &overlay);
            }
        }
    })();

    // herdr's stand-in goes with the proxy.
    drop(herdr);
    drop(raw);
    let ended = result?;
    // Closing the proxy's side hangs up the terminal of a shell still there.
    drop(shell_io);
    drop(pty.master);
    if ended == Ended::Stopped {
        // The shell is hung up and left to go. One that ignores the hangup
        // is not waited for, and with no status written, the shell that
        // waits for the proxy goes on without it.
        return Ok(1);
    }
    let status = match exited {
        Some(status) => status,
        None => child.wait()?,
    };
    let code = i32::try_from(status.exit_code()).unwrap_or(1);
    if let Some(done_file) = done_file {
        write_done_file(done_file, code)?;
    }
    Ok(code)
}

/// Why the proxy's loop ended.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// The shell and whatever else had its terminal open have gone.
    Shell,
    /// The proxy was asked to end, or its terminal has gone.
    Stopped,
}

/// Writes the shell's exit status, a line, to what the waiting shell reads:
/// a pipe, as `/dev/fd/3`.
fn write_done_file(path: &Path, code: i32) -> io::Result<()> {
    let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
    file.write_all(format!("{code}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    const PLACE: Place = ((5, 2), (24, 80));

    fn replay_at(socket: &Path) -> Replay {
        Replay {
            socket: socket.to_path_buf(),
            popup_key: "77".to_string(),
            prefix: b"gi".to_vec(),
        }
    }

    /// Goes on with the exchange until it is over, waiting as the loop does.
    fn finish(asking: &mut Asking) -> io::Result<Option<EngineFrame>> {
        loop {
            let mut fds = [waiting(&asking.stream, asking.events())];
            let left = asking.deadline.saturating_duration_since(Instant::now());
            poll(&mut fds, Some(left))?;
            if let Some(answer) = asking.advance(Instant::now()) {
                return answer;
            }
        }
    }

    #[test]
    fn an_engine_that_does_not_answer_holds_nothing_up() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        // It takes the connection, but never reads or answers.
        let _engine = UnixListener::bind(&socket).unwrap();
        let now = Instant::now();
        let mut asking = Asking::start(&replay_at(&socket), PLACE, now).unwrap();
        assert!(asking.advance(now).is_none());
        assert!(
            now.elapsed() < Duration::from_millis(100),
            "{:?}",
            now.elapsed()
        );
        // A busy engine is still waited for a second in.
        assert!(asking.advance(now + Duration::from_secs(1)).is_none());
        match asking.advance(now + REPLAY_TIMEOUT) {
            Some(Err(err)) => assert_eq!(err.kind(), io::ErrorKind::TimedOut),
            other => panic!("not over at its deadline: {other:?}"),
        }
    }

    #[test]
    fn the_engines_answer_is_read_however_it_is_cut() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        let popup: &[u8] = b"[git]\x1b[1;5H";
        let header = format!(
            "OK popup_row=6 popup_height=1 cursor_row=5 tty_len={}\n",
            popup.len()
        );
        // A frame in pieces, an engine with nothing for the text, and one that
        // hangs up halfway.
        let replies: Vec<Vec<Vec<u8>>> = vec![
            vec![
                header.as_bytes()[..10].to_vec(),
                header.as_bytes()[10..].to_vec(),
                popup[..3].to_vec(),
                popup[3..].to_vec(),
            ],
            vec![b"EMPTY\n".to_vec()],
            vec![header.as_bytes()[..10].to_vec()],
        ];
        let engine = std::thread::spawn(move || {
            let mut requests = Vec::new();
            for reply in replies {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut byte = [0u8; 1];
                while !request.ends_with(b"END\n") {
                    stream.read_exact(&mut byte).unwrap();
                    request.push(byte[0]);
                }
                requests.push(request);
                for part in reply {
                    stream.write_all(&part).unwrap();
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
            requests
        });
        let replay = replay_at(&socket);
        let ask = || finish(&mut Asking::start(&replay, PLACE, Instant::now()).unwrap());
        let frame = ask().unwrap().expect("a frame");
        assert_eq!(
            (
                frame.row,
                frame.height,
                frame.cursor_row,
                frame.bytes.as_slice()
            ),
            (6, 1, 5, popup)
        );
        assert!(ask().unwrap().is_none());
        assert_eq!(ask().unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        let expected = protocol::popup_again_request("77", PLACE.0, PLACE.1, b"gi");
        for request in engine.join().unwrap() {
            assert_eq!(request, expected);
        }
    }
}
