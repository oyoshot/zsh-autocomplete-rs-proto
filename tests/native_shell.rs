use std::env;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

mod support;

struct ShellGroup(Child);

impl Drop for ShellGroup {
    fn drop(&mut self) {
        // NO_MONITOR keeps even disowned daemon jobs in this private group.
        // Kill the group even if Zsh exited before the daemon opened its socket.
        let _ = rustix::process::kill_process_group(
            rustix::process::Pid::from_child(&self.0),
            rustix::process::Signal::KILL,
        );
        let _ = self.0.wait();
    }
}

fn run_shell(command: &mut Command, timeout: Duration) -> (Output, bool) {
    // Files cannot keep us waiting for EOF when a daemon inherits the streams.
    let mut stdout = tempfile::tempfile().unwrap();
    let mut stderr = tempfile::tempfile().unwrap();
    let mut child = ShellGroup(
        command
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(stdout.try_clone().unwrap())
            .stderr(stderr.try_clone().unwrap())
            .spawn()
            .expect("native shell smoke test requires Zsh on PATH"),
    );
    let deadline = Instant::now() + timeout;
    let (status, timed_out) = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break (status, false);
        }
        if Instant::now() >= deadline {
            child.0.kill().unwrap();
            break (child.0.wait().unwrap(), true);
        }
        thread::sleep(Duration::from_millis(10));
    };
    drop(child);
    stdout.seek(SeekFrom::Start(0)).unwrap();
    stderr.seek(SeekFrom::Start(0)).unwrap();
    let mut output = Output {
        status,
        stdout: Vec::new(),
        stderr: Vec::new(),
    };
    stdout.read_to_end(&mut output.stdout).unwrap();
    stderr.read_to_end(&mut output.stderr).unwrap();
    (output, timed_out)
}

#[test]
fn zsh_reload_reuses_daemon_without_shell_handshake_support() {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;

    let root = tempfile::tempdir().unwrap();
    let runtime = tempfile::Builder::new()
        .prefix("zacrs-old.")
        .tempdir_in("/tmp")
        .unwrap();
    let listener = UnixListener::bind(runtime.path().join("zacrs.sock")).unwrap();
    listener.set_nonblocking(true).unwrap();
    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut requests = Vec::new();
        while requests.len() < 4 && Instant::now() < deadline {
            let (mut stream, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(error) => panic!("accept: {error}"),
            };
            // On macOS an accepted socket inherits the listener's non-blocking
            // mode, and a read before the request arrives fails at once.
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            let mut request = String::new();
            BufReader::new(&stream).read_line(&mut request).unwrap();
            // Legacy daemons close unknown requests without a response.
            if request == "ping\n" {
                stream.write_all(b"OK\n").unwrap();
            }
            requests.push(request);
        }
        requests
    });
    let (output, timed_out) = run_shell(
        Command::new("zsh")
            .args([
                "-dfi",
                "-c",
                r#"
unsetopt MONITOR
_test_start() {
    [[ "$*" == 'daemon ensure' ]] && return 2
    print -r -- unexpected-start >> "$HOME/started"
}
ZACRS_BIN=_test_start
for reload in 1 2; do
    source "$ZACRS_PLUGIN"
    (( _zacrs_daemon_available == 1 && _zacrs_daemon_started == 0 )) || exit 1
    (( _zacrs_edit_transport_state == 0 )) || exit 2
done
[[ ! -e "$HOME/started" ]]
"#,
            ])
            .env_clear()
            .env("PATH", env::var_os("PATH").unwrap_or_default())
            .env("HOME", root.path())
            .env("XDG_RUNTIME_DIR", runtime.path())
            .env(
                "ZACRS_PLUGIN",
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/shell/zsh-autocomplete-rs.plugin.zsh"
                ),
            ),
        Duration::from_secs(5),
    );
    let requests = server.join().unwrap();
    assert!(!timed_out, "{output:?}");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        requests,
        ["ping shell\n", "ping\n", "ping shell\n", "ping\n"]
    );
    assert!(!root.path().join("started").exists());
}

#[test]
fn zsh_installed_plugin_starts_a_private_daemon() {
    for compiled in [false, true] {
        installed_plugin_starts_a_private_daemon(compiled);
    }
}

