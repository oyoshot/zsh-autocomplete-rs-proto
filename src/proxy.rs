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
use overlay::{EngineFrame, MAX_FRAME, Overlay, Replay};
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
/// popup that went when its line moved.
const REPLAY_QUIET: Duration = Duration::from_millis(30);
/// How long the engine has to answer a request sent again. The proxy passes
/// nothing on while it waits.
const REPLAY_TIMEOUT: Duration = Duration::from_millis(200);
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
/// connect waits until there is room: the proxy would pass nothing on.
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
    ioctl_fionbio(&socket, false)?;
    Ok(UnixStream::from(socket))
}

/// Asks the engine again for the popup behind `replay`, at `cursor` and
/// `size`. `None` is an engine with no popup for it: nothing remembered, or
/// remembered for other text.
fn replay(
    replay: &Replay,
    cursor: (u16, u16),
    size: (u16, u16),
) -> io::Result<Option<EngineFrame>> {
    let deadline = Instant::now() + REPLAY_TIMEOUT;
    let mut stream = connect_at_once(&replay.socket)?;
    stream.set_write_timeout(Some(REPLAY_TIMEOUT))?;
    stream.write_all(&protocol::popup_again_request(
        &replay.popup_key,
        cursor,
        size,
        &replay.prefix,
    ))?;

    // The whole reply has one deadline, however it is cut into reads.
    let mut reply = Vec::new();
    let mut chunk = [0u8; 8192];
    let mut header: Option<(TextOkHeader, usize)> = None;
    loop {
        if header.is_none() {
            match reply.iter().position(|&byte| byte == b'\n') {
                Some(end) => {
                    let line = String::from_utf8_lossy(&reply[..end]);
                    match TextOkHeader::parse(&line) {
                        Some(parsed) if parsed.tty_len <= MAX_FRAME => {
                            header = Some((parsed, end + 1));
                        }
                        _ => return Ok(None),
                    }
                }
                None if reply.len() > MAX_HEADER => return Ok(None),
                None => {}
            }
        }
        if let Some((header, start)) = header
            && reply.len() >= start + header.tty_len
        {
            reply.truncate(start + header.tty_len);
            reply.drain(..start);
            return Ok(Some(EngineFrame {
                row: header.popup_row,
                height: header.popup_height,
                cursor_row: header.cursor_row,
                bytes: reply,
            }));
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        stream.set_read_timeout(Some(left))?;
        match stream.read(&mut chunk)? {
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            n => reply.extend(&chunk[..n]),
        }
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

/// A key for the adapter's reports that nothing else on the terminal knows.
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

    let mut overlay = Overlay::new(rows, cols, key.as_bytes());
    // A workaround for herdr; nothing elsewhere.
    let mut herdr = Herdr::inside(child.process_id());
    let raw = RawMode::enable()?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut log = Log::open();
    // Input the shell has not taken yet.
    let mut pending: Vec<u8> = Vec::new();
    // The terminal is not empty and its cursor is not at the top when the
    // proxy starts. Ask where it is before anything is drawn.
    to_terminal.write_all(&overlay.ask_cursor())?;
    let mut cursor_asked: Option<Instant> = None;
    let mut cursor_late: Option<Instant> = None;
    let mut input_held: Option<Instant> = None;
    // The count of popups drawn and removed, and when it last changed.
    let mut touched: (u64, Instant) = (0, Instant::now());
    // When the shell last wrote or the screen last changed.
    let mut quiet_since = Instant::now();
    let mut exited = None;
    // When a frame was seen to start whose end mark has not come.
    let mut frame_since: Option<Instant> = None;

    let result: io::Result<Ended> = (|| {
        loop {
            if overlay.awaiting_cursor() {
                cursor_asked.get_or_insert_with(Instant::now);
            } else {
                cursor_asked = None;
            }
            if overlay.frame_open() {
                frame_since.get_or_insert_with(Instant::now);
            } else {
                frame_since = None;
            }
            if touched.0 != overlay.touches() {
                touched = (overlay.touches(), Instant::now());
            }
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
            ];
            let timeout = [
                cursor_asked.map(|at| CURSOR_REPLY_TIMEOUT.saturating_sub(at.elapsed())),
                cursor_late.map(|at| CURSOR_REPLY_LATE.saturating_sub(at.elapsed())),
                input_held.map(|at| INPUT_HELD.saturating_sub(at.elapsed())),
                frame_since.map(|at| FRAME_LATE.saturating_sub(at.elapsed())),
                herdr.as_ref().map(Herdr::wait),
                overlay
                    .replay_pending()
                    .then(|| REPLAY_QUIET.saturating_sub(quiet_since.elapsed())),
            ]
            .into_iter()
            .flatten()
            .min();
            poll(&mut fds, timeout)?;
            let [shell_fd, terminal_fd, resized_fd, child_fd, stopped_fd] = fds;
            if shell_fd.revents & POLLIN != 0 || resized_fd.revents != 0 {
                quiet_since = Instant::now();
            }

            if stopped_fd.revents != 0 {
                return Ok(Ended::Stopped);
            }

            if resized_fd.revents != 0 {
                resized.drain();
                // No resize was heard of for a while after the last popup
                // was drawn or removed: the terminal had the mirror's size.
                if touched.1.elapsed() >= RESIZE_LATE {
                    overlay.settle_touches();
                }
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
                cursor_asked = None;
                log.event(|| format!("resize to {rows}x{cols}"), &overlay);
            }

            if terminal_fd.revents != 0 {
                let n = from_terminal.read(&mut buffer)?;
                if n == 0 {
                    // The terminal has gone.
                    return Ok(Ended::Stopped);
                }
                let input = overlay.on_input(&buffer[..n]);
                to_terminal.write_all(&input.terminal)?;
                pending.extend(input.shell);
                input_held = overlay.input_held().then(Instant::now);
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
                            let output = overlay.on_output(&buffer[..n]);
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

            if input_held.is_some_and(|at| at.elapsed() >= INPUT_HELD) {
                pending.extend(overlay.release_input());
                input_held = None;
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

            if cursor_asked.is_some_and(|at| at.elapsed() >= CURSOR_REPLY_TIMEOUT) {
                to_terminal.write_all(&overlay.on_cursor_timeout())?;
                cursor_asked = None;
                cursor_late = Some(Instant::now());
                log.event(|| "no answer from the terminal".into(), &overlay);
            }
            if cursor_late.is_some_and(|at| at.elapsed() >= CURSOR_REPLY_LATE) {
                overlay.forget_questions();
                cursor_late = None;
            }
            if frame_since.is_some_and(|at| at.elapsed() >= FRAME_LATE) {
                to_terminal.write_all(&overlay.abandon_frame())?;
                frame_since = None;
                log.event(|| "gave up a frame without its end".into(), &overlay);
            }

            if let Some(herdr) = &mut herdr
                && let Some(news) = herdr.update(|| pty.master.process_group_leader())
            {
                log.event(|| news, &overlay);
            }

            if quiet_since.elapsed() >= REPLAY_QUIET
                && let Some((request, (cursor, size))) = overlay.replay_wanted()
            {
                let event = match replay(&request, cursor, size) {
                    Ok(Some(frame)) => {
                        to_terminal.write_all(&overlay.on_replayed(frame))?;
                        "asked the engine again"
                    }
                    Ok(None) => "asked the engine again: no popup",
                    Err(_) => "asked the engine again: no answer",
                };
                log.event(|| event.into(), &overlay);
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
