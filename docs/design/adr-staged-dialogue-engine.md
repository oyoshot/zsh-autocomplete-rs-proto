# ADR: Engine-Led Staged Dialogue Architecture (Method A+D)

- **Status**: Accepted and Implemented
- **Date**: 2026-12-16
- **Scope**: Shared Rust completion Engine, length-framed daemon protocol (PR #196 extension), and multi-shell adapters (Zsh, fish, future shells)

## Context

Multi-shell architectural research evaluated how far completion orchestration,
caching, filesystem enumeration, filtering, and edit resolution can move into
the shared Rust Engine while preserving observable compatibility with native
shell completers.

Alternatives evaluated and falsified in prior studies:

1. **Completion IR / automatic lowering of shell completion definitions**:
   Rejected. Shell completion scripts embed dynamic conditions, side effects,
   mutable state, and native `compset` semantics that cannot be lowered soundly
   without reimplementing shell interpreters.
2. **Independent `ResolutionPlan` AST and DAG Executor**:
   Rejected. Causal-isolation benchmarks and TLC model checking showed zero new
   capabilities over ordinary Rust control flow with typed session state while
   expanding TLA+ state space by 9.5x and duplicating build/interpret branches.
3. **Compound `GatherDirective` wire commands**:
   Rejected. Even a 4-field directive leaked Zsh-specific retry behavior (which
   broke GNU Bash `return 124` lazy autoload) and duplicated branching, string
   slicing, and `_rescue` tagging across adapters.
4. **Separate JSON wire protocol**:
   Rejected. Extending PR #196's length-framed protocol avoids `serde_json`
   dependencies, preserves arbitrary-byte framing safety, and reduces wire
   overhead.
5. **Interactive runtime-assisted pre-compilation of completion DSL traces**:
   Rejected. Post-load fish registries cover only already-fast commands while
   missing dynamic predicates (`docker`, `git`), and Zsh `_arguments` traces
   fail on unobserved branches (`tar -`/`--`, `ls --time-style=+`, post-state
   `case` arms) and are redundant with Zsh's own `_args_cache_*` and Engine
   `Arc<[Candidate]>` caching.

## Decision

Adopt **Method A+D**: Engine-led direct Rust control flow over a minimal
length-framed extension of the PR #196 protocol.

### Adopted Components

- **Domain normalization (`src/domain.rs`)**: `OffsetEncoding` (`Utf8Bytes`,
  `UnicodeScalars`, `Utf16CodeUnits`), validated UTF-8 byte `EditSpan`,
  `InsertionPayload` (`UnquotedLiteral`, `PreQuotedNative`, `LiteralWithCursor`),
  and `LexicalFacts` (`CommandPosition`, `QuoteState`, `TokenTopology`,
  `ContextSupport`). Invalid spans (inverted, out-of-bounds, mid-UTF-8, or
  UTF-16 surrogate-splitting) are rejected at the boundary.
- **Query-bound `prematched` (`src/candidate.rs`, `src/fuzzy.rs`)**: Native or
  filesystem candidates pre-verified by their source carry `prematched_for_query`
  bound to the exact query string; any query change invalidates the bypass.
- **Separated directory enumeration and filtering (`src/filesystem.rs`)**:
  `DirectoryListing` + bounded `DirectoryListingCache` validated by live
  `DirStamp` (`dev`, `ino`, `mtime`, `len`), separated from query-time prefix,
  case, hidden, and display filtering.
- **Pre-parsed `Arc<[Candidate]>` cache with sound `ReuseScope` (`src/cache.rs`)**:
  Bounded by entry count, total bytes, and per-session quota. `ReuseScope`
  (`Never`, `ExactSnapshotOnly`, `DirectoryPrefix`, `DeclaredPrefixIndependent`)
  intersects conservatively across merged sources and verifies session epoch,
  config generation, and live external directory stamps rather than treating
  exact snapshot equality alone as sufficient.
- **Engine-led dialogue and `PendingGather` (`src/resolve.rs`)**: Ordinary Rust
  control flow (`decide_ask`, `handle_ask`, `handle_supply`) with bounded
  `DialogueManager`, TTL expiration, monotonic `SeqGuard`, Rule 8.2
  `pre_snapshot == post_snapshot` verification, and finite six instructions
  (`Draw`, `Clear`, `Nothing`, `UseNative`, `Gather { seq, fallback_cmd_prefix }`,
  `Edit`). `fallback_cmd_prefix` is a bounded single-string batch parameter,
  not a general plan language.
- **Bounded worker pool and true cancellation (`src/worker.rs`, `src/daemon.rs`)**:
  `CancelToken` (cooperative FS cancellation and superseded queued-job
  cancellation) separated from `SeqGuard` (harmless discard of late results
  from uninterruptible in-shell native completion). Validated uncached
  filesystem enumeration in `supply` is offloaded to a bounded round-robin
  `WorkerPool` with backpressure and a non-blocking `WakePipe` into `poll(2)`,
  passing the worker result directly into `finish_supply` without re-reading.
- **Minimal PR #196 wire extension (`src/protocol.rs`)**: Advertised via
  `dialogue=1` in `ping shell`, using dedicated length-framed verbs (`ask`,
  `supply`, `cancel`, `session-close`) while keeping all legacy `render` and
  `complete` paths intact.
- **Cross-shell validation (`shell/fish/zacrs.fish`, `tests/dialogue_and_fish.rs`)**:
  Demonstrates the shared Engine with zero fish-specific Engine branches in a
  real `fish` PTY (single-candidate edits, abbreviations, filesystem fallback,
  Unicode scalar spans, typo rescue, compound commands, and clean native
  fallback when multiple candidates require an interactive picker).

### Deferred (Not Introduced)

`CommandSpecProvider`, `SelfCompletingCliProvider`, offline completion asset
extraction, and compilation of known fish condition expressions remain deferred
future extensions. No speculative or unused interfaces are added for them.

## Consequences

- Adapters observe shell facts, execute native completion (including shell-local
  retry mechanics), and apply edits in shell syntax.
- Engine owns source priority, fallback policy, caching, `ReuseScope`, Rule 8.2,
  cancellation, and resource bounds.
- Formal safety of `PendingGather`, `SeqGuard`, and `post_snapshot` under
  uninterruptible native completion is checked by
  `docs/design/adapter-contract-spec/StagedDialogue.tla`.
