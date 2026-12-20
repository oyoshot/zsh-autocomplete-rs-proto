use clap::{Args, Parser, Subcommand};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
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

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives directly under workspace root")
}

fn git_output(root: &Path, args: &[&str]) -> Result<String, String> {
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
    String::from_utf8(output.stdout)
        .map_err(|e| format!("non-UTF-8 output from git {}: {e}", args.join(" ")))
}

fn split_nul_paths(output: &str) -> impl Iterator<Item = &str> {
    output.split('\0').filter(|path| !path.is_empty())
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
        // Exit 4 is baseline test failure; exit 1 or others are CLI/build errors.
        Some(other) => Err(format!(
            "cargo mutants exited with status {other} (baseline or build failure)"
        )),
        None => Err("cargo mutants terminated by signal".to_owned()),
    }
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
            "CARGO_TARGET_DIR or CARGO_BUILD_TARGET_DIR is set, so running cargo-mutants with --jobs > 1 causes parallel workers to share one target directory and produce false missed mutants; omit --jobs or pass --jobs 1"
                .to_owned(),
        );
    }
    // Pin --jobs 1 explicitly so an inherited CARGO_MUTANTS_JOBS cannot re-enable parallelism.
    Ok(Some(1))
}

fn check_script_path(path: &str) -> Option<bool> {
    if ALLOWED_SCRIPTS.contains(&path) {
        return Some(false);
    }
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    match ext {
        Some(e) if e.eq_ignore_ascii_case("zsh") => {
            let allowed = ALLOWED_ZSH_PREFIXES
                .iter()
                .any(|prefix| path.starts_with(prefix));
            Some(!allowed)
        }
        Some(e)
            if ["sh", "py", "bat", "cmd", "ps1"]
                .iter()
                .any(|disallowed| e.eq_ignore_ascii_case(disallowed)) =>
        {
            Some(true)
        }
        _ => None,
    }
}

fn is_disallowed_script(path: &str, head: &[u8]) -> bool {
    check_script_path(path).unwrap_or_else(|| head.starts_with(b"#!") && !head.starts_with(b"#!["))
}

fn write_diff_file(root: &Path, base: &str) -> Result<Option<TempPath>, String> {
    let untracked = git_output(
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
    let untracked_rs: Vec<&str> = split_nul_paths(&untracked)
        .filter(|path| path.ends_with(".rs"))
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
            base,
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
    let mut cmd = Command::new("cargo");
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
    let has_shared_target_dir = ["CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR"]
        .iter()
        .any(|var| env::var_os(var).is_some_and(|v| !v.is_empty()));
    let effective_jobs = resolve_mutants_jobs(args.jobs, has_shared_target_dir)?;

    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["mutants", "-p", "zsh-autocomplete-rs"]);

    let _diff_path = if let Some(base) = &args.base {
        let Some(path) = write_diff_file(root, base)? else {
            println!("Mutation test (merge-base with {base}): N/A (no changes under src/)");
            return Ok(ExitCode::SUCCESS);
        };
        cmd.arg("--in-diff").arg(&path);
        Some(path)
    } else {
        None
    };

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
    let tracked = git_output(root, &["ls-files", "-z"])?;
    let mut violations = Vec::new();
    for rel in split_nul_paths(&tracked) {
        if let Some(disallowed) = check_script_path(rel) {
            if disallowed {
                violations.push(rel.to_owned());
            }
            continue;
        }
        let full = root.join(rel);
        let meta = match fs::symlink_metadata(&full) {
            Ok(meta) => meta,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("failed to stat {rel}: {err}")),
        };
        if !meta.is_file() {
            continue;
        }
        let mut head = [0u8; 3];
        let mut file = File::open(&full).map_err(|err| format!("failed to open {rel}: {err}"))?;
        let n = file
            .read(&mut head)
            .map_err(|err| format!("failed to read {rel}: {err}"))?;
        if is_disallowed_script(rel, &head[..n]) {
            violations.push(rel.to_owned());
        }
    }

    if violations.is_empty() {
        println!(
            "Script allowlist check: OK ({} allowed script(s))",
            ALLOWED_SCRIPTS.len()
        );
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

    #[test]
    fn classifies_cargo_mutants_exit_codes() {
        assert_eq!(classify_mutants_exit(Some(0), false), Ok(0));
        assert_eq!(classify_mutants_exit(Some(2), false), Ok(2));
        assert_eq!(classify_mutants_exit(Some(3), false), Ok(3));
        assert_eq!(classify_mutants_exit(Some(2), true), Ok(0));
        assert_eq!(classify_mutants_exit(Some(3), true), Ok(0));
        assert!(classify_mutants_exit(Some(4), true).is_err());
        assert!(classify_mutants_exit(Some(1), true).is_err());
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
    fn pins_single_worker_or_rejects_parallel_when_target_dir_is_shared() {
        assert_eq!(resolve_mutants_jobs(None, true), Ok(Some(1)));
        assert_eq!(resolve_mutants_jobs(Some(1), true), Ok(Some(1)));
        assert!(resolve_mutants_jobs(Some(2), true).is_err());
        assert_eq!(resolve_mutants_jobs(None, false), Ok(None));
        assert_eq!(resolve_mutants_jobs(Some(2), false), Ok(Some(2)));
    }

    #[test]
    fn script_allowlist_scopes_zsh_and_checks_shebangs_on_rust_and_unicode_paths() {
        assert!(!is_disallowed_script("dev/shell", b"#!/"));
        assert!(!is_disallowed_script("dev/entrypoint.sh", b"#!/"));
        assert!(!is_disallowed_script("shell/tests/run.sh", b"#!/"));
        assert!(!is_disallowed_script(
            "docs/design/adapter-contract-spec/check.sh",
            b"#!/",
        ));
        assert!(!is_disallowed_script("shell/tests/foo.zsh", b"#!/"));
        assert!(!is_disallowed_script("tests/support/helper.zsh", b""));
        assert!(!is_disallowed_script("benches/zle/startup.zsh", b""));
        assert!(!is_disallowed_script("benches/helpers/mod.rs", b"#!["));

        assert!(is_disallowed_script("dev/helper.zsh", b""));
        assert!(is_disallowed_script("scripts/rust_script.rs", b"#!/"));
        assert!(is_disallowed_script("dev/quality-gate", b"#!/"));
        assert!(is_disallowed_script("dev/helper.sh", b""));
        assert!(is_disallowed_script("scripts/テスト.sh", b""));
        assert!(is_disallowed_script(" leading-space.py", b""));
        assert!(is_disallowed_script("scripts/setup.ps1", b""));
        assert!(is_disallowed_script("scripts/BUILD.BAT", b""));
        assert!(is_disallowed_script("scripts/run.cmd", b""));
    }

    #[test]
    fn nul_path_splitter_preserves_spaces_and_unicode() {
        let paths: Vec<&str> = split_nul_paths(" leading.rs\0src/日本語.rs\0").collect();
        assert_eq!(paths, vec![" leading.rs", "src/日本語.rs"]);
    }
}
