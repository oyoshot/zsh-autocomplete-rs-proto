use std::env;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::process::CommandExt;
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
fn zsh_cli_kind_order_without_daemon() {
    run_abbreviation_test(include_str!("support/kind_order_cli.zsh"), false);
}

#[test]
fn zsh_enter_abbreviation_is_opt_in_and_preserves_input() {
    run_abbreviation_test(include_str!("support/abbreviation_adapter.zsh"), true);
}

#[test]
fn zsh_space_abbreviation_is_independent_and_preserves_zle_state() {
    run_abbreviation_test(
        concat!(
            "export ZACRS_TEST_SPACE=1\n",
            include_str!("support/abbreviation_zle.zsh")
        ),
        true,
    );
}

#[test]
fn zsh_space_preserves_preexisting_search_binding() {
    run_abbreviation_test(
        concat!(
            "export ZACRS_TEST_SPACE=1 ZACRS_TEST_SEARCH_CUSTOM=1\n",
            include_str!("support/abbreviation_zle.zsh")
        ),
        true,
    );
}

#[test]
fn zsh_enter_abbreviation_zle_without_daemon() {
    run_abbreviation_test(include_str!("support/abbreviation_zle.zsh"), false);
}

#[test]
fn zsh_enter_abbreviation_zle_with_daemon_popup() {
    run_abbreviation_test(include_str!("support/abbreviation_zle.zsh"), true);
}

#[test]
fn zsh_deferred_enter_expansion_initializes_the_current_line() {
    run_abbreviation_test(
        concat!(
            "export ZACRS_TEST_DEFERRED=1\n",
            include_str!("support/abbreviation_zle.zsh")
        ),
        true,
    );
}

#[test]
fn zsh_reload_preserves_selections_without_the_new_initialization_flag() {
    for state in [0, 1, -1, -2] {
        run_abbreviation_test(
            &format!(
                "export ZACRS_TEST_DEFERRED=1 ZACRS_TEST_LEGACY_RELOAD=1 ZACRS_TEST_LEGACY_STATE={state}\n{}",
                include_str!("support/abbreviation_zle.zsh")
            ),
            true,
        );
    }
}

fn run_abbreviation_test(script: &str, daemon: bool) {
    run_abbreviation_test_with_plugin(script, daemon, false);
}

#[test]
fn zsh_compiled_plugin_preserves_space_expansion_and_insert_wrappers() {
    run_abbreviation_test_with_plugin(
        concat!(
            "export ZACRS_TEST_SPACE=1\n",
            include_str!("support/abbreviation_zle.zsh")
        ),
        true,
        true,
    );
}

#[test]
fn zsh_compiled_plugin_preserves_zle_editing_and_reload_behavior() {
    run_abbreviation_test_with_plugin(include_str!("support/abbreviation_zle.zsh"), true, true);
}

#[test]
fn zsh_compiled_plugin_initializes_after_deferred_loading() {
    run_abbreviation_test_with_plugin(
        concat!(
            "export ZACRS_TEST_DEFERRED=1\n",
            include_str!("support/abbreviation_zle.zsh")
        ),
        true,
        true,
    );
}

fn run_abbreviation_test_with_plugin(script: &str, daemon: bool, compiled: bool) {
    let root = tempfile::tempdir().unwrap();
    let plugin = support::install_zsh_plugin(root.path(), compiled);
    let runtime = tempfile::Builder::new()
        .prefix("zacrs-abbr.")
        .tempdir_in("/tmp")
        .unwrap();
    let config_dir = root.path().join("config/zacrs");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(root.path().join("completion-paths/workspace")).unwrap();
    fs::write(root.path().join("completion-paths/notes"), "").unwrap();
    fs::write(
        config_dir.join("config.toml"),
        r#"[abbreviations]
gs = "git status"
mkdir = "mkdir -p"
rm = "trash-put"
v = "nvim"
e = "exit"
c = "clear"
"$HOME" = "should-not-expand"
'${HOME}' = "should-not-expand"
'$(touch should-not-exist)' = "should-not-expand"
'`touch should-not-exist`' = "should-not-expand"
'$((1 + 1))' = "should-not-expand"
'~' = "should-not-expand"
'=git' = "should-not-expand"
'gs*' = "should-not-expand"
"[[" = "should-not-expand"
if = "should-not-expand"
for = "should-not-expand"
function = "should-not-expand"
next = "gs"
zacrs_next = "gs"
connect = "ssh user@{{cursor}}"
literal = "echo $(touch should-not-exist)"
multi = "echo one\necho two"
wrap = "{{cursor}}git status"

[[abbreviation]]
trigger = "gcm"
expansion = "git commit -m '{{cursor}}'"

[[abbreviation]]
trigger = "ssh"
expansion = "ssh user@{{cursor}}"

[[abbreviation]]
trigger = "arg"
expansion = "argument only"
when.position = "argument"

[[abbreviation]]
trigger = "notes"
expansion = "argument-abbreviation"
when.position = "any"

[[abbreviation]]
trigger = "scoped"
expansion = "git status"
when.command = "scoped -s*"
"#,
    )
    .unwrap();
    let (output, timed_out) = run_shell(
        support::preserve_coverage_env(
            Command::new("zsh")
                .args(["-df", "-c", script])
                .env_clear()
                .env("PATH", env::var_os("PATH").unwrap_or_default())
                // Only Space fixtures type multibyte keys. Keep the existing byte-oriented
                // adapter fixtures (including deliberately invalid UTF-8) in C.
                .env(
                    "LC_ALL",
                    if !script.contains("export ZACRS_TEST_SPACE=1") {
                        "C"
                    } else if cfg!(target_os = "macos") {
                        "en_US.UTF-8"
                    } else {
                        "C.UTF-8"
                    },
                )
                .env("HOME", root.path())
                .env("ZDOTDIR", root.path())
                .env("XDG_CONFIG_HOME", root.path().join("config"))
                .env("ZACRS_BIN", env!("CARGO_BIN_EXE_zsh-autocomplete-rs"))
                .env(
                    "ZACRS_ADAPTER_TEST_FILE",
                    concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/tests/support/abbreviation_enter.zsh"
                    ),
                )
                .env(
                    "ZACRS_SPACE_TEST_FILE",
                    concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/tests/support/abbreviation_space.zsh"
                    ),
                )
                .env("XDG_RUNTIME_DIR", runtime.path())
                .env("ZACRS_TEST_DAEMON", if daemon { "1" } else { "0" })
                .env("ZACRS_PLUGIN", plugin)
                .env("TERM", "xterm-256color")
                .current_dir(root.path()),
        ),
        Duration::from_secs(30),
    );
    // zpty children have their own process group. Also stop the private daemon
    // if the harness timed out before its EXIT trap could clean up.
    if daemon {
        let _ = Command::new(env!("CARGO_BIN_EXE_zsh-autocomplete-rs"))
            .args(["daemon", "stop"])
            .env("XDG_RUNTIME_DIR", runtime.path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    assert!(!timed_out, "abbreviation test timed out: {output:?}");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!root.path().join("should-not-exist").exists());
}
