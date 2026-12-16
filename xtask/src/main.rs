use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const ALLOWED_SCRIPTS: &[&str] = &[
    "dev/entrypoint.sh",
    "dev/shell",
    "docs/design/adapter-contract-spec/check.sh",
    "shell/tests/run.sh",
];

#[derive(Debug, PartialEq, Eq)]
enum Task {
    Coverage(CoverageArgs),
    Mutants(MutantsArgs),
    CheckScripts,
}

#[derive(Debug, PartialEq, Eq)]
struct CoverageArgs {
    min_lines: String,
    all_tests: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct MutantsArgs {
    base: Option<String>,
    working_tree: bool,
    shard: Option<String>,
    sharding: String,
    jobs: Option<u32>,
    out_dir: Option<PathBuf>,
    files: Vec<String>,
    advisory: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum MutantsVerdict {
    Pass,
    GateFailed(i32),
    ToolError(i32),
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Result<Self, String> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let pid = std::process::id();
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("{prefix}-{pid}-{nanos}-{seq}"));
        fs::create_dir_all(&path)
            .map_err(|e| format!("failed to create temp dir {}: {e}", path.display()))?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn usage() -> &'static str {
    "\
Usage:
  cargo xtask coverage [--min-lines N] [--all-tests]
  cargo xtask mutants [--base REF] [--working-tree] [--shard K/N] [--sharding MODE] [--jobs N] [--out-dir DIR] [--file GLOB]... [--advisory]
  cargo xtask check-scripts"
}

fn parse_args(args: &[String]) -> Result<Option<Task>, String> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err(usage().to_owned());
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" => Ok(None),
        "coverage" => parse_coverage(rest).map(|opt| opt.map(Task::Coverage)),
        "mutants" => parse_mutants(rest).map(|opt| opt.map(Task::Mutants)),
        "check-scripts" => {
            if let Some(arg) = rest.first() {
                if arg == "-h" || arg == "--help" {
                    return Ok(None);
                }
                return Err(format!("unknown option for check-scripts: {arg}"));
            }
            Ok(Some(Task::CheckScripts))
        }
        other => Err(format!("unknown xtask command '{other}'\n{}", usage())),
    }
}

fn next_value<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_coverage(args: &[String]) -> Result<Option<CoverageArgs>, String> {
    let mut min_lines = "85".to_owned();
    let mut all_tests = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--min-lines" => {
                let raw = next_value(args, &mut i, "--min-lines")?;
                raw.parse::<f64>()
                    .map_err(|_| format!("invalid --min-lines value: {raw}"))?;
                min_lines = raw.to_owned();
            }
            "--all-tests" => all_tests = true,
            "-h" | "--help" => return Ok(None),
            other => return Err(format!("unknown option for coverage: {other}")),
        }
        i += 1;
    }
    Ok(Some(CoverageArgs {
        min_lines,
        all_tests,
    }))
}

fn parse_mutants(args: &[String]) -> Result<Option<MutantsArgs>, String> {
    let mut parsed = MutantsArgs {
        base: None,
        working_tree: false,
        shard: None,
        sharding: "round-robin".to_owned(),
        jobs: None,
        out_dir: None,
        files: Vec::new(),
        advisory: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--base" => parsed.base = Some(next_value(args, &mut i, "--base")?.to_owned()),
            "--working-tree" => parsed.working_tree = true,
            "--shard" => parsed.shard = Some(next_value(args, &mut i, "--shard")?.to_owned()),
            "--sharding" => {
                let mode = next_value(args, &mut i, "--sharding")?;
                if mode != "round-robin" && mode != "slice" {
                    return Err(format!("invalid --sharding mode: {mode}"));
                }
                parsed.sharding = mode.to_owned();
            }
            "--jobs" => {
                let raw = next_value(args, &mut i, "--jobs")?;
                let n = raw
                    .parse::<u32>()
                    .map_err(|_| format!("invalid --jobs value: {raw}"))?;
                parsed.jobs = Some(n);
            }
            "--out-dir" => {
                parsed.out_dir = Some(PathBuf::from(next_value(args, &mut i, "--out-dir")?));
            }
            "--file" => parsed
                .files
                .push(next_value(args, &mut i, "--file")?.to_owned()),
            "--advisory" => parsed.advisory = true,
            "-h" | "--help" => return Ok(None),
            other => return Err(format!("unknown option for mutants: {other}")),
        }
        i += 1;
    }
    if parsed.working_tree && parsed.base.is_none() {
        return Err("--working-tree requires --base REF".to_owned());
    }
    Ok(Some(parsed))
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