fn installed_plugin_starts_a_private_daemon(compiled: bool) {
    // Cargo supplies the actual executable, including configured target triples.
    let binary = Path::new(env!("CARGO_BIN_EXE_zsh-autocomplete-rs"));
    let root = tempfile::Builder::new()
        .prefix("zacrs-smoke.")
        .tempdir()
        .unwrap();
    // Keep Unix socket paths short, including on macOS where TMPDIR can be long.
    let runtime = tempfile::Builder::new()
        .prefix("zacrs-run.")
        .tempdir_in("/tmp")
        .unwrap();
    fs::create_dir(root.path().join("config")).unwrap();
    let plugin = support::install_zsh_plugin(root.path(), compiled);
    let parent_path = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(
        std::iter::once(binary.parent().unwrap().to_path_buf())
            .chain(env::split_paths(&parent_path)),
    )
    .unwrap();
    let (output, timed_out) = run_shell(
        Command::new("zsh")
            .args([
                "-d",
                "-f",
                "-i",
                "-c",
                r#"unsetopt MONITOR
trap 'zsh-autocomplete-rs daemon stop >/dev/null 2>&1' EXIT
autoload -Uz compinit
compinit
source "$ZACRS_PLUGIN"
for attempt in {1..100}; do
    [[ "$(zsh-autocomplete-rs daemon status)" == running ]] && break
    sleep 0.05
done
[[ "$(zsh-autocomplete-rs daemon status)" == running ]] || exit 1
[[ "$(bindkey '^I')" == *'_zacrs_complete_popup' ]] || exit 1
"#,
            ])
            .env_clear()
            .env("PATH", path)
            .env("HOME", root.path())
            .env("ZDOTDIR", root.path())
            .env("XDG_CONFIG_HOME", root.path().join("config"))
            .env("XDG_RUNTIME_DIR", runtime.path())
            .env("TMPDIR", root.path())
            .env("TERM", "xterm-256color")
            .env("ZACRS_PLUGIN", plugin)
            .current_dir(root.path()),
        Duration::from_secs(15),
    );
    assert!(!timed_out, "Zsh initialization timed out: {:?}", output);
    assert!(
        output.status.success(),
        "Zsh initialization failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn zsh_new_lines_discard_popup_state_after_cancellation_and_acceptance() {
    for (daemon, enter, compiled) in [
        (true, false, false),
        (true, true, true),
        (false, false, false),
    ] {
        for order in ["before", "after"] {
            let root = tempfile::tempdir().unwrap();
            let runtime = tempfile::Builder::new()
                .prefix("zacrs-popup.")
                .tempdir_in("/tmp")
                .unwrap();
            let plugin = support::install_zsh_plugin(root.path(), compiled);
            let config = root.path().join("config/zacrs");
            fs::create_dir_all(&config).unwrap();
            fs::write(
                config.join("config.toml"),
                format!("[completion]\nexpand_abbreviation_on_enter = {enter}\n"),
            )
            .unwrap();
            let binary = env!("CARGO_BIN_EXE_zsh-autocomplete-rs");
            let (output, timed_out) = run_shell(
                Command::new("zsh")
                    .args(["-df", "-c", include_str!("support/popup_lifecycle.zsh")])
                    .env_clear()
                    .env("PATH", env::var_os("PATH").unwrap_or_default())
                    .env("HOME", root.path())
                    .env("ZDOTDIR", root.path())
                    .env("XDG_CONFIG_HOME", root.path().join("config"))
                    .env("XDG_RUNTIME_DIR", runtime.path())
                    .env("ZACRS_BIN", binary)
                    .env("ZACRS_PLUGIN", plugin)
                    .env("ZACRS_TEST_DAEMON", if daemon { "1" } else { "0" })
                    .env("ZACRS_TEST_ENTER", if enter { "1" } else { "0" })
                    .env("ZACRS_HOOK_ORDER", order)
                    .env("TERM", "xterm-256color")
                    .current_dir(root.path()),
                Duration::from_secs(20),
            );
            // Also stop the private daemon if the PTY script timed out.
            let _ = Command::new(binary)
                .args(["daemon", "stop"])
                .env("XDG_RUNTIME_DIR", runtime.path())
                .output();
            assert!(!timed_out, "{output:?}");
            assert!(
                output.status.success(),
                "daemon={daemon} enter={enter} compiled={compiled} order={order}\n{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr),
            );
        }
    }
}

/// Runs a PTY popup script on top of the shared driver, with a private home
/// and daemon, and fails with the script's output if it does not pass.
fn run_popup_script(script: &str, envs: &[(&str, &str)]) {
    let root = tempfile::tempdir().unwrap();
    let runtime = tempfile::Builder::new()
        .prefix("zacrs-popup.")
        .tempdir_in("/tmp")
        .unwrap();
    let plugin = support::install_zsh_plugin(root.path(), false);
    let binary = env!("CARGO_BIN_EXE_zsh-autocomplete-rs");
    let script = format!("{}{script}", include_str!("support/popup_pty.zsh"));
    let (output, timed_out) = run_shell(
        Command::new("zsh")
            .args(["-df", "-c", &script])
            .env_clear()
            .env("PATH", env::var_os("PATH").unwrap_or_default())
            .env("HOME", root.path())
            .env("ZDOTDIR", root.path())
            .env("XDG_CONFIG_HOME", root.path().join("config"))
            .env("XDG_RUNTIME_DIR", runtime.path())
            .env("ZACRS_BIN", binary)
            .env("ZACRS_PLUGIN", plugin)
            .env("TERM", "xterm-256color")
            .envs(envs.iter().copied())
            .current_dir(root.path()),
        Duration::from_secs(20),
    );
    // Also stop the private daemon if the PTY script timed out.
    let _ = Command::new(binary)
        .args(["daemon", "stop"])
        .env("XDG_RUNTIME_DIR", runtime.path())
        .output();
    assert!(!timed_out, "{envs:?}\n{output:?}");
    assert!(
        output.status.success(),
        "{envs:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn zsh_shrinking_the_terminal_under_an_open_popup_closes_it() {
    for shrink in ["rows 3", "cols 7"] {
        run_popup_script(
            include_str!("support/popup_resize_small.zsh"),
            &[("ZACRS_TEST_SHRINK", shrink)],
        );
    }
}

#[test]
fn zsh_popup_sessions_follow_content_the_terminal_moves_on_resize() {
    for case in ["moved", "typeahead", "silent"] {
        run_popup_script(
            include_str!("support/popup_session_resize_moved.zsh"),
            &[("ZACRS_TEST_CASE", case)],
        );
    }
}

#[test]
fn zsh_keys_typed_before_the_cursor_position_reply_are_not_lost() {
    // Tab asks for the cursor position, also over a visible popup. A 3-row
    // terminal fits no popup, so Tab then inserts the only candidate or runs
    // native completion.
    for (case, rows) in [
        ("typing", "24"),
        ("single", "3"),
        ("native", "3"),
        ("session", "24"),
        ("hidden", "24"),
        ("passthrough", "24"),
    ] {
        for daemon in ["1", "0"] {
            run_popup_script(
                include_str!("support/popup_query_typeahead.zsh"),
                &[
                    ("ZACRS_TEST_CASE", case),
                    ("ZACRS_TEST_ROWS", rows),
                    ("ZACRS_TEST_DAEMON", daemon),
                ],
            );
        }
    }
}

#[test]
fn zsh_ctrl_n_and_ctrl_p_move_the_popup_selection() {
    // Candidates are ls, lsblk, lscpu and Tab selects ls.
    for (keys, expect) in [("\x0e", "lsblk "), ("\x10", "lscpu ")] {
        for daemon in ["1", "0"] {
            run_popup_script(
                include_str!("support/popup_query_typeahead.zsh"),
                &[
                    ("ZACRS_TEST_CASE", "navigation"),
                    ("ZACRS_TEST_ROWS", "24"),
                    ("ZACRS_TEST_KEYS", keys),
                    ("ZACRS_TEST_EXPECT", expect),
                    ("ZACRS_TEST_DAEMON", daemon),
                ],
            );
        }
    }
}

#[test]
fn zsh_redraw_hooks_registered_after_the_plugin_run_on_every_redraw() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_hook_chain.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_popup_frames_larger_than_one_read_are_drawn_whole() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_large_frame.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_failed_frame_reads_clear_the_popup_on_screen() {
    run_popup_script(include_str!("support/popup_draw_failure.zsh"), &[]);
}

#[test]
fn zsh_popup_sessions_redraw_the_word_where_it_is_on_screen() {
    for case in ["moved", "silent", "continuation"] {
        for daemon in ["1", "0"] {
            run_popup_script(
                include_str!("support/popup_tab_cursor.zsh"),
                &[("ZACRS_TEST_CASE", case), ("ZACRS_TEST_DAEMON", daemon)],
            );
        }
    }
}

#[test]
fn zsh_resize_leaves_the_popup_to_the_next_key() {
    for case in ["unchanged", "narrow", "moved", "shrink"] {
        run_popup_script(
            include_str!("support/popup_resize_forget.zsh"),
            &[("ZACRS_TEST_CASE", case)],
        );
    }
}

#[test]
fn zsh_under_the_proxy_gets_the_popup_back_after_a_resize_without_a_key() {
    for case in ["narrow", "moved", "silent"] {
        run_popup_script(
            include_str!("support/popup_proxy.zsh"),
            &[("ZACRS_TEST_CASE", case)],
        );
    }
}

#[test]
fn zsh_started_under_the_proxy_from_zshrc_survives_the_proxy() {
    for case in ["exit", "killed", "stopped", "command", "login"] {
        run_popup_script(
            include_str!("support/popup_proxy_start.zsh"),
            &[("ZACRS_TEST_CASE", case)],
        );
    }
}

/// Keys typed ahead while a command writes much and reads nothing. The shell's
/// terminal fills up with them, and a proxy that waited for room there would
/// stop reading what the shell writes: the command would wait for the proxy,
/// and the proxy for the shell. This test is the terminal, and like a
/// terminal emulator it reads on one thread while it writes on another; a
/// `zpty` script cannot, since it waits in each write.
#[test]
fn zsh_under_the_proxy_gets_every_key_typed_ahead_of_a_command_that_writes_much() {
    use portable_pty::{CommandBuilder, PtySize, native_pty_system};
    use std::io::Write;
    use std::sync::mpsc;

    // Waits until `seen` has `text` after `from`, or `deadline` passes. On
    // `true`, `from` is past it.
    fn wait_for(
        chunks: &mpsc::Receiver<Vec<u8>>,
        seen: &mut Vec<u8>,
        from: &mut usize,
        text: &[u8],
        deadline: Instant,
    ) -> bool {
        loop {
            if let Some(at) = seen[*from..].windows(text.len()).position(|w| w == text) {
                *from += at + text.len();
                return true;
            }
            // Only what comes next is searched, with the end of what came
            // before, where the text may start.
            *from = (*from).max(seen.len().saturating_sub(text.len() - 1));
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            match chunks.recv_timeout(left) {
                Ok(chunk) => seen.extend(chunk),
                Err(_) => return false,
            }
        }
    }

    let root = tempfile::tempdir().unwrap();
    let pty = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_zsh-autocomplete-rs"));
    command.args(["proxy", "--", "zsh", "-dfi"]);
    command.env_clear();
    command.env("PATH", env::var_os("PATH").unwrap_or_default());
    command.env("HOME", root.path());
    command.env("TERM", "xterm-256color");
    command.cwd(root.path());
    let mut proxy = pty.slave.spawn_command(command).unwrap();
    drop(pty.slave);
    let mut reader = pty.master.try_clone_reader().unwrap();
    let mut writer = pty.master.take_writer().unwrap();
    let (sender, chunks) = mpsc::channel();
    thread::spawn(move || {
        let mut buffer = vec![0u8; 64 * 1024];
        while let Ok(n @ 1..) = reader.read(&mut buffer) {
            if sender.send(buffer[..n].to_vec()).is_err() {
                break;
            }
        }
    });

    let deadline = Instant::now() + Duration::from_secs(20);
    let (mut seen, mut from) = (Vec::new(), 0);
    // The proxy asks where the cursor is before anything else.
    assert!(wait_for(
        &chunks, &mut seen, &mut from, b"\x1b[6n", deadline
    ));
    writer.write_all(b"\x1b[1;1R").unwrap();
    // A command that waits, so that the keys fill the shell's terminal, and
    // then writes a megabyte.
    writer
        .write_all(b"sleep 0.5; repeat 20000 print -r -- ${(l:49::x:)}; print -r -- written-$(( 6 * 7 ))\r")
        .unwrap();
    // 120,000 bytes of keys, in lines of 200: more than the proxy keeps for
    // the shell, and more than the shell's terminal holds.
    let lines = 600;
    let typist = thread::spawn(move || {
        let line = format!(": {}; (( n++ ))\r", "x".repeat(186));
        for _ in 0..lines {
            writer.write_all(line.as_bytes()).unwrap();
        }
        writer.write_all(b"print -r -- typed-$n\r").unwrap();
        writer
    });

    let typed = format!("typed-{lines}");
    let done = wait_for(&chunks, &mut seen, &mut from, b"written-42", deadline)
        && wait_for(&chunks, &mut seen, &mut from, typed.as_bytes(), deadline);
    if !done {
        let _ = proxy.kill();
        let tail = &seen[seen.len().saturating_sub(600)..];
        panic!(
            "the keys did not all reach the shell in time: {:?}",
            String::from_utf8_lossy(tail)
        );
    }
    let mut writer = typist.join().unwrap();
    writer.write_all(b"exit\r").unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        if let Some(status) = proxy.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = proxy.kill();
            panic!("the proxy did not end with the shell");
        }
        thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success(), "{status:?}");
}

