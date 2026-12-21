# Development

## Start a manual session

With a running Podman or Docker engine:

```sh
dev/shell
```

This builds the current checkout in a Debian 13 / Rust 1.98.0 container and opens
Zsh as a non-root user. After installing the binary, the launcher stops any
existing daemon in the disposable session. The launcher also installs and
compiles the shell files. Zsh sources the installed plugin, which starts the
session's daemon. The host needs no Rust or Zsh installation. The first run
downloads the image and dependencies.

On macOS, start Docker Desktop or a Podman machine first. The engine must be able
to mount the checkout and the host temporary directory. The container runs Linux
on either host; testing the macOS binary still requires native macOS checks.

Podman is selected when available. Use `CONTAINER_ENGINE=docker dev/shell` to
select Docker, or `dev/shell --release` for a release build. With Docker, the
checkout must be readable by container UID 1000; rootless Podman maps your user
to the container user.

The launcher passes `TERM` and optional `COLORTERM`. If host `infocmp` is available,
it also imports the terminal description. Unknown terminal entries cause an
error; install host `infocmp` if your terminal is not covered by the image.

## Session boundaries

| Input or state | Location / lifetime |
| --- | --- |
| Checkout, including uncommitted files and project Cargo configuration | `/src`, read-only bind mount |
| Installed binary | Private snapshot of the successful startup build |
| Shell adapter | Private compiled snapshot from the same checkout |
| HOME, shell settings/history, zacrs state, `/tmp`, `/run` and daemon | Disposable per session |
| Sample Git project | `~/work`, writable and disposable |
| Cargo dependency caches | Persistent container volumes |
| Cargo target cache | Persistent volume per image ID and canonical checkout path |

Your personal HOME, installed zacrs and daemon socket are not mounted. Multiple
sessions can run alongside your normal shell. Start a new session after editing
source to use the new build; a failed build does not open a shell with an old binary.

Exit with `exit` or Ctrl-D to discard the container and its runtime state. Build
caches remain. After a terminal disconnect or runtime crash, inspect leftovers
with `podman ps --filter label=dev.zacrs.manual=true` (substitute `docker` as needed)
and stop the specific container.

The launcher disables SELinux label separation for this container to read bind
mounts without relabeling host files. Use it with trusted checkouts; it is not a
security sandbox for malicious code.

## Manual checks

Edit configuration inside the session. To try the abbreviation examples:

```sh
cp /opt/zacrs/fixtures/config.toml ~/.config/zacrs/config.toml
```

- Type `gs`, open completion with Tab, and check Enter and Space against
  [configuration.md](configuration.md).
- Try file completion in `~/work`, including spaces and Japanese filenames,
  `git switch`, directory changes, Ctrl-C and resizing with a popup visible.
- Add files or branches to check cache invalidation.
- Open two sessions and verify that configuration changes and stopping one
  daemon leave the other session and the host unaffected. Restart a session to
  verify its configuration, history and test files were discarded.

For a scripted startup check:

```sh
dev/shell -- -c 'zsh-autocomplete-rs daemon status; cargo --version'
```

Without a terminal this does not allocate a PTY or test interactive completion.

## Automated tests and platform coverage

Run native checks with Rust and Zsh installed:

```sh
CARGO_TARGET_DIR=target cargo test --workspace
sh shell/tests/run.sh
cargo fmt --all --check
CARGO_TARGET_DIR=target cargo clippy --workspace --all-targets --all-features -- -D warnings
```

`cargo test` includes a Zsh initialization and daemon smoke test;
`shell/tests/run.sh` runs shell regression tests with temporary application
directories. CI runs the tests on Linux and macOS, and formatting and Clippy
on Linux.

### Coverage and mutation gates

Use `cargo xtask` to run the same coverage, mutation, and script-allowlist
checks locally that CI runs on pull requests. Install `cargo-llvm-cov` and
`cargo-mutants` once before running them:

```sh
rustup component add llvm-tools-preview
cargo install --locked cargo-llvm-cov cargo-mutants
```

Check library line coverage (default threshold: 85% via
`cargo llvm-cov --fail-under-lines`):

```sh
cargo xtask coverage
```

Pass `--all-tests` when you want a local coverage report that also includes
integration tests (`tests/`), such as PTY and daemon lifecycle tests not run by
the CI library coverage gate. Each integration test subprocess forwards
`LLVM_PROFILE_FILE` when set so `.profraw` files do not land in temporary
working directories.

Check mutants selected by `cargo mutants --in-diff` (requires zero missed
mutants and zero timeouts for changed engine hunks; compares the merge-base
with `main` against the current working tree):

```sh
cargo xtask mutants --base main
```

