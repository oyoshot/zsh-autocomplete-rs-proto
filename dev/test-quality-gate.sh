#!/bin/sh
# Black-box regression tests for dev/quality-gate using temporary git repos and stub cargo.
set -eu

script_dir=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
gate=$script_dir/quality-gate
tmpdir=$(mktemp -d "${TMPDIR:-/tmp}/zacrs-gate-test.XXXXXX")
trap 'rm -rf -- "$tmpdir"' EXIT INT TERM HUP

fail() {
    printf 'FAIL: %s\n' "$1" >&2
    exit 1
}

assert_eq() {
    if [ "$1" != "$2" ]; then
        fail "$3 (expected '$2', got '$1')"
    fi
}

assert_contains() {
    case "$1" in
        *"$2"*) ;;
        *) fail "$3 (missing '$2' in output: $1)" ;;
    esac
}

init_repo() {
    repo=$1
    mkdir -p "$repo/src"
    git -C "$repo" init -q -b main
    git -C "$repo" config user.name test
    git -C "$repo" config user.email test@example.com
    git -C "$repo" config commit.gpgsign false
    printf 'fn base() {}\n' > "$repo/src/lib.rs"
    git -C "$repo" add src/lib.rs
    git -C "$repo" commit -q -m "base"
}

make_stub_bin() {
    bin_dir=$1
    mkdir -p "$bin_dir"
    cat > "$bin_dir/cargo" <<'EOF'
#!/bin/sh
set -eu
sub=$1
shift
case "$sub" in
    llvm-cov)
        out=''
        while [ "$#" -gt 0 ]; do
            case "$1" in
                --output-path) out=$2; shift 2 ;;
                *) shift ;;
            esac
        done
        cp "$MOCK_LCOV" "$out"
        exit "${MOCK_EXIT:-0}"
        ;;
    mutants)
        if [ -n "${MOCK_ENV_LOG:-}" ]; then
            printf 'CARGO_TARGET_DIR=%s\n' "${CARGO_TARGET_DIR:-<unset>}" > "$MOCK_ENV_LOG"
        fi
        out=''
        while [ "$#" -gt 0 ]; do
            case "$1" in
                --output) out=$2; shift 2 ;;
                *) shift ;;
            esac
        done
        if [ -n "${MOCK_OUTCOMES:-}" ]; then
            mkdir -p "$out/mutants.out"
            cp "$MOCK_OUTCOMES" "$out/mutants.out/outcomes.json"
        fi
        exit "${MOCK_EXIT:-0}"
        ;;
    *)
        exit 99 ;;
esac
EOF
    chmod +x "$bin_dir/cargo"
}

stub_bin=$tmpdir/bin
make_stub_bin "$stub_bin"

# 1. coverage: LF/LH totals, diff coverage pass/fail, and empty diff N/A
repo=$tmpdir/cov
init_repo "$repo"
git -C "$repo" checkout -q -b feat
cat > "$repo/src/sample.rs" <<'EOF'
fn a() {
    let x = 1;
    let y = 2;
}
EOF
git -C "$repo" add src/sample.rs
git -C "$repo" commit -q -m "add sample"

cat > "$tmpdir/lcov.info" <<EOF
SF:$repo/src/sample.rs
DA:1,1
DA:2,1
DA:3,0
LF:10
LH:9
end_of_record
EOF

rc=0
out=$(cd "$repo" && PATH="$stub_bin:$PATH" MOCK_LCOV="$tmpdir/lcov.info" \
    "$gate" coverage --base main --min-total 85 --min-diff 85 2>&1) || rc=$?
assert_eq "$rc" 1 "coverage should fail when diff coverage is below threshold"
assert_contains "$out" "Total line coverage: 9/10 (90.00%" "coverage should prefer LF/LH totals"
assert_contains "$out" "Diff line coverage (main...HEAD): 2/3 (66.67%" "coverage should report diff ratio"
assert_contains "$out" "src/sample.rs:3" "coverage should list uncovered changed line"
printf 'ok: coverage LF/LH totals and diff failure\n'

rc=0
out=$(cd "$repo" && PATH="$stub_bin:$PATH" MOCK_LCOV="$tmpdir/lcov.info" \
    "$gate" coverage --base HEAD --min-total 85 --min-diff 85 2>&1) || rc=$?
assert_eq "$rc" 0 "coverage should pass when diff has no changed executable lines"
assert_contains "$out" "N/A (0 changed executable lines)" "coverage should report N/A for empty diff"
printf 'ok: coverage empty diff is N/A\n'