/// The workaround for herdr in `src/proxy/herdr.rs`, which runs on Linux
/// only.
#[cfg(target_os = "linux")]
#[test]
fn zsh_under_the_proxy_inside_herdr_has_herdr_see_the_program_in_front() {
    run_popup_script(include_str!("support/popup_proxy_herdr.zsh"), &[]);
}

#[test]
fn zsh_terminal_too_small_for_the_popup_falls_back_to_native_completion() {
    // The last size is the smallest terminal that fits, where a popup must
    // still appear.
    for (rows, cols, fits) in [("3", "100", "0"), ("24", "7", "0"), ("4", "8", "1")] {
        for daemon in ["1", "0"] {
            run_popup_script(
                include_str!("support/popup_small_terminal.zsh"),
                &[
                    ("ZACRS_TEST_DAEMON", daemon),
                    ("ZACRS_TEST_ROWS", rows),
                    ("ZACRS_TEST_COLS", cols),
                    ("ZACRS_TEST_FITS", fits),
                ],
            );
        }
    }
}

#[test]
fn oversized_candidate_sets_leave_tab_to_the_shell() {
    let runtime = tempfile::Builder::new()
        .prefix("zacrs-oversized.")
        .tempdir_in("/tmp")
        .unwrap();
    let candidates = tempfile::NamedTempFile::new().unwrap();
    // 1 MiB is the limit; a set one row under it is covered by the unit tests.
    let rows: String = (0..30_000)
        .map(|i| format!("ls-candidate-with-some-padding-{i}\tcommand\n"))
        .collect();
    assert!(rows.len() > 1_048_576);
    fs::write(candidates.path(), rows).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_zsh-autocomplete-rs"))
            .args(args)
            .env("XDG_RUNTIME_DIR", runtime.path())
            .stdin(fs::File::open(candidates.path()).unwrap())
            .output()
            .unwrap()
    };

    for args in [
        ["complete", "--prefix", "ls"].as_slice(),
        ["complete", "--daemon", "--prefix", "ls"].as_slice(),
    ] {
        let output = run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.starts_with("DONE 4"), "{args:?}: {stdout:?}");
    }
}