Forward extra `cargo-mutants` flags after `--`, for example
`cargo xtask mutants -- --file src/handoff.rs`. `.cargo/mutants.toml` runs
library unit tests (`--lib`) and excludes the OS/TTY/process boundary modules
(`src/main.rs`, `src/tty.rs`, `src/lifecycle.rs`, and `src/client.rs`), which
are covered by PTY and ZLE integration tests. `cargo xtask mutants` preserves
`CARGO_TARGET_DIR` and `CARGO_BUILD_TARGET_DIR`; when a shared target directory
is configured (an absolute or parent-escaping `CARGO_TARGET_DIR`/`CARGO_BUILD_TARGET_DIR`,
or a Cargo `[build] target-dir` outside the workspace), it pins `--jobs 1` and
refuses explicit `--jobs > 1` so parallel workers do not collide on one target
directory and produce false missed mutants (a worker-local relative
`CARGO_TARGET_DIR` without `..`, such as `CARGO_TARGET_DIR=target`, stays
isolated per worker copy). It leaves
`mutants.out/` in place for inspection and, with `--base`, fails if untracked
`.rs` files exist under `src/` so new modules are not silently skipped.

Check that no unexpected standalone scripts (`.sh`, `.py`, `.ps1`, `.bat`,
`.cmd`, non-adapter `.zsh`, or shebang files) were added:

```sh
cargo xtask check-scripts
```

The nightly workflow (`.github/workflows/mutants-nightly.yml`) runs the full
engine mutation suite across eight round-robin shards (`0/8` through `7/8`) in
`--advisory` mode so baseline and build errors fail the job while missed and
timed-out mutants are summarized in the workflow step summary and uploaded as
artifacts.

### Proof harnesses

