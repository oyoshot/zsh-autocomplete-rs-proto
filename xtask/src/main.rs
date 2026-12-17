use clap::{Args, Parser, Subcommand, ValueEnum};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use tempfile::TempPath;

const ALLOWED_SCRIPTS: &[&str] = &[
    "dev/entrypoint.sh",
    "dev/shell",
    "docs/design/adapter-contract-spec/check.sh",
    "shell/tests/run.sh",
];

#[derive(Debug, Parser)]
#[command(name = "cargo xtask", about = "Repository quality-gate automation")]
struct Cli {
    #[command(subcommand)]
    command: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Check line coverage via cargo-llvm-cov --fail-under-lines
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

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Sharding {
    RoundRobin,
    Slice,
}

impl Sharding {
    fn as_str(self) -> &'static str {
        match self {
            Self::RoundRobin => "round-robin",
            Self::Slice => "slice",
        }
    }
}

#[derive(Debug, Args)]
struct MutantsArgs {
    /// Git ref to restrict mutations with --in-diff
    #[arg(long, value_name = "REF")]
    base: Option<String>,
    /// Include uncommitted working tree changes when diffing against --base
    #[arg(long, requires = "base")]
    working_tree: bool,
    /// Shard specification such as 1/4
    #[arg(long, value_name = "K/N")]
    shard: Option<String>,
    /// Sharding strategy when --shard is passed
    #[arg(long, value_enum, default_value_t = Sharding::RoundRobin)]
    sharding: Sharding,
    /// Parallel cargo-mutants worker count
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    jobs: Option<u32>,
    /// Directory to write mutants.out into (defaults to ./mutants.out)
    #[arg(long, value_name = "DIR")]
    out_dir: Option<PathBuf>,
    /// Limit mutation testing to matching file globs (repeatable)
    #[arg(long = "file", value_name = "GLOB")]
    files: Vec<String>,
    /// Report missed/timed-out mutants without failing the job (still fails on baseline/build errors)
    #[arg(long)]
    advisory: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum MutantsVerdict {
    Pass,
    GateFailed(i32),
    ToolError(i32),
}

fn repo_root() -> Result<PathBuf, String> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("failed to run git rev-parse: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git rev-parse failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text =
        String::from_utf8(output.stdout).map_err(|e| format!("non-UTF-8 git root path: {e}"))?;
    Ok(PathBuf::from(text.trim()))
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

fn resolve_diff_spec(root: &Path, base: &str, working_tree: bool) -> Result<String, String> {
    if working_tree {
        let mb = git_output(root, &["merge-base", base, "HEAD"])?;
        Ok(mb.trim().to_owned())
    } else {
        let verify = format!("{base}^{{commit}}");
        git_output(root, &["rev-parse", "--verify", &verify])?;
        Ok(format!("{base}...HEAD"))
    }
}

fn exit_code_byte(code: Option<i32>) -> u8 {
    match code {
        Some(0) => 0,
        Some(n) => u8::try_from(n).unwrap_or(1),
        None => 1,
    }
}

fn classify_mutants_exit(code: Option<i32>, advisory: bool) -> MutantsVerdict {
    match code {
        Some(0) => MutantsVerdict::Pass,
        // cargo-mutants exits 2 for missed mutants and 3 for timeouts.
        Some(2 | 3) if advisory => MutantsVerdict::Pass,
        Some(c @ (2 | 3)) => MutantsVerdict::GateFailed(c),
        // Exit 4 is baseline test failure; exit 1 or others are CLI/build errors.
        Some(other) => MutantsVerdict::ToolError(other),
        None => MutantsVerdict::ToolError(1),
    }
}

fn validate_parallel_target_dir(
    jobs: Option<u32>,
    has_cargo_target_dir: bool,
) -> Result<(), String> {
    if has_cargo_target_dir && jobs.is_some_and(|n| n > 1) {
        return Err(
            "CARGO_TARGET_DIR is set, so running cargo-mutants with --jobs > 1 causes parallel workers to share one target directory and produce false missed mutants; omit --jobs or pass --jobs 1"
                .to_owned(),
        );
    }
    Ok(())
}

fn is_disallowed_script(path: &str, head: &[u8]) -> bool {
    if ALLOWED_SCRIPTS.contains(&path) {
        return false;
    }
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("zsh" | "rs") => return false,
        Some("sh" | "py" | "bat" | "cmd" | "ps1") => return true,
        _ => {}
    }
    head.starts_with(b"#!") && !head.starts_with(b"#![")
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
    let has_cargo_target_dir = env::var_os("CARGO_TARGET_DIR").is_some_and(|v| !v.is_empty());
    validate_parallel_target_dir(args.jobs, has_cargo_target_dir)?;

    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["mutants", "-p", "zsh-autocomplete-rs"]);

