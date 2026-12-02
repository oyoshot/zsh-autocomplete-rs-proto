//! A workaround for herdr alone. Remove it once herdr sees an agent under a
//! program that runs the shell on a terminal of its own (herdr issue #803).
//!
//! Everything the proxy does for herdr is here. The proxy calls
//! [`Herdr::inside`], [`Herdr::wait`] and [`Herdr::update`], and the hidden
//! command `herdr-stand-in` runs [`stand_in`]. Outside herdr, `inside` gives
//! nothing and none of it runs. It finds the program in front through
//! `/proc`, so it runs on Linux only.
//!
//! herdr, a terminal workspace for coding agents, knows an agent by the
//! processes in the foreground process group of a pane's terminal. Under the
//! proxy that group holds the proxy, and the agent is in front on the proxy's
//! own terminal, out of herdr's sight. herdr documents a hint for wrappers
//! like this: a process in the foreground group whose environment has
//! `HERDR_AGENT=<agent>` is taken for that agent, and the pane's screen is
//! read with the agent's rules. herdr ignores a name it does not know.
//!
//! So while one program stays in front on the inner terminal, a stand-in that
//! carries its name is put in front on the outer one. herdr looks for an agent
//! only for a few seconds after a foreground group first shows up, so the
//! stand-in leads a new group, and the proxy joins it.
//!
//! While no program is in front inside, the shell is, and the proxy rests in
//! the group of the shell that waits for it, the one herdr started in the
//! pane: herdr then sees its shell in front, as it would without the proxy,
//! and forgets an agent that has left at once instead of after many looks.

use nix::sys::signal::{SigSet, SigmaskHow, Signal, sigprocmask};
use rustix::process::{Pid, getpgid, getpgrp, getppid, getsid, setpgid};
use rustix::termios::tcsetpgrp;
use std::io::{self, Read};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Set by herdr in the environment of a pane's shell.
const ENV_INSIDE: &str = "HERDR_ENV";
/// Set in the environment of the process in front to the name of an agent.
const ENV_HINT: &str = "HERDR_AGENT";
/// How long a program has to stay in front before it is shown. Short commands
/// come and go without a stand-in. A program that starts writes nothing to
/// say so, so the terminal is also looked at this often.
const SETTLE: Duration = Duration::from_secs(1);

/// The name a program is known by: that of the file it was started from, or,
/// for an interpreter, that of the script it runs.
fn program_name(argv: &[String]) -> Option<String> {
    let base = |arg: &str| Some(Path::new(arg).file_name()?.to_str()?.to_string());
    let first = base(argv.first()?)?;
    const INTERPRETERS: [&str; 7] = ["node", "bun", "deno", "python", "python3", "ruby", "perl"];
    if !INTERPRETERS.contains(&first.as_str()) {
        return Some(first);
    }
    let script = base(argv[1..].iter().find(|arg| !arg.starts_with('-'))?)?;
    Some(match script.rsplit_once('.') {
        Some((stem, "js" | "mjs" | "cjs" | "ts" | "py" | "rb" | "pl")) => stem.to_string(),
        _ => script,
    })
}

fn argv_of(pid: i32) -> Option<Vec<String>> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    Some(
        raw.split(|&byte| byte == 0)
            .filter(|arg| !arg.is_empty())
            .map(|arg| String::from_utf8_lossy(arg).into_owned())
            .collect(),
    )
}

/// What the hidden command `herdr-stand-in` does: wait until the proxy
/// closes its input.
pub fn stand_in() -> i32 {
    let _ = io::stdin().read_to_end(&mut Vec::new());
    0
}

struct StandIn {
    child: Child,
    /// The group in front on the inner terminal it stands in for.
    group: i32,
}

pub struct Herdr {
    exe: PathBuf,
    /// The process ID of the shell under the proxy.
    shell: i32,
    /// The group the proxy rests in: that of the shell that waits for it,
    /// or its own when that shell is in another session.
    rest: Pid,
    /// The group in front on the inner terminal, other than the shell, and
    /// since when.
    seen: Option<(i32, Instant)>,
    /// The group last stood in for, or tried for, so it is done once.
    done: Option<i32>,
    stand_in: Option<StandIn>,
    /// Why the last stand-in could not be made, for the debug log.
    failed: Option<String>,
    /// When to look again.
    next: Instant,
}

impl Herdr {
    /// Inside herdr, for the shell with process ID `shell`. Gives nothing
    /// outside herdr, or off Linux.
    pub fn inside(shell: Option<u32>) -> Option<Self> {
        if !cfg!(target_os = "linux") || std::env::var_os(ENV_INSIDE)? != "1" {
            return None;
        }
        Some(Self {
            exe: std::env::current_exe().ok()?,
            shell: i32::try_from(shell?).ok()?,
            rest: rest_group(),
            seen: None,
            done: None,
            stand_in: None,
            failed: None,
            next: Instant::now(),
        })
    }

    /// How long until [`Herdr::update`] wants to run again.
    pub fn wait(&self) -> Duration {
        self.next.saturating_duration_since(Instant::now())
    }

    /// Run on each turn of the proxy's loop; it looks only when
    /// [`Herdr::wait`] has passed. `inner` gives the group in front on the
    /// inner terminal. Returns what changed, for the debug log.
    pub fn update(&mut self, inner: impl FnOnce() -> Option<i32>) -> Option<String> {
        let now = Instant::now();
        if now < self.next {
            return None;
        }
        let inner = inner();
        let shown = self.shown();
        self.next = now + self.look(inner, io::stdin().as_fd(), now);
        let mut news = Vec::new();
        if self.shown() != shown {
            news.push(format!("in front for herdr: {:?}", self.shown()));
        }
        if let Some(failed) = self.failed.take() {
            news.push(format!("no stand-in for herdr: {failed}"));
        }
        (!news.is_empty()).then(|| news.join("; "))
    }