fn is_disallowed_script(path: &str, head: &[u8]) -> bool {
    if ALLOWED_SCRIPTS.contains(&path) {
        return false;
    }
    if path.ends_with(".zsh") || path.ends_with(".rs") {
        return false;
    }
    if path.ends_with(".sh") || path.ends_with(".py") {
        return true;
    }
    head.starts_with(b"#!") && !head.starts_with(b"#![")
}

fn run_coverage(root: &Path, args: &CoverageArgs) -> Result<ExitCode, String> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root).arg("llvm-cov");
    if !args.all_tests {
        cmd.arg("--lib");
    }
    cmd.args(["--fail-under-lines", &args.min_lines]);
    let status = cmd
        .status()
        .map_err(|e| format!("failed to run cargo llvm-cov: {e}"))?;
    Ok(ExitCode::from(status.code().unwrap_or(1) as u8))
}

fn run_mutants(root: &Path, args: &MutantsArgs) -> Result<ExitCode, String> {
    let temp = TempDir::new("zacrs-mutants")?;
    let out_dir = match &args.out_dir {
        Some(dir) => {
            fs::create_dir_all(dir)
                .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
            dir.clone()
        }
        None => {
            let dir = temp.path().join("out");
            fs::create_dir_all(&dir)
                .map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
            dir
        }
    };

    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        // Strip CARGO_TARGET_DIR so parallel cargo-mutants workers never share
        // one target directory, contend on locks, or run stale Fresh binaries.
        .env_remove("CARGO_TARGET_DIR")
        .args(["mutants", "--output"])
        .arg(&out_dir);

    if let Some(base) = &args.base {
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
        let diff_file = temp.path().join("changes.diff");
        fs::write(&diff_file, diff)
            .map_err(|e| format!("failed to write {}: {e}", diff_file.display()))?;
        cmd.arg("--in-diff").arg(&diff_file);
    }

    for glob in &args.files {
        cmd.args(["--file", glob]);
    }
    if let Some(shard) = &args.shard {
        cmd.args(["--shard", shard, "--sharding", &args.sharding]);
    }
    if let Some(jobs) = args.jobs {
        cmd.args(["--jobs", &jobs.to_string()]);
    }

    let status = cmd
        .status()
        .map_err(|e| format!("failed to run cargo mutants: {e}"))?;
    match classify_mutants_exit(status.code(), args.advisory) {
        MutantsVerdict::Pass => Ok(ExitCode::SUCCESS),
        MutantsVerdict::GateFailed(code) => Ok(ExitCode::from(code as u8)),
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
    let args: Vec<String> = env::args().skip(1).collect();
    let task = match parse_args(&args) {
        Ok(Some(task)) => task,
        Ok(None) => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    let root = match repo_root() {
        Ok(root) => root,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    let result = match &task {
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

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn parses_coverage_and_mutants_and_check_scripts_args() {
        assert_eq!(
            parse_args(&s(&["coverage", "--min-lines", "90", "--all-tests"])).unwrap(),
            Some(Task::Coverage(CoverageArgs {
                min_lines: "90".into(),
                all_tests: true,
            }))
        );
        assert_eq!(
            parse_args(&s(&[
                "mutants",
                "--base",
                "main",
                "--working-tree",
                "--file",
                "src/handoff.rs",
                "--jobs",
                "2",
                "--advisory",
            ]))
            .unwrap(),
            Some(Task::Mutants(MutantsArgs {
                base: Some("main".into()),
                working_tree: true,
                shard: None,
                sharding: "round-robin".into(),
                jobs: Some(2),
                out_dir: None,
                files: vec!["src/handoff.rs".into()],
                advisory: true,
            }))
        );
        assert_eq!(
            parse_args(&s(&["check-scripts"])).unwrap(),
            Some(Task::CheckScripts)
        );
    }

    #[test]
    fn rejects_invalid_arguments() {
        assert!(parse_args(&s(&["mutants", "--working-tree"])).is_err());
        assert!(parse_args(&s(&["coverage", "--min-lines", "abc"])).is_err());
        assert!(parse_args(&s(&["mutants", "--sharding", "random"])).is_err());
        assert!(parse_args(&s(&["unknown"])).is_err());
    }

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
    }
}
