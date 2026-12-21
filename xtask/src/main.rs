use clap::{Args, Parser, Subcommand};
use serde::Deserialize;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};
use tempfile::TempPath;

const ALLOWED_SCRIPTS: &[&str] = &[
    "dev/entrypoint.sh",
    "dev/shell",
    "docs/design/adapter-contract-spec/check.sh",
    "shell/tests/run.sh",
];

const ALLOWED_ZSH_PREFIXES: &[&str] = &["shell/", "tests/support/", "benches/zle/"];

#[derive(Debug, Parser)]
#[command(name = "cargo xtask", about = "Repository quality-gate automation")]
struct Cli {
    #[command(subcommand)]
    command: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Check library line coverage via cargo-llvm-cov --fail-under-lines
    Coverage(CoverageArgs),
    /// Run diff or sharded mutation tests via cargo-mutants
    Mutants(MutantsArgs),
    /// Fail if tracked standalone scripts exist outside the allowlist
    CheckScripts,
}

#[derive(Debug, Args)]
struct CoverageArgs {
    /// Minimum required line coverage percentage
    #[arg(long, default_value_t = 85.0)]
    min_lines: f64,
    /// Run all test targets instead of library unit tests only
    #[arg(long)]
    all_tests: bool,
}

#[derive(Debug, Args)]
struct MutantsArgs {
    /// Git ref to restrict mutations with --in-diff (compares merge-base to working tree)
    #[arg(long, value_name = "REF")]
    base: Option<String>,
    /// Parallel cargo-mutants worker count
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    jobs: Option<u32>,
    /// Report missed/timed-out mutants without failing the job (still fails on baseline/build errors)
    #[arg(long)]
    advisory: bool,
    /// Extra arguments forwarded verbatim to `cargo mutants` after `--`
    #[arg(last = true, value_name = "MUTANTS_ARGS")]
    extra_args: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathClass {
    Allowed,
    Disallowed,
    CheckShebang,
}

#[derive(Deserialize)]
struct CargoMetadata {
    workspace_root: PathBuf,
    target_directory: PathBuf,
}

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives directly under workspace root")
}

fn cargo_bin() -> OsString {
    env::var_os("CARGO")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| OsString::from("cargo"))
}

fn git_output_bytes(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run git {}: {e}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

fn git_output(root: &Path, args: &[&str]) -> Result<String, String> {
    let bytes = git_output_bytes(root, args)?;
    String::from_utf8(bytes)
        .map_err(|e| format!("non-UTF-8 output from git {}: {e}", args.join(" ")))
}

fn split_nul_bytes(output: &[u8]) -> impl Iterator<Item = &[u8]> {
    output.split(|&b| b == 0).filter(|path| !path.is_empty())
}

fn raw_git_path(raw: &[u8]) -> Result<PathBuf, String> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(PathBuf::from(OsStr::from_bytes(raw)))
    }
    #[cfg(not(unix))]
    {
        let s = std::str::from_utf8(raw)
            .map_err(|e| format!("non-UTF-8 path from git ls-files: {e}"))?;
        Ok(PathBuf::from(s))
    }
}

fn exit_code_byte(code: Option<i32>) -> u8 {
    code.and_then(|n| u8::try_from(n).ok()).unwrap_or(1)
}

fn classify_mutants_exit(code: Option<i32>, advisory: bool) -> Result<u8, String> {
    match code {
        Some(0) => Ok(0),
        // cargo-mutants exits 2 for missed mutants and 3 for timeouts.
        Some(2 | 3) if advisory => Ok(0),
        Some(c @ (2 | 3)) => Ok(c as u8),
        Some(4) => Err("cargo mutants exited with status 4 (baseline test failure)".to_owned()),
        Some(other) => Err(format!(
            "cargo mutants exited with status {other} (CLI, configuration, or build failure)"
        )),
        None => Err("cargo mutants terminated by signal".to_owned()),
    }
}

/// Returns true only when `path` stays strictly inside a worker copy directory
/// (relative, no root/drive prefix, and no `..` components that could escape
/// into a sibling directory shared by other workers).
fn is_worker_local_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|c| matches!(c, Component::CurDir | Component::Normal(_)))
}