    if let Some(dir) = &args.out_dir {
        fs::create_dir_all(dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        cmd.arg("--output").arg(dir);
    }

    let _diff_path: Option<TempPath> = if let Some(base) = &args.base {
        if args.working_tree {
            let untracked = git_output(
                root,
                &["ls-files", "--others", "--exclude-standard", "--", "src/"],
            )?;
            let untracked_rs: Vec<&str> = untracked
                .lines()
                .map(str::trim)
                .filter(|line| line.ends_with(".rs"))
                .collect();
            if !untracked_rs.is_empty() {
                return Err(format!(
                    "untracked Rust files under src/ would be skipped by --in-diff; stage them (e.g. `git add -N`) first: {}",
                    untracked_rs.join(", ")
                ));
            }
        }

        let rev_spec = resolve_diff_spec(root, base, args.working_tree)?;
        let diff = git_output(root, &["diff", &rev_spec, "--", "src/"])?;
        if diff.trim().is_empty() {
            println!("Mutation test ({base}...HEAD): N/A (no changes under src/)");
            return Ok(ExitCode::SUCCESS);
        }
        let mut temp = tempfile::Builder::new()
            .prefix("zacrs-mutants-")
            .suffix(".diff")
            .tempfile()
            .map_err(|e| format!("failed to create diff temp file: {e}"))?;
        temp.write_all(diff.as_bytes())
            .and_then(|()| temp.as_file().flush())
            .map_err(|e| format!("failed to write diff temp file: {e}"))?;
        // Close the write handle before passing the path to a child process on Windows.
        let path = temp.into_temp_path();
        cmd.arg("--in-diff").arg(&path);
        Some(path)
    } else {
        None
    };

    for glob in &args.files {
        cmd.args(["--file", glob]);
    }
    if let Some(shard) = &args.shard {
        cmd.args(["--shard", shard, "--sharding", args.sharding.as_str()]);
    }
    if let Some(jobs) = args.jobs {
        cmd.args(["--jobs", &jobs.to_string()]);
    }

    let status = cmd
        .status()
        .map_err(|e| format!("failed to run cargo mutants: {e}"))?;
    match classify_mutants_exit(status.code(), args.advisory) {
        MutantsVerdict::Pass => Ok(ExitCode::SUCCESS),
        MutantsVerdict::GateFailed(code) => Ok(ExitCode::from(exit_code_byte(Some(code)))),
        MutantsVerdict::ToolError(code) => Err(format!(
            "cargo mutants exited with status {code} (baseline or build failure)"
        )),
    }
}

fn run_check_scripts(root: &Path) -> Result<ExitCode, String> {
    let tracked = git_output(root, &["ls-files"])?;
    let mut violations = Vec::new();
    for rel in tracked.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let full = root.join(rel);
        let mut head = [0u8; 3];
        let n = match File::open(&full) {
            Ok(mut f) => f.read(&mut head).unwrap_or(0),
            Err(_) => continue,
        };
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
    Ok(ExitCode::from(1))
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let root = match repo_root() {
        Ok(root) => root,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    let result = match &cli.command {
        Task::Coverage(cfg) => run_coverage(&root, cfg),
        Task::Mutants(cfg) => run_mutants(&root, cfg),
        Task::CheckScripts => run_check_scripts(&root),
    };

    match result {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_cargo_mutants_exit_codes() {
        assert_eq!(classify_mutants_exit(Some(0), false), MutantsVerdict::Pass);
        assert_eq!(
            classify_mutants_exit(Some(2), false),
            MutantsVerdict::GateFailed(2)
        );
        assert_eq!(
            classify_mutants_exit(Some(3), false),
            MutantsVerdict::GateFailed(3)
        );
        assert_eq!(classify_mutants_exit(Some(2), true), MutantsVerdict::Pass);
        assert_eq!(classify_mutants_exit(Some(3), true), MutantsVerdict::Pass);
        assert_eq!(
            classify_mutants_exit(Some(4), true),
            MutantsVerdict::ToolError(4)
        );
        assert_eq!(
            classify_mutants_exit(Some(1), true),
            MutantsVerdict::ToolError(1)
        );
        assert_eq!(
            classify_mutants_exit(None, false),
            MutantsVerdict::ToolError(1)
        );
    }

    #[test]
    fn rejects_parallel_mutants_when_cargo_target_dir_is_shared() {
        assert!(validate_parallel_target_dir(None, true).is_ok());
        assert!(validate_parallel_target_dir(Some(1), true).is_ok());
        assert!(validate_parallel_target_dir(Some(2), true).is_err());
        assert!(validate_parallel_target_dir(Some(2), false).is_ok());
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
    fn script_allowlist_flags_new_scripts_and_ignores_rust_inner_attributes() {
        assert!(!is_disallowed_script("dev/shell", b"#!/"));
        assert!(!is_disallowed_script("dev/entrypoint.sh", b"#!/"));
        assert!(!is_disallowed_script("shell/tests/run.sh", b"#!/"));
        assert!(!is_disallowed_script(
            "docs/design/adapter-contract-spec/check.sh",
            b"#!/",
        ));
        assert!(!is_disallowed_script("shell/tests/foo.zsh", b"#!/"));
        assert!(!is_disallowed_script("benches/helpers/mod.rs", b"#!["));
        assert!(is_disallowed_script("dev/quality-gate", b"#!/"));
        assert!(is_disallowed_script("dev/helper.sh", b""));
        assert!(is_disallowed_script("scripts/tool.py", b""));
        assert!(is_disallowed_script("scripts/setup.ps1", b""));
        assert!(is_disallowed_script("scripts/BUILD.BAT", b""));
        assert!(is_disallowed_script("scripts/run.cmd", b""));
    }
}