#[test]
fn zsh_file_name_typed_past_is_offered_from_the_previous_candidates() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_overshoot.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_cached_candidates_are_not_served_for_a_word_that_starts_elsewhere() {
    run_popup_script(include_str!("support/popup_cache_word_start.zsh"), &[]);
}

#[test]
fn zsh_older_binary_rejecting_file_arguments_prints_nothing_on_the_edit_line() {
    run_popup_script(include_str!("support/popup_old_binary.zsh"), &[]);
}

#[test]
fn zsh_adapter_creates_no_undeclared_globals_and_leaves_reply_alone() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_user_globals.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_key_that_gathers_asks_for_the_cursor_position_once() {
    run_popup_script(include_str!("support/popup_cursor_query_once.zsh"), &[]);
}

#[test]
fn zsh_collection_retries_a_lazy_completer_for_the_popup_and_for_tab() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_collect_retry.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_command_tables_answer_at_the_command_position_the_engine_is_told() {
    run_popup_script(include_str!("support/popup_command_position.zsh"), &[]);
}

#[test]
fn zsh_command_tables_offer_names_begun_or_near_and_leave_tab_to_zsh_otherwise() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_command_names.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_popup_is_drawn_again_after_the_screen_is_cleared() {
    for daemon in ["1", "0"] {
        run_popup_script(
            include_str!("support/popup_clear_screen.zsh"),
            &[("ZACRS_TEST_DAEMON", daemon)],
        );
    }
}

