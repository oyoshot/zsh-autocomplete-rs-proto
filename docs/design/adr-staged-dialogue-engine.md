# ADR: Engine-Led Staged Dialogue Architecture

- **Status**: Proposed target design (staged implementation)
- **Date**: 2026-12-16
- **Scope**: Shared Rust completion Engine, extension to the existing length-framed daemon text protocol (`src/protocol.rs`), and multi-shell adapters (Zsh, future `fish`, and other shells)

## Context

The project separates shell observation and editing (Adapter) from candidate ranking, caching, and policy (Engine), as defined in [`adapter-contract.md`](../adapter-contract.md). To support additional shells without duplicating orchestration across adapters or breaking native completion compatibility, we evaluated how far completion control flow can move into the shared Rust Engine.

### Rejected alternatives

1. **Completion IR / automatic lowering of shell completion definitions**:
   Rejected. Shell completion scripts embed dynamic predicates, side effects, mutable shell state, and native `compset` semantics that cannot be lowered without reimplementing shell interpreters.
2. **Independent `ResolutionPlan` AST and DAG executor**:
   Rejected. Ordinary Rust control flow with typed per-session state handles the same completion transitions without maintaining a separate plan builder and interpreter.
3. **Compound `GatherDirective` wire commands**:
   Rejected. Encoding multi-step retry or fallback recipes on the wire leaks shell-specific retry behavior (such as Zsh retry loops that break GNU Bash `return 124` lazy autoload) and duplicates branching and tagging across adapters.
4. **Separate JSON wire protocol**:
   Rejected. Extending the existing length-framed text protocol in `src/protocol.rs` avoids adding a JSON wire dependency, preserves arbitrary-byte framing safety, and reuses the current connection path.
5. **Interactive runtime-assisted pre-compilation of completion DSL traces**:
   Rejected. Post-load registries miss dynamic predicates, and tracing one invocation cannot prove completeness on unobserved branches without risking stale or incomplete candidates.

## Decision

Adopt an **Engine-led staged dialogue** implemented as direct Rust control flow over a minimal extension of the existing length-framed daemon text protocol, keeping all existing Zsh `render` and `complete` verbs unchanged.

### Planned Components

The implementation will land in small, independently verifiable stages:

- **Domain normalization (`domain`)**: `OffsetEncoding` (`Utf8Bytes`, `UnicodeScalars`, `Utf16CodeUnits`), validated UTF-8 byte `EditSpan`, `InsertionPayload` (`UnquotedLiteral`, `PreQuotedNative`, `LiteralWithCursor`), and `LexicalFacts` (`CommandPosition`, `QuoteState`, `TokenTopology`, `ContextSupport`). Invalid spans (inverted, out-of-bounds, mid-UTF-8, or UTF-16 surrogate-splitting) are rejected at the boundary.
- **Query-bound `prematched` (`candidate`, `fuzzy`)**: Candidates pre-verified by their source carry `prematched_for_query` bound to the exact query string; any query change invalidates the bypass.
- **Separated directory enumeration and filtering (`filesystem`)**: `DirectoryListing` and a bounded `DirectoryListingCache` validated by live `DirStamp` (`dev`, `ino`, `mtime`, `len`), separated from query-time prefix, case, hidden, and display filtering.
- **Pre-parsed `Arc<[Candidate]>` cache with `ReuseScope` (`cache`)**: Bounded by entry count, total bytes, and per-session quota. `ReuseScope` (`Never`, `ExactSnapshotOnly`) checks the session ID, a shell-reported `session_epoch` (incremented when shell options or definitions change), and live external `DirStamp` values instead of relying on exact snapshot equality alone. Broader scopes (`DirectoryPrefix`, `DeclaredPrefixIndependent`) stay deferred until a provider needs them.
- **Bounded worker pool and cooperative cancellation (`worker`)**: `CancelToken` cooperatively aborts Engine-owned directory enumeration and skips superseded queued jobs, separated from `SeqGuard` (which discards late results from uninterruptible in-shell native completion). Uncached filesystem enumeration offloads to a bounded round-robin `WorkerPool` with backpressure and a non-blocking `WakePipe` into `poll(2)`.
- **Engine-led dialogue and `PendingGather` (`resolve`)**: Direct Rust control flow (`handle_ask`, `prepare_supply`, `finish_supply`) with bounded `DialogueManager`, TTL expiration, monotonic `SeqGuard`, [Rule 8.2](../adapter-contract.md#rules) (`pre_snapshot == post_snapshot`), and the six finite instructions (`Draw`, `Clear`, `Nothing`, `UseNative`, `Gather`, `Edit`). `Gather` may carry an optional bounded `fallback_cmd_prefix` string so the adapter can batch command-table fallback symbols in the same round-trip when native completion returns nothing.
- **Minimal wire extension (`protocol`, `daemon`)**: Advertised via `dialogue=1` in `ping shell`, using dedicated length-framed verbs (`ask`, `supply`, `cancel`, `session-close`) while keeping all existing Zsh `render` and `complete` verbs intact.
- **Planned `fish` validation adapter**: Will exercise the shared Engine without fish-specific Engine branches in a real `fish` PTY (single-candidate edits, abbreviations, filesystem fallback, Unicode scalar spans, command typo rescue, and clean native fallback when multiple candidates require an interactive picker).

### Boundaries, Security, and Failure Semantics

- **Trust boundary and session IDs**: The daemon listens on a per-user Unix domain socket with mode `0600`; any process running as the same OS user is within the local trust boundary. Session IDs are opaque adapter-minted identifiers ([Rule 2](../adapter-contract.md#rules)) used to isolate per-shell state and quotas.
- **No shell evaluation across the boundary**: `fallback_cmd_prefix` and all payload fields are length-bounded data, never shell code to evaluate ([Rule 7](../adapter-contract.md#rules)).
- **Quoting ownership**: `PreQuotedNative` preserves quoting produced by the native shell completer; `UnquotedLiteral` carries raw text that the adapter quotes in its own shell syntax.
- **Filesystem freshness limit**: `DirStamp` (`dev`, `ino`, `mtime`, `len`) is a best-effort freshness guard. Same-tick external edits that preserve size and mtime remain outside value comparison, as noted in [`adapter-contract.md`](../adapter-contract.md#not-protected).
- **Cancellation limit**: Cooperative `CancelToken` stops Engine-side iteration between entries and drops queued work, but cannot interrupt an OS `read_dir` call blocked in the kernel (for example on a stalled network filesystem). Request timeouts and bounded worker concurrency keep the main event loop responsive, though blocked syscalls still hold worker slots until the kernel returns.
- **Failure handling**: Daemon restart, request timeout, `session-close`, or truncated replies discard pending gathers cleanly (`Clear` or `Nothing`) and leave the edit buffer and pending keys untouched.

### Deferred (Not Introduced)

`CommandSpecProvider`, `SelfCompletingCliProvider`, offline completion asset extraction, and compilation of known `fish` condition expressions remain deferred. No speculative or unused interfaces are added for them.

## Consequences

- Adapters observe shell facts, run native completion (including shell-local retry mechanics), and apply edits in shell syntax.
- The Engine owns source priority, fallback policy, caching, `ReuseScope`, Rule 8.2, cancellation, and resource bounds.
- Within the modelled subset (single session, atomic `Ask`, synchronous `Supply` delivery), [`StagedDialogue.tla`](adapter-contract-spec/StagedDialogue.tla) checks that `SeqGuard`, Rule 8.2 `post_snapshot`, and `DirStamp` are each necessary and together prevent stale sequence or stale environment/directory results from reaching the screen or cache.
