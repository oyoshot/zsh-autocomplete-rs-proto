//! Permanent regression suite for the Engine-led staged dialogue contract,
//! bounded worker pool, sound `ReuseScope`, normalized `EditSpan`/`OffsetEncoding`,
//! and cross-shell Engine verification against real `fish` in a PTY.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use zsh_autocomplete_rs::domain::{
    CommandPosition, ContextSupport, DialogueAction, FallbackSymbol, InsertionPayload,
    LexicalFacts, OffsetEncoding, PayloadSpelling, QuoteState, TokenTopology,
};
use zsh_autocomplete_rs::filesystem::FilesystemOptions;
use zsh_autocomplete_rs::protocol::{
    self, Snapshot, TextAskRequest, TextSupplyRequest, WireCandidate, WireDialogueReply,
};

struct RunningDaemon {
    child: Child,
    socket_path: PathBuf,
    _runtime_dir: tempfile::TempDir,
    _config_dir: tempfile::TempDir,
}

impl RunningDaemon {
    fn start(config_toml: Option<&str>) -> Self {
        let runtime_dir = tempfile::Builder::new()
            .prefix("zacrs-dlg.")
            .tempdir_in("/tmp")
            .unwrap();
        let config_dir = tempfile::tempdir().unwrap();
        if let Some(body) = config_toml {
            let zacrs_cfg = config_dir.path().join("zacrs");
            fs::create_dir_all(&zacrs_cfg).unwrap();
            fs::write(zacrs_cfg.join("config.toml"), body).unwrap();
        }
        let socket_path = runtime_dir.path().join("zacrs.sock");
        let bin = env!("CARGO_BIN_EXE_zsh-autocomplete-rs");
        let child = Command::new(bin)
            .args(["daemon", "start"])
            .env("XDG_RUNTIME_DIR", runtime_dir.path())
            .env("XDG_CONFIG_HOME", config_dir.path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn daemon");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if socket_path.exists() && UnixStream::connect(&socket_path).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        assert!(
            socket_path.exists(),
            "daemon socket did not appear at {}",
            socket_path.display()
        );
        Self {
            child,
            socket_path,
            _runtime_dir: runtime_dir,
            _config_dir: config_dir,
        }
    }

    fn runtime_dir(&self) -> &Path {
        self._runtime_dir.path()
    }

    fn config_dir(&self) -> &Path {
        self._config_dir.path()
    }

    fn raw_request(&self, payload: &[u8]) -> String {
        let mut stream = UnixStream::connect(&self.socket_path).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream.write_all(payload).unwrap();
        stream.flush().unwrap();
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        line
    }

    fn ask(
        &self,
        header: &TextAskRequest,
        snap: &Snapshot,
        lex: &LexicalFacts,
    ) -> WireDialogueReply {
        let stream = UnixStream::connect(&self.socket_path).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut writer = stream.try_clone().unwrap();
        let mut reader = BufReader::new(stream);
        writeln!(writer, "{}", header.header_line()).unwrap();
        snap.write_to(&mut writer).unwrap();
        protocol::write_lexical_facts(&mut writer, lex).unwrap();
        writer.flush().unwrap();
        protocol::read_dialogue_reply(&mut reader).unwrap()
    }

    fn supply(
        &self,
        session_id: &str,
        seq: u64,
        post_snapshot: &Snapshot,
        cands: &[WireCandidate],
        symbols: &[FallbackSymbol],
    ) -> WireDialogueReply {
        let stream = UnixStream::connect(&self.socket_path).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut writer = stream.try_clone().unwrap();
        let mut reader = BufReader::new(stream);
        let header = TextSupplyRequest {
            session_id: session_id.into(),
            seq,
            cand_count: cands.len(),
            fallback_count: symbols.len(),
        };
        writeln!(writer, "{}", header.header_line()).unwrap();
        post_snapshot.write_to(&mut writer).unwrap();
        protocol::write_wire_candidates(&mut writer, cands).unwrap();
        protocol::write_fallback_symbols(&mut writer, symbols).unwrap();
        writer.flush().unwrap();
        protocol::read_dialogue_reply(&mut reader).unwrap()
    }
}