fn detect_shared_target_dir(root: &Path) -> Result<bool, String> {
    let target_dir_env = env::var_os("CARGO_TARGET_DIR");
    let build_target_dir_env = env::var_os("CARGO_BUILD_TARGET_DIR");
    detect_shared_target_dir_with(
        root,
        target_dir_env.as_deref(),
        build_target_dir_env.as_deref(),
        None,
    )
}

fn detect_shared_target_dir_with(
    root: &Path,
    target_dir_env: Option<&OsStr>,
    build_target_dir_env: Option<&OsStr>,
    cargo_home_override: Option<&Path>,
) -> Result<bool, String> {
    if let Some(val) = target_dir_env
        .filter(|v| !v.is_empty())
        .or_else(|| build_target_dir_env.filter(|v| !v.is_empty()))
    {
        return Ok(!is_worker_local_relative_path(Path::new(val)));
    }

    let mut cmd = Command::new(cargo_bin());
    cmd.current_dir(root)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_BUILD_TARGET_DIR");
    if let Some(home) = cargo_home_override {
        cmd.env("CARGO_HOME", home);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("failed to run cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let meta: CargoMetadata = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("failed to parse cargo metadata: {e}"))?;
    let isolated = meta
        .target_directory
        .strip_prefix(&meta.workspace_root)
        .ok()
        .is_some_and(is_worker_local_relative_path);
    Ok(!isolated)
}

fn resolve_mutants_jobs(
    requested: Option<u32>,
    has_shared_target_dir: bool,
) -> Result<Option<u32>, String> {
    if !has_shared_target_dir {
        return Ok(requested);
    }
    if requested.is_some_and(|n| n > 1) {
        return Err(
            "a shared Cargo target directory is configured (absolute/parent-escaping CARGO_TARGET_DIR or Cargo [build] target-dir), so running cargo-mutants with --jobs > 1 causes parallel workers to share one target directory and produce false missed mutants; omit --jobs, pass --jobs 1, or set a worker-local relative CARGO_TARGET_DIR such as `target`"
                .to_owned(),
        );
    }
    // Pin --jobs 1 explicitly so an inherited CARGO_MUTANTS_JOBS cannot re-enable parallelism.
    Ok(Some(1))
}

fn classify_script_path(path: &str) -> PathClass {
    if ALLOWED_SCRIPTS.contains(&path) {
        return PathClass::Allowed;
    }
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    match ext {
        Some(e) if e.eq_ignore_ascii_case("zsh") => {
            if ALLOWED_ZSH_PREFIXES
                .iter()
                .any(|prefix| path.starts_with(prefix))
            {
                PathClass::Allowed
            } else {
                PathClass::Disallowed
            }
        }
        Some(e)
            if ["sh", "py", "bat", "cmd", "ps1"]
                .iter()
                .any(|disallowed| e.eq_ignore_ascii_case(disallowed)) =>
        {
            PathClass::Disallowed
        }
        _ => PathClass::CheckShebang,
    }
}

fn has_script_shebang(head: &[u8]) -> bool {
    head.starts_with(b"#!") && !head.starts_with(b"#![")
}

fn write_diff_file(root: &Path, base: &str) -> Result<Option<TempPath>, String> {
    if base.starts_with('-') {
        return Err(format!(
            "invalid --base ref `{base}`: ref must not start with '-'"
        ));
    }
    let commit_spec = format!("{base}^{{commit}}");
    let resolved = git_output(
        root,
        &["rev-parse", "--verify", "--end-of-options", &commit_spec],
    )?;
    let base_commit = resolved.trim();

    let untracked = git_output_bytes(
        root,
        &[
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
            "--",
            "src/",
        ],
    )?;
    let untracked_rs: Vec<String> = split_nul_bytes(&untracked)
        .filter(|path| path.ends_with(b".rs"))
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    if !untracked_rs.is_empty() {
        return Err(format!(
            "untracked Rust files under src/ would be skipped by --in-diff; stage them (e.g. `git add -N`) first: {}",
            untracked_rs.join(", ")
        ));
    }

    let diff = git_output(
        root,
        &[
            "-c",
            "core.quotepath=false",
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--no-relative",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "--merge-base",
            base_commit,
            "--",
            "src/",
        ],
    )?;
    if diff.trim().is_empty() {
        return Ok(None);
    }

    let mut temp = tempfile::Builder::new()
        .prefix("zacrs-mutants-")
        .suffix(".diff")
        .tempfile()
        .map_err(|e| format!("failed to create diff temp file: {e}"))?;
    temp.write_all(diff.as_bytes())
        .map_err(|e| format!("failed to write diff temp file: {e}"))?;
    Ok(Some(temp.into_temp_path()))
}

fn run_coverage(root: &Path, args: &CoverageArgs) -> Result<ExitCode, String> {
    let min_lines = args.min_lines.to_string();
    let mut cmd = Command::new(cargo_bin());
    cmd.current_dir(root)
        .args(["llvm-cov", "-p", "zsh-autocomplete-rs"]);
    if !args.all_tests {
        cmd.arg("--lib");
    }
    cmd.args(["--fail-under-lines", &min_lines]);
    let status = cmd
        .status()
        .map_err(|e| format!("failed to run cargo llvm-cov: {e}"))?;
    Ok(ExitCode::from(exit_code_byte(status.code())))
}

fn run_mutants(root: &Path, args: &MutantsArgs) -> Result<ExitCode, String> {
    let _diff_path = if let Some(base) = &args.base {
        let Some(path) = write_diff_file(root, base)? else {
            println!("Mutation test (merge-base with {base}): N/A (no changes under src/)");
            return Ok(ExitCode::SUCCESS);
        };
        Some(path)
    } else {
        None
    };

    let has_shared_target_dir = detect_shared_target_dir(root)?;
    let effective_jobs = resolve_mutants_jobs(args.jobs, has_shared_target_dir)?;
    if has_shared_target_dir && args.jobs.is_none() {
        eprintln!(
            "note: shared Cargo target directory detected; pinning cargo-mutants to --jobs 1"
        );
    }

    let mut cmd = Command::new(cargo_bin());
    cmd.current_dir(root)
        .args(["mutants", "-p", "zsh-autocomplete-rs"]);
    if let Some(path) = &_diff_path {
        cmd.arg("--in-diff").arg(path);
    }
    if let Some(jobs) = effective_jobs {
        cmd.args(["--jobs", &jobs.to_string()]);
    }
    cmd.args(&args.extra_args);

    let status = cmd
        .status()
        .map_err(|e| format!("failed to run cargo mutants: {e}"))?;
    let code = classify_mutants_exit(status.code(), args.advisory)?;
    Ok(ExitCode::from(code))
}

fn run_check_scripts(root: &Path) -> Result<ExitCode, String> {
    let tracked = git_output_bytes(root, &["ls-files", "-z"])?;
    let mut violations = Vec::new();
    let mut head = Vec::with_capacity(3);
    for raw in split_nul_bytes(&tracked) {
        let display = String::from_utf8_lossy(raw);
        match classify_script_path(&display) {
            PathClass::Allowed => continue,
            PathClass::Disallowed => {
                violations.push(display.into_owned());
                continue;
            }
            PathClass::CheckShebang => {}
        }
        let rel = raw_git_path(raw)?;
        let full = root.join(&rel);
        let meta = match fs::symlink_metadata(&full) {
            Ok(meta) => meta,
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("failed to stat {display}: {err}")),
        };
        if !meta.is_file() {
            continue;
        }
        head.clear();
        File::open(&full)
            .map_err(|err| format!("failed to open {display}: {err}"))?
            .take(3)
            .read_to_end(&mut head)
            .map_err(|err| format!("failed to read {display}: {err}"))?;
        if has_script_shebang(&head) {
            violations.push(display.into_owned());
        }
    }

    if violations.is_empty() {
        println!("Script allowlist check: OK");
        return Ok(ExitCode::SUCCESS);
    }

    eprintln!(
        "FAIL: unexpected standalone script(s) found. Put repository automation in `xtask/` instead:"
    );
    for path in &violations {
        eprintln!("  {path}");
    }
    Ok(ExitCode::FAILURE)
}

fn run() -> Result<ExitCode, String> {
    let cli = Cli::parse();
    let root = workspace_root();
    match &cli.command {
        Task::Coverage(cfg) => run_coverage(root, cfg),
        Task::Mutants(cfg) => run_mutants(root, cfg),
        Task::CheckScripts => run_check_scripts(root),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_git_repo(root: &Path) {
        for args in [
            &["init"][..],
            &["config", "user.email", "test@example.com"][..],
            &["config", "user.name", "Test"][..],
            &["config", "commit.gpgsign", "false"][..],
        ] {
            git_output(root, args).unwrap();
        }
    }

    fn init_minimal_crate(root: &Path) {
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"dummy\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(root.join("src/lib.rs"), "").unwrap();
    }

    #[test]
    fn classifies_cargo_mutants_exit_codes() {
        assert_eq!(classify_mutants_exit(Some(0), false), Ok(0));
        assert_eq!(classify_mutants_exit(Some(2), false), Ok(2));
        assert_eq!(classify_mutants_exit(Some(3), false), Ok(3));
        assert_eq!(classify_mutants_exit(Some(2), true), Ok(0));
        assert_eq!(classify_mutants_exit(Some(3), true), Ok(0));
        let baseline_err = classify_mutants_exit(Some(4), true).unwrap_err();
        assert!(baseline_err.contains("baseline"), "{baseline_err}");
        let cli_err = classify_mutants_exit(Some(1), true).unwrap_err();
        assert!(cli_err.contains("CLI"), "{cli_err}");
        let signal_err = classify_mutants_exit(None, false).unwrap_err();
        assert!(signal_err.contains("signal"), "{signal_err}");
    }

    #[test]
    fn maps_wide_or_negative_exit_codes_without_truncating_to_success() {
        assert_eq!(exit_code_byte(Some(0)), 0);
        assert_eq!(exit_code_byte(Some(2)), 2);
        assert_eq!(exit_code_byte(Some(256)), 1);
        assert_eq!(exit_code_byte(Some(-1)), 1);
        assert_eq!(exit_code_byte(None), 1);
    }

    #[test]
    fn pins_or_rejects_jobs_when_target_dir_is_shared() {
        assert_eq!(resolve_mutants_jobs(None, true), Ok(Some(1)));
        assert_eq!(resolve_mutants_jobs(Some(1), true), Ok(Some(1)));
        assert!(resolve_mutants_jobs(Some(2), true).is_err());
        assert_eq!(resolve_mutants_jobs(None, false), Ok(None));
        assert_eq!(resolve_mutants_jobs(Some(2), false), Ok(Some(2)));
    }

    #[test]
    fn detects_shared_target_dir_across_env_and_cargo_config() {
        // Use a minimal crate under the temp dir so ancestor configs under $HOME
        // (such as ~/.cargo/config.toml) cannot affect the clean-home case.
        let dummy = tempfile::tempdir().unwrap();
        init_minimal_crate(dummy.path());
        let root = dummy.path();
        let abs = root.join("external-target");

        // Worker-local relative env target-dirs stay isolated per copy.
        for rel in ["target", "./target", "sub/target"] {
            assert!(
                !detect_shared_target_dir_with(root, Some(OsStr::new(rel)), None, None).unwrap(),
                "{rel}"
            );
        }
        assert!(
            !detect_shared_target_dir_with(root, None, Some(OsStr::new("target")), None).unwrap()
        );

        // Absolute and parent-escaping env target-dirs are shared across sibling worker copies.
        for shared in [
            abs.as_os_str(),
            OsStr::new("../shared"),
            OsStr::new("a/../../b"),
        ] {
            assert!(
                detect_shared_target_dir_with(root, Some(shared), None, None).unwrap(),
                "{shared:?}"
            );
        }
        assert!(detect_shared_target_dir_with(root, None, Some(abs.as_os_str()), None).unwrap());

        // With env unset, inspect Cargo's effective configuration via CARGO_HOME.
        let clean_home = tempfile::tempdir().unwrap();
        assert!(!detect_shared_target_dir_with(root, None, None, Some(clean_home.path())).unwrap());

        let shared_home = tempfile::tempdir().unwrap();
        let shared_target = shared_home.path().join("shared-target");
        let escaped = shared_target.to_string_lossy().replace('\\', "\\\\");
        fs::write(
            shared_home.path().join("config.toml"),
            format!("[build]\ntarget-dir = \"{escaped}\"\n"),
        )
        .unwrap();
        assert!(detect_shared_target_dir_with(root, None, None, Some(shared_home.path())).unwrap());

        // Workspace-local .cargo/config.toml with parent-escaping relative target-dir is also shared.
        fs::create_dir_all(root.join(".cargo")).unwrap();
        fs::write(
            root.join(".cargo/config.toml"),
            "[build]\ntarget-dir = \"../shared-target\"\n",
        )
        .unwrap();
        assert!(detect_shared_target_dir_with(root, None, None, Some(clean_home.path())).unwrap());
    }

    #[test]
    fn classifies_script_paths_and_shebangs() {
        for path in [
            "dev/shell",
            "dev/entrypoint.sh",
            "shell/tests/run.sh",
            "docs/design/adapter-contract-spec/check.sh",
            "shell/tests/foo.zsh",
            "tests/support/helper.zsh",
            "benches/zle/startup.zsh",
        ] {
            assert_eq!(classify_script_path(path), PathClass::Allowed, "{path}");
        }

        for path in [
            "dev/helper.zsh",
            "dev/helper.sh",
            "scripts/テスト.sh",
            " leading-space.py",
            "scripts/setup.ps1",
            "scripts/BUILD.BAT",
            "scripts/run.cmd",
        ] {
            assert_eq!(classify_script_path(path), PathClass::Disallowed, "{path}");
        }

        for path in ["benches/helpers/mod.rs", "dev/quality-gate"] {
            assert_eq!(
                classify_script_path(path),
                PathClass::CheckShebang,
                "{path}"
            );
        }

        assert!(has_script_shebang(b"#!/"));
        assert!(!has_script_shebang(b"#!["));
        assert!(!has_script_shebang(b"fn "));
    }

    #[test]
    fn write_diff_file_enforces_untracked_rust_and_ignores_user_diff_config() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_git_repo(root);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), "pub fn f() -> u32 { 1 }\n").unwrap();
        fs::write(root.join("README.md"), "hello\n").unwrap();
        git_output(root, &["add", "."]).unwrap();
        git_output(root, &["commit", "-m", "init"]).unwrap();

        // Hostile git diff config must not break --in-diff prefixes.
        git_output(root, &["config", "diff.noprefix", "true"]).unwrap();
        git_output(root, &["config", "diff.mnemonicPrefix", "true"]).unwrap();

        // Option-like base ref is rejected.
        assert!(write_diff_file(root, "--output=evil").is_err());

        // Changes outside src/ yield None.
        fs::write(root.join("README.md"), "changed\n").unwrap();
        assert!(write_diff_file(root, "HEAD").unwrap().is_none());

        // Untracked src/*.rs is rejected until tracked (e.g. git add -N).
        fs::write(root.join("src/new.rs"), "pub fn g() -> u32 { 2 }\n").unwrap();
        let err = write_diff_file(root, "HEAD").unwrap_err();
        assert!(err.contains("src/new.rs"), "{err}");

        git_output(root, &["add", "-N", "src/new.rs"]).unwrap();
        let diff_path = write_diff_file(root, "HEAD").unwrap().unwrap();
        let diff_text = fs::read_to_string(&diff_path).unwrap();
        assert!(diff_text.contains("+++ b/src/new.rs"), "{diff_text}");
    }

    #[test]
    fn run_check_scripts_catches_violations_and_tolerates_attributes_and_deleted_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        init_git_repo(root);
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("dev")).unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "#![allow(dead_code)]\npub fn f() {}\n",
        )
        .unwrap();
        fs::write(root.join("dev/shell"), "#!/bin/sh\necho ok\n").unwrap();
        fs::write(root.join("deleted.txt"), "gone\n").unwrap();
        git_output(root, &["add", "."]).unwrap();
        fs::remove_file(root.join("deleted.txt")).unwrap();

        assert_eq!(run_check_scripts(root).unwrap(), ExitCode::SUCCESS);

        // Extensionless shebang script fails the check.
        fs::write(root.join("dev/rogue"), "#!/usr/bin/env bash\n").unwrap();
        git_output(root, &["add", "dev/rogue"]).unwrap();
        assert_eq!(run_check_scripts(root).unwrap(), ExitCode::FAILURE);
    }
}