# 2. mutants: timeout counts against score, unviable excluded, CARGO_TARGET_DIR stripped
cat > "$tmpdir/outcomes-fail.json" <<'EOF'
{
  "outcomes": [
    {"scenario": "Baseline", "summary": "Success"},
    {"scenario": {"Mutant": {"file": "src/sample.rs", "name": "src/sample.rs:1:1: caught1"}}, "summary": "CaughtMutant"},
    {"scenario": {"Mutant": {"file": "src/sample.rs", "name": "src/sample.rs:2:1: caught2"}}, "summary": "CaughtMutant"},
    {"scenario": {"Mutant": {"file": "src/sample.rs", "name": "src/sample.rs:3:1: missed1"}}, "summary": "MissedMutant"},
    {"scenario": {"Mutant": {"file": "src/sample.rs", "name": "src/sample.rs:4:1: timeout1"}}, "summary": "Timeout"},
    {"scenario": {"Mutant": {"file": "src/sample.rs", "name": "src/sample.rs:5:1: unviable1"}}, "summary": "Unviable"}
  ]
}
EOF

env_log=$tmpdir/env.log
rc=0
out=$(cd "$repo" && PATH="$stub_bin:$PATH" CARGO_TARGET_DIR="/should/be/unset" \
    MOCK_ENV_LOG="$env_log" MOCK_OUTCOMES="$tmpdir/outcomes-fail.json" MOCK_EXIT=2 \
    "$gate" mutants --base main --min-score 85 2>&1) || rc=$?
assert_eq "$rc" 1 "mutants should fail at 50%"
assert_contains "$out" "2/4 (50.00%, threshold >= 85.00%; 1 missed, 1 timeout, 1 unviable)" "mutants score math"
assert_contains "$out" "[MissedMutant] src/sample.rs:3:1: missed1" "mutants should list missed"
assert_contains "$out" "[Timeout] src/sample.rs:4:1: timeout1" "mutants should list timeout"
assert_eq "$(cat "$env_log")" "CARGO_TARGET_DIR=<unset>" "mutants must strip CARGO_TARGET_DIR"
printf 'ok: mutants score math, failure output, and CARGO_TARGET_DIR isolation\n'

# 3. mutants: baseline failure and non-0/2 exit codes must fail with exit 2
cat > "$tmpdir/outcomes-bad-base.json" <<'EOF'
{"outcomes": [{"scenario": "Baseline", "summary": "Failure"}]}
EOF
rc=0
out=$(cd "$repo" && PATH="$stub_bin:$PATH" MOCK_OUTCOMES="$tmpdir/outcomes-bad-base.json" MOCK_EXIT=0 \
    "$gate" mutants --base main --min-score 85 2>&1) || rc=$?
assert_eq "$rc" 2 "mutants must reject failed baseline"
assert_contains "$out" "unmutated baseline failed" "baseline failure message"

rc=0
out=$(cd "$repo" && PATH="$stub_bin:$PATH" MOCK_OUTCOMES="$tmpdir/outcomes-fail.json" MOCK_EXIT=1 \
    "$gate" mutants --base main --min-score 85 2>&1) || rc=$?
assert_eq "$rc" 2 "mutants must reject non-0/2 cargo mutants exit status"
printf 'ok: mutants rejects failed baseline and unexpected exit status\n'

# 4. guard: detects gate files and added skip attributes, ignores removed lines
repo_g=$tmpdir/guard
init_repo "$repo_g"
git -C "$repo_g" checkout -q -b feat
mkdir -p "$repo_g/.cargo"
printf 'exclude_globs = []\n' > "$repo_g/.cargo/mutants.toml"
cat > "$repo_g/src/lib.rs" <<'EOF'
#[mutants::skip]
#[cfg_attr(coverage, coverage(off))]
fn base() {}
EOF
git -C "$repo_g" add .cargo/mutants.toml src/lib.rs
git -C "$repo_g" commit -q -m "touch gate and skip"

summary=$tmpdir/summary.md
rc=0
out=$(cd "$repo_g" && GITHUB_STEP_SUMMARY="$summary" \
    "$gate" guard --base main --github-annotations --strict 2>&1) || rc=$?
assert_eq "$rc" 1 "guard --strict must fail when findings exist"
assert_contains "$out" "[gate-file] .cargo/mutants.toml: quality gate configuration or workflow was modified" "guard should flag gate file"
assert_contains "$out" "::warning file=.cargo/mutants.toml::Quality gate review required:" "guard should emit file-level warning without line="
assert_contains "$out" "[skip-attribute] src/lib.rs:1: added line matches \`mutants::skip\`" "guard should flag mutants::skip"
assert_contains "$out" "::warning file=src/lib.rs,line=1::Quality gate review required:" "guard should emit line-level warning"
assert_contains "$out" "[skip-attribute] src/lib.rs:2: added line matches \`coverage(off)\`" "guard should flag coverage(off)"
assert_contains "$(cat "$summary")" "| \`gate-file\` | \`.cargo/mutants.toml\` |" "guard should write step summary"

# Removing skip attributes should not trigger guard
printf 'fn base() {}\n' > "$repo_g/src/lib.rs"
git -C "$repo_g" add src/lib.rs
git -C "$repo_g" commit -q -m "remove skips"
rc=0
out=$(cd "$repo_g" && "$gate" guard --base HEAD~1 --strict 2>&1) || rc=$?
assert_eq "$rc" 0 "guard should ignore removed skip attributes"
printf 'ok: guard detects gate edits and added skips while ignoring removals\n'