    /// `tty` is the outer terminal, the proxy's own. Returns how long until
    /// this should be done again.
    fn look(&mut self, inner: Option<i32>, tty: BorrowedFd<'_>, now: Instant) -> Duration {
        let inner = inner.filter(|&group| group != self.shell);
        if self.seen.map(|(group, _)| group) != inner {
            self.seen = inner.map(|group| (group, now));
            // A group that comes back, a job brought back with `fg` for one,
            // is shown again.
            self.done = None;
        }
        if self
            .stand_in
            .as_ref()
            .is_some_and(|stand_in| Some(stand_in.group) != inner)
        {
            self.remove();
        }
        if self.stand_in.is_none()
            && getpgrp() != self.rest
            && let Err(error) = hold_off_sigttou(|| rest(tty, self.rest))
        {
            self.failed = Some(format!("could not rest with the waiting shell: {error}"));
            // Do not try again and again.
            self.rest = getpgrp();
        }
        let Some((group, since)) = self.seen else {
            return SETTLE;
        };
        if self.done == Some(group) {
            return SETTLE;
        }
        let waited = now.duration_since(since);
        if waited < SETTLE {
            return SETTLE - waited;
        }
        self.done = Some(group);
        match self.stand_in_for(group, tty) {
            Ok(stand_in) => self.stand_in = Some(stand_in),
            Err(error) => self.failed = Some(error.to_string()),
        }
        SETTLE
    }

    /// The group shown to herdr, if any.
    fn shown(&self) -> Option<i32> {
        self.stand_in.as_ref().map(|stand_in| stand_in.group)
    }

    fn stand_in_for(&self, group: i32, tty: BorrowedFd<'_>) -> io::Result<StandIn> {
        let gone = || io::Error::other("the program in front has gone");
        let name = argv_of(group)
            .as_deref()
            .and_then(program_name)
            .ok_or_else(gone)?;
        let mut command = Command::new(&self.exe);
        command
            .arg("herdr-stand-in")
            .env(ENV_HINT, name)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0);
        // herdr shows the directory of the process in front.
        if let Ok(cwd) = std::fs::read_link(format!("/proc/{group}/cwd")) {
            command.current_dir(cwd);
        }
        let mut child = command.spawn()?;
        let joined = i32::try_from(child.id())
            .ok()
            .and_then(Pid::from_raw)
            .ok_or_else(gone)
            .and_then(|leader| lead(tty, leader));
        if let Err(error) = joined {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
        Ok(StandIn { child, group })
    }

    fn remove(&mut self) {
        if let Some(mut stand_in) = self.stand_in.take() {
            drop(stand_in.child.stdin.take());
            let _ = stand_in.child.kill();
            let _ = stand_in.child.wait();
        }
    }
}

impl Drop for Herdr {
    fn drop(&mut self) {
        self.remove();
    }
}

/// Runs `f` with SIGTTOU held off. Moving between process groups leaves the
/// proxy outside the terminal's foreground group for a moment, and a terminal
/// stops a process there that sets its foreground group.
fn hold_off_sigttou(f: impl FnOnce() -> rustix::io::Result<()>) -> io::Result<()> {
    let mut held = SigSet::empty();
    held.add(Signal::SIGTTOU);
    let mut before = SigSet::empty();
    sigprocmask(SigmaskHow::SIG_BLOCK, Some(&held), Some(&mut before))?;
    let result = f();
    let _ = sigprocmask(SigmaskHow::SIG_SETMASK, Some(&before), None);
    Ok(result?)
}

/// Makes `group` the terminal's foreground group and joins it. Should joining
/// fail, the proxy's group is put back in front.
fn lead(tty: BorrowedFd<'_>, group: Pid) -> io::Result<()> {
    let own = getpgrp();
    hold_off_sigttou(|| {
        tcsetpgrp(tty, group)?;
        setpgid(None, Some(group)).inspect_err(|_| {
            let _ = tcsetpgrp(tty, own);
        })
    })
}

/// The group of the shell that waits for the proxy, if it is in the proxy's
/// session; otherwise the proxy's own.
fn rest_group() -> Pid {
    let own = getpgrp();
    let parent = getppid();
    let parent_group = parent.and_then(|parent| getpgid(Some(parent)).ok());
    match (parent, parent_group) {
        (Some(parent), Some(group)) if getsid(Some(parent)).ok() == getsid(None).ok() => group,
        _ => own,
    }
}

/// Joins `group` and puts it in front.
fn rest(tty: BorrowedFd<'_>, group: Pid) -> rustix::io::Result<()> {
    setpgid(None, Some(group))?;
    tcsetpgrp(tty, group)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(argv: &[&str]) -> Option<String> {
        program_name(&argv.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn a_program_is_known_by_its_file_or_its_script() {
        assert_eq!(
            name(&["/nix/profile/bin/claude", "--resume", "x"]).as_deref(),
            Some("claude")
        );
        assert_eq!(name(&["codex"]).as_deref(), Some("codex"));
        assert_eq!(
            name(&["node", "--no-warnings", "/opt/gemini.js"]).as_deref(),
            Some("gemini")
        );
        assert_eq!(
            name(&["python3", "-u", "/srv/hermes"]).as_deref(),
            Some("hermes")
        );
        assert_eq!(name(&["node"]), None);
        assert_eq!(name(&[]), None);
    }
}