#[test]
fn zsh_burst_of_keys_ends_with_a_pass_for_the_final_text() {
    run_popup_script(include_str!("support/popup_burst_settles.zsh"), &[]);
}

#[test]
fn zsh_daemon_found_for_an_older_cli_keeps_its_capabilities() {
    run_popup_script(include_str!("support/popup_old_cli_handshake.zsh"), &[]);
}

#[test]
fn shell_timeout_is_bounded() {
    let start = Instant::now();
    let (_, timed_out) = run_shell(
        Command::new("zsh").args(["-df", "-c", "unsetopt MONITOR; sleep 30"]),
        Duration::from_millis(100),
    );
    assert!(timed_out);
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn shell_exit_cleans_up_delayed_disowned_jobs() {
    let root = tempfile::tempdir().unwrap();
    let marker = root.path().join("late-start");
    let (output, timed_out) = run_shell(
        Command::new("zsh")
            .args([
                "-dfi",
                "-c",
                "unsetopt MONITOR; (sleep 0.5; touch \"$MARKER\") &!; exit 1",
            ])
            .env("MARKER", &marker),
        Duration::from_secs(5),
    );
    assert!(!timed_out);
    assert!(!output.status.success());
    thread::sleep(Duration::from_secs(1));
    assert!(!marker.exists(), "delayed job survived shell cleanup");
}

#[test]
fn zsh_filesystem_provider_quotes_literal_selections_and_rejects_unknown_context() {
    for daemon in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let runtime = tempfile::Builder::new()
            .prefix("zacrs-files.")
            .tempdir_in("/tmp")
            .unwrap();
        let plugin = support::install_zsh_plugin(root.path(), false);
        let binary = env!("CARGO_BIN_EXE_zsh-autocomplete-rs");
        let (output, timed_out) = run_shell(
            Command::new("zsh")
                .args(["-df", "-c", include_str!("support/filesystem_provider.zsh")])
                .env_clear()
                .env("PATH", env::var_os("PATH").unwrap_or_default())
                .env("HOME", root.path())
                .env("ZDOTDIR", root.path())
                .env("XDG_CONFIG_HOME", root.path().join("config"))
                .env("XDG_RUNTIME_DIR", runtime.path())
                .env("ZACRS_BIN", binary)
                .env("ZACRS_PLUGIN", plugin)
                .env("ZACRS_TEST_DAEMON", if daemon { "1" } else { "0" })
                .env("TERM", "xterm-256color")
                .env(
                    "LC_ALL",
                    if cfg!(target_os = "macos") {
                        "en_US.UTF-8"
                    } else {
                        "C.UTF-8"
                    },
                )
                .current_dir(root.path()),
            Duration::from_secs(20),
        );
        let _ = Command::new(binary)
            .args(["daemon", "stop"])
            .env("XDG_RUNTIME_DIR", runtime.path())
            .output();
        assert!(!timed_out, "{output:?}");
        assert!(
            output.status.success(),
            "daemon={daemon}\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