impl Drop for RunningDaemon {
    fn drop(&mut self) {
        if let Ok(mut s) = UnixStream::connect(&self.socket_path) {
            let _ = s.write_all(b"shutdown\n");
            let _ = s.flush();
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn make_snapshot(session: &str, cwd: &str, before: &str, after: &str) -> Snapshot {
    Snapshot::from_fields(
        ["test", session, cwd, "/home/u", "", before, after].map(|s| s.as_bytes().to_vec()),
    )
}

#[test]
fn daemon_handshake_advertises_dialogue_and_enforces_unicode_spans_and_invalid_rejection() {
    let daemon = RunningDaemon::start(None);
    let ping = daemon.raw_request(b"ping shell\n");
    assert!(
        ping.contains("dialogue=1"),
        "shell ping must advertise dialogue=1: {ping:?}"
    );

    // UTF-16 surrogate emoji coordinate round-trip:
    // "echo 🦀日本" -> "echo " (5) + "🦀" (2 UTF-16 units -> 7) + "日本" (2 -> 9).
    let buf = "echo 🦀日本";
    let lex = LexicalFacts::from_encoded(
        buf.into(),
        9,
        OffsetEncoding::Utf16CodeUnits,
        5,
        9,
        CommandPosition::Argument,
        Some("echo".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let snap = make_snapshot("utf16-sess", "/tmp", buf, "");
    let ask_hdr = TextAskRequest {
        session_id: "utf16-sess".into(),
        seq: 1,
        session_epoch: 1,
        action: DialogueAction::Tab,
        encoding: OffsetEncoding::Utf16CodeUnits,
        cursor_row: 2,
        cursor_col: 10,
        term_cols: 80,
        term_rows: 24,
        accept_single: true,
        filesystem_options: FilesystemOptions::default(),
    };
    assert_eq!(
        daemon.ask(&ask_hdr, &snap, &lex),
        WireDialogueReply::Gather {
            seq: 1,
            fallback_cmd_prefix: None
        }
    );

    // Invalid candidate span splitting the UTF-16 surrogate pair of 🦀 (unit 6) MUST be rejected!
    let bad_cand = WireCandidate {
        text: "🦀日本語".into(),
        description: String::new(),
        kind: String::new(),
        group_index: 0,
        group_order: String::new(),
        raw_replace_span: Some((6, 9)),
        prematched: true,
        payload_kind: Some(PayloadSpelling::PreQuoted),
        suffix: String::new(),
    };
    let bad_reply = daemon.supply("utf16-sess", 1, &snap, &[bad_cand], &[]);
    assert!(
        matches!(bad_reply, WireDialogueReply::Error(ref msg) if msg.contains("invalid candidate span")),
        "surrogate-splitting span must be rejected: {bad_reply:?}"
    );

    // Valid per-candidate span in UTF-16 coordinates (replacing only "日本" = units 7..9) succeeds!
    let good_cand = WireCandidate {
        text: "日本語".into(),
        description: String::new(),
        kind: String::new(),
        group_index: 0,
        group_order: String::new(),
        raw_replace_span: Some((7, 9)),
        prematched: true,
        payload_kind: Some(PayloadSpelling::PreQuoted),
        suffix: String::new(),
    };
    let good_reply = daemon.supply("utf16-sess", 1, &snap, &[good_cand], &[]);
    assert_eq!(
        good_reply,
        WireDialogueReply::Edit {
            start: 7,
            end: 9,
            encoding: OffsetEncoding::Utf16CodeUnits,
            payload: InsertionPayload::PreQuotedNative {
                text: "日本語".into(),
            },
            chain: false,
            execute: false,
        }
    );
}

#[test]
fn daemon_dialogue_handles_rule82_pending_lifecycle_reuse_scope_and_worker_offload() {
    let daemon = RunningDaemon::start(None);
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("hello world.txt"), "").unwrap();
    let cwd = work.path().to_str().unwrap();

    // 1. Ask -> Gather -> Supply (empty native) -> WorkerPool offloads FS read_dir -> Edit (UnquotedLiteral)
    let buf = "cat hell";
    let lex = LexicalFacts::from_encoded(
        buf.into(),
        8,
        OffsetEncoding::Utf8Bytes,
        4,
        8,
        CommandPosition::Argument,
        Some("cat".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let snap = make_snapshot("sA", cwd, buf, "");
    let ask1 = TextAskRequest {
        session_id: "sA".into(),
        seq: 1,
        session_epoch: 1,
        action: DialogueAction::Tab,
        encoding: OffsetEncoding::Utf8Bytes,
        cursor_row: 2,
        cursor_col: 8,
        term_cols: 80,
        term_rows: 24,
        accept_single: true,
        filesystem_options: FilesystemOptions::default(),
    };
    assert!(matches!(
        daemon.ask(&ask1, &snap, &lex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));

    // Empty native candidates -> Engine runs FilesystemProvider via WorkerPool + WakePipe!
    let rep1 = daemon.supply("sA", 1, &snap, &[], &[]);
    assert_eq!(
        rep1,
        WireDialogueReply::Edit {
            start: 4,
            end: 8,
            encoding: OffsetEncoding::Utf8Bytes,
            payload: InsertionPayload::UnquotedLiteral {
                text: "hello world.txt".into(),
                suffix: " ".into(),
            },
            chain: true,
            execute: false,
        }
    );

    // 2. Identical snapshot "cat hell" hits ExactSnapshotOnly + DirStamp cache in 1 RTT without Gather!
    let ask2 = TextAskRequest {
        seq: 2,
        ..ask1.clone()
    };
    let rep2 = daemon.ask(&ask2, &snap, &lex);
    assert!(
        matches!(rep2, WireDialogueReply::Edit { .. }),
        "identical snapshot in unchanged dir must reuse cached ExactSnapshotOnly in 1 RTT: {rep2:?}"
    );

    // 3. Different prefix "cat -" MUST Gather so native flag completion is never suppressed.
    let buf_flag = "cat -";
    let lex_flag = LexicalFacts::from_encoded(
        buf_flag.into(),
        5,
        OffsetEncoding::Utf8Bytes,
        4,
        5,
        CommandPosition::Argument,
        Some("cat".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let snap_flag = make_snapshot("sA", cwd, buf_flag, "");
    let ask_flag = TextAskRequest {
        seq: 3,
        ..ask1.clone()
    };
    assert!(
        matches!(
            daemon.ask(&ask_flag, &snap_flag, &lex_flag),
            WireDialogueReply::Gather { seq: 3, .. }
        ),
        "flag prefix after FS fallback must still Gather for native completion"
    );

    // 4. External filesystem mutation invalidates the cached ExactSnapshotOnly + DirStamp immediately!
    std::thread::sleep(Duration::from_millis(15));
    fs::write(work.path().join("hellhound.txt"), "").unwrap();
    let ask4 = TextAskRequest {
        seq: 4,
        ..ask1.clone()
    };
    let rep4 = daemon.ask(&ask4, &snap, &lex);
    assert!(
        matches!(rep4, WireDialogueReply::Gather { seq: 4, .. }),
        "external file addition must invalidate external_dir stamp and trigger Gather: {rep4:?}"
    );

    // 5. Rule 8.2: post_snapshot cwd drift discards gather safely (before any worker I/O).
    let drifted_snap = make_snapshot("sA", "/other-cwd", buf, "");
    assert_eq!(
        daemon.supply("sA", 4, &drifted_snap, &[], &[]),
        WireDialogueReply::Clear
    );

    // 6. Real-daemon multi-session cache isolation: session B caches an entry,
    //    then session A floods 10 entries (> per-session cap 8). Session B MUST still hit!
    let ask_b = TextAskRequest {
        session_id: "sB".into(),
        seq: 1,
        ..ask1.clone()
    };
    let snap_b = make_snapshot("sB", cwd, buf, "");
    assert!(matches!(
        daemon.ask(&ask_b, &snap_b, &lex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));
    let b_cand = WireCandidate {
        text: "beta-only".into(),
        description: String::new(),
        kind: "command".into(),
        group_index: 0,
        group_order: String::new(),
        raw_replace_span: None,
        prematched: true,
        payload_kind: Some(PayloadSpelling::PreQuoted),
        suffix: String::new(),
    };
    // Also verify WireCandidate respects SuffixConfig (command kind gets trailing space).
    assert_eq!(
        daemon.supply("sB", 1, &snap_b, &[b_cand], &[]),
        WireDialogueReply::Edit {
            start: 4,
            end: 8,
            encoding: OffsetEncoding::Utf8Bytes,
            payload: InsertionPayload::PreQuotedNative {
                text: "beta-only ".into(),
            },
            chain: true,
            execute: false,
        }
    );

    for i in 0..10u64 {
        let flood_buf = format!("cmd{i} hell");
        let flood_lex = LexicalFacts::from_encoded(
            flood_buf.clone(),
            flood_buf.len(),
            OffsetEncoding::Utf8Bytes,
            flood_buf.len() - 4,
            flood_buf.len(),
            CommandPosition::Argument,
            Some(format!("cmd{i}")),
            QuoteState::Unquoted,
            TokenTopology::BareWord,
            ContextSupport::Verified,
        )
        .unwrap();
        let flood_snap = make_snapshot("sA", cwd, &flood_buf, "");
        let flood_ask = TextAskRequest {
            seq: 10 + i,
            ..ask1.clone()
        };
        assert!(matches!(
            daemon.ask(&flood_ask, &flood_snap, &flood_lex),
            WireDialogueReply::Gather { .. }
        ));
        let flood_cand = WireCandidate {
            text: format!("hell{i}"),
            description: String::new(),
            kind: String::new(),
            group_index: 0,
            group_order: String::new(),
            raw_replace_span: None,
            prematched: false,
            payload_kind: Some(PayloadSpelling::PreQuoted),
            suffix: String::new(),
        };
        let _ = daemon.supply("sA", 10 + i, &flood_snap, &[flood_cand], &[]);
    }

    // Session B's entry must still be intact in the daemon cache (1 RTT hit)!
    let ask_b2 = TextAskRequest {
        seq: 2,
        ..ask_b.clone()
    };
    assert!(
        matches!(
            daemon.ask(&ask_b2, &snap_b, &lex),
            WireDialogueReply::Edit { .. }
        ),
        "session A flooding must not evict session B's cached entry in real daemon"
    );

    // 7. session-close releases session state cleanly.
    assert_eq!(daemon.raw_request(b"session-close sB\n").trim(), "OK");
    assert_eq!(
        daemon.supply("sB", 2, &snap_b, &[], &[]),
        WireDialogueReply::Clear
    );
}

#[test]
fn daemon_dialogue_missing_dir_and_cancelled_offload_do_not_hang_or_corrupt() {
    let daemon = RunningDaemon::start(None);
    let missing_dir = "/tmp/zacrs-nonexistent-dir-does-not-exist-987654";

    let buf = "cat foo";
    let lex = LexicalFacts::from_encoded(
        buf.into(),
        7,
        OffsetEncoding::Utf8Bytes,
        4,
        7,
        CommandPosition::Argument,
        Some("cat".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let snap = make_snapshot("miss-s", missing_dir, buf, "");
    let ask = TextAskRequest {
        session_id: "miss-s".into(),
        seq: 1,
        session_epoch: 1,
        action: DialogueAction::Tab,
        encoding: OffsetEncoding::Utf8Bytes,
        cursor_row: 2,
        cursor_col: 7,
        term_cols: 80,
        term_rows: 24,
        accept_single: true,
        filesystem_options: FilesystemOptions::default(),
    };
    assert!(matches!(
        daemon.ask(&ask, &snap, &lex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));
    let started = Instant::now();
    // Missing directory offloaded to WorkerPool returns Ok(None) -> UseNative promptly.
    assert_eq!(
        daemon.supply("miss-s", 1, &snap, &[], &[]),
        WireDialogueReply::UseNative
    );
    assert!(started.elapsed() < Duration::from_secs(2));

    // Cancellation race during worker offload: create a directory with many entries,
    // fire Supply on a background thread and immediately cancel; neither must hang 5s.
    let big = tempfile::tempdir().unwrap();
    for i in 0..500 {
        fs::write(big.path().join(format!("item_{i:04}.txt")), "").unwrap();
    }
    let big_cwd = big.path().to_str().unwrap();
    let big_buf = "cat item_0001";
    let big_lex = LexicalFacts::from_encoded(
        big_buf.into(),
        big_buf.len(),
        OffsetEncoding::Utf8Bytes,
        4,
        big_buf.len(),
        CommandPosition::Argument,
        Some("cat".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let big_snap = make_snapshot("race-s", big_cwd, big_buf, "");
    let big_ask = TextAskRequest {
        session_id: "race-s".into(),
        seq: 1,
        ..ask
    };
    assert!(matches!(
        daemon.ask(&big_ask, &big_snap, &big_lex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));

    let sock_for_thread = daemon.socket_path.clone();
    let snap_for_thread = big_snap.clone();
    let supply_handle = std::thread::spawn(move || {
        let stream = UnixStream::connect(&sock_for_thread).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut writer = stream.try_clone().unwrap();
        let mut reader = BufReader::new(stream);
        let hdr = TextSupplyRequest {
            session_id: "race-s".into(),
            seq: 1,
            cand_count: 0,
            fallback_count: 0,
        };
        writeln!(writer, "{}", hdr.header_line()).unwrap();
        snap_for_thread.write_to(&mut writer).unwrap();
        writer.flush().unwrap();
        protocol::read_dialogue_reply(&mut reader).unwrap()
    });
    let cancel_reply = daemon.raw_request(b"cancel race-s 1\n");
    assert_eq!(cancel_reply.trim(), "OK");
    let cancel_started = Instant::now();
    let supply_reply = supply_handle
        .join()
        .expect("supply thread finished promptly");
    assert!(
        cancel_started.elapsed() < Duration::from_secs(2),
        "cancelled offloaded supply must not hang until IO_TIMEOUT"
    );
    assert!(
        matches!(
            supply_reply,
            WireDialogueReply::Nothing | WireDialogueReply::Edit { .. }
        ),
        "supply racing with cancel must return Nothing or valid Edit, never Clear: {supply_reply:?}"
    );
}

#[test]
fn fish_adapter_end_to_end_in_real_pty_shares_unchanged_rust_engine() {
    let Ok(fish_path) = Command::new("which").arg("fish").output() else {
        eprintln!("fish not installed; skipping real-PTY fish test");
        return;
    };
    if !fish_path.status.success() {
        eprintln!("fish not found on PATH; skipping real-PTY fish test");
        return;
    }

    let config_toml = r#"
[abbreviations]
zabbr = "git status"
"#;
    let daemon = RunningDaemon::start(Some(config_toml));
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("hello world.txt"), "x").unwrap();
    fs::write(work.path().join("🦀日本語.txt"), "y").unwrap();

    let adapter = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shell/fish/zacrs.fish");
    let bin = env!("CARGO_BIN_EXE_zsh-autocomplete-rs");
    let result_file = work.path().join("fish_results.txt");

    // Drive fish inside a real PTY, invoking the real `_zacrs_fish_complete`
    // widget bound to Tab across 5 cross-shell Engine scenarios:
    //  1) Engine abbreviation expansion (`zabbr` -> `git status`)
    //  2) Engine filesystem fallback + fish-native quoting (`zacrs_no_comp_cmd hell` -> `zacrs_no_comp_cmd hello\ world.txt `)
    //  3) Unicode scalar span replacement with 4-byte emoji (`zacrs_no_comp_cmd 🦀日` -> `zacrs_no_comp_cmd 🦀日本語.txt `)
    //  4) Engine command typo rescue (`gti` -> `git `)
    //  5) Native fish completion (`zacrs_native_demo al` -> `zacrs_native_demo alpha`)
    let script = format!(
        r#"
set -gx ZACRS_BIN '{bin}'
set -gx XDG_RUNTIME_DIR '{runtime}'
set -gx XDG_CONFIG_HOME '{config}'
cd '{work}'
source '{adapter}'

# Disable fish default file completion for zacrs_no_comp_cmd so Engine FilesystemProvider runs.
complete -c zacrs_no_comp_cmd -f
# Register custom fish native completers for single and multi-candidate cases.
complete -c zacrs_native_demo -f -a 'alpha' -d 'first option'
complete -c zacrs_multi_demo -f -a 'alpha alpine'

function _cap
    set -l v (commandline -b | _zacrs_fish_chomp | string collect -N)
    string escape -- "$v"
end

# 1) Engine-owned abbreviation (defined in config.toml, zero fish-specific Engine code)
commandline -r -- 'zabbr'
commandline -C 5
_zacrs_fish_complete
set -l r1 (_cap)

# 2) Engine-owned filesystem fallback with space quoting owned by fish adapter
commandline -r -- 'zacrs_no_comp_cmd hell'
commandline -C 22
_zacrs_fish_complete
set -l r2 (_cap)

# 3) Unicode emoji + CJK OffsetEncoding::UnicodeScalars replacement
commandline -r -- 'zacrs_no_comp_cmd 🦀日'
commandline -C 20
_zacrs_fish_complete
set -l r3 (_cap)

# 4) Engine-owned typo rescue via minimal `fallback_cmd_hex`
set -l fake_bin '{work}/fake_bin'
mkdir -p "$fake_bin"
printf '#!/bin/sh\n' > "$fake_bin/qxztool"
chmod +x "$fake_bin/qxztool"
set -l saved_path $PATH
set -gx PATH "$fake_bin"
commandline -r -- 'qzxtool'
commandline -C 7
_zacrs_fish_complete
set -l r4 (_cap)
set -gx PATH $saved_path

# 5) Fish native completion via Stage 1 Ask -> GATHER -> Stage 2 Supply -> EDIT
commandline -r -- 'zacrs_native_demo al'
commandline -C 20
_zacrs_fish_complete
set -l r5 (_cap)

# 6) Compound command (`;`) must pass Rule 8.2 (pre_snapshot == post_snapshot)
commandline -r -- 'echo hi; zacrs_no_comp_cmd hell'
commandline -C 31
_zacrs_fish_complete
set -l r6 (_cap)

# 7) Mid-word cursor replaces the full token instead of leaving trailing garbage
commandline -r -- 'zacrs_native_demo alxx'
commandline -C 20
_zacrs_fish_complete
set -l r7 (_cap)

# 8) Rule 8.3 rejects applying a stale edit onto an empty buffer
commandline -r -- ''
commandline -C 0
set -l r8 ""
if _zacrs_fish_apply_edit 'EDIT start=0 end=3 encoding=scalar payload=prequoted chain=0 execute=0 text_hex=666f6f suffix_hex=' 'old' '3' "$PWD" 'unquoted'
    set r8 "UNSAFE_APPLIED"
else
    set -l cur (commandline -b | _zacrs_fish_chomp | string collect -N)
    set r8 "GUARDED:$cur"
end

# 9) Multi-candidate completion falls back cleanly without drawing a stale static frame
commandline -r -- 'zacrs_multi_demo al'
commandline -C 19
_zacrs_fish_complete
set -l r9 (_cap)

# 10) Trailing text after cursor must not get a stray newline injected before suffix
commandline -r -- 'zacrs_no_comp_cmd hell && echo after'
commandline -C 22
_zacrs_fish_complete
set -l r10 (_cap)

# 11) Multiline buffer preserves the newline before the edited token
commandline -r -- (printf 'echo line1\nzacrs_no_comp_cmd hell' | string collect -N)
commandline -C 33
_zacrs_fish_complete
set -l r11 (_cap)

# 12) Quoted and variable-expansion tokens delegate to native_only without corruption
commandline -r -- 'zacrs_no_comp_cmd "hell'
commandline -C 23
_zacrs_fish_complete
set -l r12 (_cap)

# 13) Re-sourcing zacrs.fish must not reset _zacrs_fish_seq and break Tab
source '{adapter}'
commandline -r -- 'zacrs_native_demo al'
commandline -C 20
_zacrs_fish_complete
set -l r13 (_cap)

# 14) Hyphenated command context (`--help`) must not be misparsed by CLI flags
complete -c '--help' -f
commandline -r -- '--help hell'
commandline -C 11
_zacrs_fish_complete
set -l r14 (_cap)

printf 'R1=%s\nR2=%s\nR3=%s\nR4=%s\nR5=%s\nR6=%s\nR7=%s\nR8=%s\nR9=%s\nR10=%s\nR11=%s\nR12=%s\nR13=%s\nR14=%s\n' \
    "$r1" "$r2" "$r3" "$r4" "$r5" "$r6" "$r7" "$r8" "$r9" "$r10" "$r11" "$r12" "$r13" "$r14" > '{out}'
exit 0
"#,
        bin = bin,
        runtime = daemon.runtime_dir().display(),
        config = daemon.config_dir().display(),
        work = work.path().display(),
        adapter = adapter.display(),
        out = result_file.display(),
    );
    let script_path = work.path().join("run.fish");
    fs::write(&script_path, &script).unwrap();

    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut cmd = CommandBuilder::new("fish");
    cmd.args([
        "--no-config",
        "-i",
        "-c",
        &format!("source '{}'", script_path.display()),
    ]);
    cmd.env("HOME", work.path());
    cmd.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(cmd).unwrap();
    drop(pair.slave);

    let mut reader = pair.master.try_clone_reader().unwrap();
    let drain = std::thread::spawn(move || {
        let mut sink = Vec::new();
        let _ = reader.read_to_end(&mut sink);
        sink
    });

    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(st) = child.try_wait().unwrap() {
            break st;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            panic!("fish PTY test timed out");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    drop(pair.master);
    let pty_bytes = drain.join().unwrap_or_default();
    assert!(
        status.success(),
        "fish exited non-zero: {status:?}, pty: {}",
        String::from_utf8_lossy(&pty_bytes)
    );

    let results = fs::read_to_string(&result_file).expect("fish results written");
    let lines: std::collections::HashMap<&str, &str> = results
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect();
    let check = |key: &str, expected: &str| {
        assert_eq!(
            lines.get(key).copied(),
            Some(expected),
            "mismatch for {key}; full results:\n{results}"
        );
    };
    // `string escape -- "$v"` escapes backslashes as `\\` inside `'...'` and
    // newlines as `\n`, so any stray LF would fail exact equality.
    check("R1", "'git status'");
    check("R2", "'zacrs_no_comp_cmd hello\\\\ world.txt '");
    check("R3", "'zacrs_no_comp_cmd 🦀日本語.txt '");
    check("R4", "'qxztool '");
    check("R5", "'zacrs_native_demo alpha'");
    check("R6", "'echo hi; zacrs_no_comp_cmd hello\\\\ world.txt '");
    check("R7", "'zacrs_native_demo alpha'");
    check("R8", "GUARDED:");
    check("R9", "'zacrs_multi_demo al'");
    check(
        "R10",
        "'zacrs_no_comp_cmd hello\\\\ world.txt  && echo after'",
    );
    check(
        "R11",
        r"echo\ line1\nzacrs_no_comp_cmd\ hello\\\ world.txt\ ",
    );
    check("R12", "'zacrs_no_comp_cmd \"hell'");
    check("R13", "'zacrs_native_demo alpha'");
    check("R14", "'--help hello\\\\ world.txt '");
    assert!(
        !String::from_utf8_lossy(&pty_bytes).contains("alpine"),
        "multi-candidate fish fallback must not draw a static unselectable popup frame"
    );
}

#[test]
fn daemon_dialogue_enforces_cancel_virtual_namespace_and_query_bound_prematched() {
    let daemon = RunningDaemon::start(None);
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join("alpha.txt"), "").unwrap();
    let cwd = work.path().to_str().unwrap();

    // 1. Explicit `cancel` discards pending gather so a late Supply is ignored.
    let buf = "cat al";
    let lex = LexicalFacts::from_encoded(
        buf.into(),
        6,
        OffsetEncoding::Utf8Bytes,
        4,
        6,
        CommandPosition::Argument,
        Some("cat".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let snap = make_snapshot("cancel-s", cwd, buf, "");
    let ask = TextAskRequest {
        session_id: "cancel-s".into(),
        seq: 1,
        session_epoch: 1,
        action: DialogueAction::Popup,
        encoding: OffsetEncoding::Utf8Bytes,
        cursor_row: 2,
        cursor_col: 6,
        term_cols: 80,
        term_rows: 24,
        accept_single: true,
        filesystem_options: FilesystemOptions::default(),
    };
    assert!(matches!(
        daemon.ask(&ask, &snap, &lex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));
    assert_eq!(daemon.raw_request(b"cancel cancel-s 1\n").trim(), "OK");
    assert_eq!(
        daemon.supply("cancel-s", 1, &snap, &[], &[]),
        WireDialogueReply::Nothing
    );

    // 2. ShellVirtualNamespace (e.g. PowerShell HKLM:\Sof) suppresses OS FS probe.
    let vbuf = "cd HKLM:\\al";
    let vlex = LexicalFacts::from_encoded(
        vbuf.into(),
        11,
        OffsetEncoding::Utf16CodeUnits,
        3,
        11,
        CommandPosition::Argument,
        Some("cd".into()),
        QuoteState::Unquoted,
        TokenTopology::ShellVirtualNamespace,
        ContextSupport::Verified,
    )
    .unwrap();
    let vsnap = make_snapshot("ps-s", cwd, vbuf, "");
    let vask = TextAskRequest {
        session_id: "ps-s".into(),
        seq: 1,
        session_epoch: 1,
        action: DialogueAction::Tab,
        encoding: OffsetEncoding::Utf16CodeUnits,
        cursor_row: 2,
        cursor_col: 11,
        term_cols: 80,
        term_rows: 24,
        accept_single: true,
        filesystem_options: FilesystemOptions::default(),
    };
    assert!(matches!(
        daemon.ask(&vask, &vsnap, &vlex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));
    assert_eq!(
        daemon.supply("ps-s", 1, &vsnap, &[], &[]),
        WireDialogueReply::UseNative
    );

    // 3. Query-bound `prematched` retains PowerShell-normalized path on exact query.
    let pbuf = "cat sub\\hell";
    let plex = LexicalFacts::from_encoded(
        pbuf.into(),
        12,
        OffsetEncoding::Utf16CodeUnits,
        4,
        12,
        CommandPosition::Argument,
        Some("cat".into()),
        QuoteState::Unquoted,
        TokenTopology::OsPath,
        ContextSupport::Verified,
    )
    .unwrap();
    let psnap = make_snapshot("ps-s", cwd, pbuf, "");
    let pask = TextAskRequest { seq: 2, ..vask };
    assert!(matches!(
        daemon.ask(&pask, &psnap, &plex),
        WireDialogueReply::Gather { seq: 2, .. }
    ));
    let prematched_cand = WireCandidate {
        text: "'./sub/hello world.txt'".into(),
        description: "file".into(),
        kind: "file".into(),
        group_index: 0,
        group_order: String::new(),
        raw_replace_span: None,
        prematched: true,
        payload_kind: Some(PayloadSpelling::PreQuoted),
        suffix: String::new(),
    };
    assert_eq!(
        daemon.supply("ps-s", 2, &psnap, &[prematched_cand], &[]),
        WireDialogueReply::Edit {
            start: 4,
            end: 12,
            encoding: OffsetEncoding::Utf16CodeUnits,
            payload: InsertionPayload::PreQuotedNative {
                text: "'./sub/hello world.txt' ".into(),
            },
            chain: true,
            execute: false,
        }
    );
}

#[test]
fn daemon_dialogue_validates_ask_snapshot_cancel_before_ask_and_directory_suffix() {
    let config_toml = r#"
[suffix]
directory = " "
"#;
    let daemon = RunningDaemon::start(Some(config_toml));
    let work = tempfile::tempdir().unwrap();
    fs::create_dir(work.path().join("my dir")).unwrap();
    let cwd = work.path().to_str().unwrap();

    let buf = "cd my";
    let lex = LexicalFacts::from_encoded(
        buf.into(),
        5,
        OffsetEncoding::Utf8Bytes,
        3,
        5,
        CommandPosition::Argument,
        Some("cd".into()),
        QuoteState::Unquoted,
        TokenTopology::BareWord,
        ContextSupport::Verified,
    )
    .unwrap();
    let ask = TextAskRequest {
        session_id: "val-s".into(),
        seq: 1,
        session_epoch: 1,
        action: DialogueAction::Tab,
        encoding: OffsetEncoding::Utf8Bytes,
        cursor_row: 2,
        cursor_col: 5,
        term_cols: 80,
        term_rows: 24,
        accept_single: true,
        filesystem_options: FilesystemOptions::default(),
    };

    // 1. Mismatched session or buffer slices in `ask` snapshot are rejected at the boundary.
    let bad_session_snap = make_snapshot("other-s", cwd, buf, "");
    assert!(matches!(
        daemon.ask(&ask, &bad_session_snap, &lex),
        WireDialogueReply::Error(ref msg) if msg.contains("mismatched ask snapshot")
    ));
    let bad_buf_snap = make_snapshot("val-s", cwd, "cd other", "");
    assert!(matches!(
        daemon.ask(&ask, &bad_buf_snap, &lex),
        WireDialogueReply::Error(ref msg) if msg.contains("mismatched ask snapshot")
    ));

    // 2. `cancel` arriving before the first `ask` records the high-water mark and blocks delayed `ask(1)`.
    assert_eq!(daemon.raw_request(b"cancel pre-cancel-s 5\n").trim(), "OK");
    let pre_snap = make_snapshot("pre-cancel-s", cwd, buf, "");
    let pre_ask = TextAskRequest {
        session_id: "pre-cancel-s".into(),
        seq: 3,
        ..ask.clone()
    };
    assert_eq!(
        daemon.ask(&pre_ask, &pre_snap, &lex),
        WireDialogueReply::Nothing
    );

    // 3. Configured `directory = " "` suffix stays in `suffix`, never leaked into `UnquotedLiteral.text`.
    let good_snap = make_snapshot("val-s", cwd, buf, "");
    assert!(matches!(
        daemon.ask(&ask, &good_snap, &lex),
        WireDialogueReply::Gather { seq: 1, .. }
    ));
    let dir_cand = WireCandidate {
        text: "my dir".into(),
        description: "directory".into(),
        kind: "directory".into(),
        group_index: 0,
        group_order: String::new(),
        raw_replace_span: None,
        prematched: true,
        payload_kind: Some(PayloadSpelling::Unquoted),
        suffix: String::new(),
    };
    assert_eq!(
        daemon.supply("val-s", 1, &good_snap, &[dir_cand], &[]),
        WireDialogueReply::Edit {
            start: 3,
            end: 5,
            encoding: OffsetEncoding::Utf8Bytes,
            payload: InsertionPayload::UnquotedLiteral {
                text: "my dir".into(),
                suffix: " ".into(),
            },
            chain: true,
            execute: false,
        }
    );
}