Some unit tests are also [Kani](https://model-checking.github.io/kani/) proof
harnesses: they carry `#[cfg_attr(kani, kani::proof)]` next to `#[test]` and
draw their inputs from `bolero::check!()`. `cargo test` runs them against
random inputs, so they need no extra tooling. Kani checks the same body
against every input, including panics and arithmetic overflow:

```sh
cargo install --locked kani-verifier && cargo kani setup
(ulimit -v 4000000; CARGO_TARGET_DIR=target cargo kani --tests)
grep -rn 'kani::proof' src
```

Keep the `ulimit`: without it the solver can exhaust memory and stall the
machine. A harness that hits the cap fails with an out-of-memory message. Add
`--harness` with a test name to run one harness.

CI runs every harness on Linux with the latest Kani release.

A proof covers only what its harness generates. A harness that limits its
input, for example with a fixed-size array, names the limit in the test.
`kani::unwind` bounds loop iterations, not input, and has to grow with the
input. Prefer inputs wider than the callers can produce over assumptions that
exclude real ones. Keep harnesses on small pure functions; code that reaches
formatting, Unicode tables or the matcher is usually too large to check. So
are string loops inside another loop: the numeric text order runs out of
memory even for strings of two bytes.

`dev/shell` exercises one Linux/glibc userland.
Containers share the host kernel and relay the terminal through a PTY, so macOS,
kernel/WSL differences and terminal-specific behavior need native checks.
Release portability requires testing the same release binary across the
intended runtimes, rather than rebuilding it in each container.

Dependabot enables auto-merge for patch and minor updates after checking every
updated dependency. Cargo updates must stay within the same major version, or
the same minor version for `0.x` crates; `0.0.x`, prerelease, and unrecognized
Cargo versions require manual review. Major updates also require manual review.
The `main` branch must require the ten CI checks (Spell Check, Format, Clippy,
Unused Deps, MSRV Check, Kani Proofs, Code Coverage, Mutation Test (Diff), and
Test on both Linux and macOS) so auto-merge waits for successful validation.
Benchmark results remain advisory.
The automation runs when a Dependabot PR is opened, reopened, or updated.

At each ZLE line-init, zacrs discards popup coordinates and snapshots, resets
the previous input and suppression state, and restores a deferred self-insert
delegate. Terminal interrupts can bypass both send-break and line-finish. The
new prompt is already on screen at line-init, so this reset emits no terminal
erase sequences. This callback runs even when Enter abbreviation expansion is
disabled; the same callback conditionally resets the selection session. The reset
adds shell function calls once per editing line, with no helper process or IPC.

How the adapter shares `self-insert` and the line hooks with other plugins is
in [design/zsh-integration-ownership.md](design/zsh-integration-ownership.md).

The lifecycle regression can also run against actual plugins:

```sh
zsh -df shell/tests/insertion_ownership.zsh fsh /path/to/fast-syntax-highlighting.plugin.zsh
zsh -df shell/tests/insertion_ownership.zsh autosuggestions /path/to/zsh-autosuggestions.zsh
```

These tests isolate transport while using real ZLE and plugin UI state; the
abbreviation integration suite separately uses the actual daemon. For adapter
performance comparisons, retain the baseline's entire shell directory, build one
binary, then run:

```sh
CARGO_TARGET_DIR=target cargo build --release
CARGO_TARGET_DIR=target cargo bench --bench zle_bench -- \
    /path/to/baseline/shell/zsh-autocomplete-rs.plugin.zsh
```

This uses isolated HOME/config/runtime directories, a reused daemon, and plain
adapters. It records startup and queued-key workload latency with completion
drawing suppressed, including terminal output and control-key overhead. It does
not measure cold daemon startup; for the time until candidates are visible, see
the popup workload below.
The input fixture runs `compinit -i -D`, excluding insecure system completion
directories without prompting and scanning completion definitions for each shell.
The harness uses `portable-pty` (a development dependency), `filedescriptor`
and `signal-hook` for PTY, readiness, and signal handling, plus Zsh and Git.
Its default binary is `target/release/zsh-autocomplete-rs`; select
another build with `--binary`. Building the harness is outside all timed intervals.
Omitting the baseline uses the current adapter for both variants as a smoke
check. Supply a baseline from another revision for a performance comparison.

### Key to popup

The popup workload times the interval a user waits: from the last key written
to the terminal until the popup frame has been written back in full.

```sh
CARGO_TARGET_DIR=target cargo build --release
CARGO_TARGET_DIR=target cargo bench --bench zle_bench -- \
    /path/to/baseline/shell/zsh-autocomplete-rs.plugin.zsh \
    --workload popup --samples 200 --warmups 10 --output /tmp/zacrs-popup.toml
```

Both adapters stay open in their own terminals, share one daemon and take turns,
going first alternately, so drift in the machine affects them alike. Before each
timed key the harness waits until the shell has finished with the previous one.
Each turn measures two keys for a completer that lists 100 words and for one
that lists 10,000:

- `gather_*_ms`: a key that makes the adapter run native completion and send
  the result.
- `cached_*_ms`: a key the daemon answers from its cache, without native
  completion.

The completers return a fixed list, so the figures are the adapter's and the
engine's own cost. A real completer adds its running time to the gather case.
The harness answers the adapter's cursor position queries at once; a real
terminal takes longer. The subprocess path, a cold daemon, the Tab picker and
file candidates are not measured. The report gives the median and the 90th
percentile of each metric, and the 99th from 100 samples up; below that it
would only repeat the maximum.

### Shell startup comparisons

Use the startup workload to measure adapter loading separately from input
handling. Build one binary and use it for both compatible adapter revisions:

```sh
CARGO_TARGET_DIR=target cargo build --release
CARGO_TARGET_DIR=target cargo bench --bench zle_bench -- \
    /path/to/baseline/shell/zsh-autocomplete-rs.plugin.zsh \
    --workload startup --binary target/release/zsh-autocomplete-rs \
    --samples 500 --warmups 100 --expansion enter --format compiled \
    --output /tmp/zacrs-startup.toml
```

Each repetition compares no adapter, the baseline, and the current checkout in
rotating order. The harness stages private copies of the shell sources. With
`--format compiled`, it compiles all files using the same Zsh that runs the
samples; existing bytecode in either checkout is ignored. Use `--zsh /path/to/zsh`
to select it explicitly. The defaults measure both plain and compiled sources
and all four expansion configurations: off, Enter only, Space only, and both.

The common `compinit` dump is generated before timing. Fresh interactive shells
load it with `compinit -C`. `source_ms` covers just the source call, timed inside
Zsh with `EPOCHREALTIME`; the no-adapter case measures the empty conditional.
`ready_ms` covers PTY creation through the final line-init marker,
including zacrs's selection reset when expansion is enabled. Connection and
capability checks run after source timing and before readiness; failed
initialization aborts the run instead of producing a fast sample. The fixture
loads synchronously and uses no other plugins or user dotfiles. It does not
measure deferred loading, the first completion, or a full personal shell setup.
The PTY size is fixed at 80 columns by 24 rows. Compare revisions with this same
harness; absolute timings from the former Python driver are not interchangeable.

The default `--daemon reused` starts the private daemon before timing. Use
`--daemon cold` to start without a running daemon for every sample, or
`--daemon both` to compare both lifecycles. Stopping the daemon is outside the
timed interval. "Cold" does not flush filesystem caches. Both adapters use the
same binary; comparing incompatible protocol revisions requires a separate
end-to-end experiment with matching binaries.

TOML includes raw samples, mean, standard deviation, median, 10th/90th
percentiles, the 99th from 100 samples up, and paired differences between
adapters and against no adapter.
It also records the command, platform, Zsh version, Git blob hashes of the harness, binary
and sources, and adapter revisions when the sources are in Git checkouts. For exported
sources, retain the revision alongside the result. Keep the build profile and
machine information with the result. Compare repeated runs under similar
machine load before drawing conclusions from small differences. These shell
measurements are manual;
the CI benchmark workflow currently tracks only Rust fuzzy/text processing.
The Linux/macOS test jobs smoke-test all startup configurations and the input
workloads using development builds; these small runs check functionality, not
performance. Use the same release harness for both sides of a timing comparison.
