--------------------------- MODULE StagedDialogue ----------------------------
(* Formal model of the Engine-led staged dialogue contract (`src/resolve.rs`): *)
(*   - PendingGather lifecycle (missing/duplicate/delayed/reordered Supply,   *)
(*     TTL expiry, superseding Ask, explicit Cancel, daemon restart)           *)
(*   - SeqGuard vs CancelToken separation under uninterruptible native gather *)
(*   - Rule 8.2 (Engine checks pre_snapshot == post_snapshot) separated from   *)
(*     Rule 8.3 (Adapter verifies live env before applying reply to buffer)    *)
(*   - Sound ReuseScope (ExactSnapshotOnly guarded by DirStamp)                *)
(*                                                                             *)
(* Model assumption (same as AdapterContract.tla):                             *)
(*   - Environment changes at most once during a single gather (a change       *)
(*     undone before post_snapshot observation is outside value comparison,    *)
(*     see docs/adapter-contract.md "Not protected").                          *)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    MaxSeq,
    UseSeqGuard,
    UsePostSnapshot,
    AllowUninterruptible

VARIABLES
    env,          \* Shell environment epoch (cwd / options): 0 or 1
    extDir,       \* External directory stamp: 0 or 1
    seq,          \* Shell monotonic request sequence counter
    latestSeq,    \* Engine latest accepted seq for this session
    sessionKnown, \* Whether Engine currently holds session state (FALSE after restart)
    pending,      \* Engine PendingGather: [active, seq, preEnv]
    inFlight,     \* Set of adapter native gathers: [seq, preEnv, genv, gext, postEnv, changed, done]
    cache,        \* Set of cached entries: [env, scope, stamp, genv, gext]
    popup,        \* Screen popup state: [shown, env, genv]
    bad           \* Safety violation marker ("none" when safe)

vars == <<env, extDir, seq, latestSeq, sessionKnown, pending, inFlight, cache, popup, bad>>

NoPending == [active |-> FALSE, seq |-> 0, preEnv |-> 0]
NoPopup   == [shown |-> FALSE, env |-> 0, genv |-> 0]

Flag(ok, msg) == IF ok \/ bad # "none" THEN bad ELSE msg

Init ==
    /\ env = 0
    /\ extDir = 0
    /\ seq = 0
    /\ latestSeq = 0
    /\ sessionKnown = FALSE
    /\ pending = NoPending
    /\ inFlight = {}
    /\ cache = {}
    /\ popup = NoPopup
    /\ bad = "none"

\* Shell environment changes while idle (e.g. cd or setopt between requests).
ShellEnvChangeIdle ==
    /\ inFlight = {}
    /\ env' = 1 - env
    /\ UNCHANGED <<extDir, seq, latestSeq, sessionKnown, pending, inFlight, cache, popup, bad>>

\* A completer or trap changes env at most once while a gather is running.
EnvChangeDuringGather ==
    /\ \E g \in inFlight : ~g.done /\ ~g.changed
    /\ env' = 1 - env
    /\ inFlight' = { IF ~g.done /\ ~g.changed
                     THEN [g EXCEPT !.changed = TRUE]
                     ELSE g : g \in inFlight }
    /\ UNCHANGED <<extDir, seq, latestSeq, sessionKnown, pending, cache, popup, bad>>

\* External filesystem change (new file added/removed outside shell).
ExternalDirChange ==
    /\ extDir' = 1 - extDir
    /\ UNCHANGED <<env, seq, latestSeq, sessionKnown, pending, inFlight, cache, popup, bad>>

\* Daemon restart drops session state, PendingGather, and cache; shell may still send late Supply.
DaemonRestart ==
    /\ latestSeq' = 0
    /\ sessionKnown' = FALSE
    /\ pending' = NoPending
    /\ cache' = {}
    /\ UNCHANGED <<env, extDir, seq, inFlight, popup, bad>>

\* Stage 1: Adapter sends Ask(seq+1). Engine supersedes & cancels any prior
\* PendingGather, checks sound ReuseScope cache, or issues Gather.
AskCacheHit ==
    /\ seq < MaxSeq
    /\ \E e \in cache :
        /\ e.env = env
        /\ e.stamp = extDir
        /\ seq' = seq + 1
        /\ latestSeq' = seq + 1
        /\ sessionKnown' = TRUE
        /\ pending' = NoPending
        /\ popup' = [shown |-> TRUE, env |-> env, genv |-> e.genv]
        /\ bad' = Flag(e.genv = env /\ e.gext = extDir,
                       "S1: stale environment or external directory served from cache")
    /\ UNCHANGED <<env, extDir, inFlight, cache>>

AskGather ==
    /\ seq < MaxSeq
    /\ (AllowUninterruptible \/ inFlight = {})
    /\ seq' = seq + 1
    /\ latestSeq' = seq + 1
    /\ sessionKnown' = TRUE
    /\ pending' = [active |-> TRUE, seq |-> seq + 1, preEnv |-> env]
    /\ inFlight' = inFlight \cup
                   {[seq |-> seq + 1, preEnv |-> env, genv |-> env, gext |-> extDir,
                     postEnv |-> env, changed |-> FALSE, done |-> FALSE]}
    /\ UNCHANGED <<env, extDir, cache, popup, bad>>

\* Uninterruptible native gather completes and observes post_snapshot = env and DirStamp = extDir.
NativeGatherFinish ==
    /\ \E g \in inFlight :
        /\ ~g.done
        /\ inFlight' = (inFlight \ {g}) \cup
                       {[g EXCEPT !.done = TRUE, !.genv = env, !.gext = extDir, !.postEnv = env]}
    /\ UNCHANGED <<env, extDir, seq, latestSeq, sessionKnown, pending, cache, popup, bad>>

\* Explicit cancel or PendingGather TTL expiry clears pending.
CancelOrExpirePending ==
    /\ pending.active
    /\ pending' = NoPending
    /\ UNCHANGED <<env, extDir, seq, latestSeq, sessionKnown, inFlight, cache, popup, bad>>

\* Missing Supply: adapter drops a completed gather (e.g. typeahead or crash).
DropSupply ==
    /\ \E g \in inFlight :
        /\ g.done
        /\ inFlight' = inFlight \ {g}
    /\ UNCHANGED <<env, extDir, seq, latestSeq, sessionKnown, pending, cache, popup, bad>>

\* Stage 2: Adapter delivers Supply(g.seq, post_snapshot=g.postEnv).
\* Duplicate delivery is modeled by keeping `g` in `inFlight`.
\* Engine validates Rule 8.2 (`pending.preEnv = g.postEnv`); Adapter enforces
\* Rule 8.3 (`g.postEnv = env`) before applying the reply to the screen/buffer.
SupplyDeliver ==
    /\ \E g \in inFlight :
        /\ g.done
        /\ IF ~sessionKnown
           THEN \* Daemon restarted or session closed -> Engine returns Clear.
                /\ popup' = NoPopup
                /\ UNCHANGED <<pending, cache, bad>>
           ELSE LET seqOk == IF UseSeqGuard
                             THEN (pending.active /\ g.seq = pending.seq /\ g.seq = latestSeq)
                             ELSE TRUE
                    rule82Ok == IF UsePostSnapshot
                                THEN (pending.active /\ pending.preEnv = g.postEnv)
                                ELSE TRUE
                    rule83Ok == (g.postEnv = env)
                IN IF ~seqOk
                   THEN \* Stale/duplicate Supply -> Engine returns Nothing (popup unchanged).
                        /\ UNCHANGED <<pending, cache, popup, bad>>
                   ELSE IF ~rule82Ok
                        THEN \* Rule 8.2 drift -> Engine discards pending and returns Clear.
                             /\ pending' = NoPending
                             /\ popup' = NoPopup
                             /\ UNCHANGED <<cache, bad>>
                        ELSE \* Engine accepts Supply, stores under ExactSnapshotOnly + DirStamp,
                             \* and replies; Adapter applies to screen only if Rule 8.3 holds.
                             /\ pending' = NoPending
                             /\ cache' = {[env |-> g.postEnv, scope |-> "exact",
                                           stamp |-> g.gext, genv |-> g.genv, gext |-> g.gext]}
                             /\ IF rule83Ok
                                THEN /\ popup' = [shown |-> TRUE, env |-> env, genv |-> g.genv]
                                     /\ bad' = Flag(g.genv = env /\ g.preEnv = env,
                                                    "S2: stale or drifted Supply applied to screen")
                                ELSE /\ UNCHANGED <<popup, bad>>
    /\ UNCHANGED <<env, extDir, seq, latestSeq, sessionKnown, inFlight>>

Next ==
    \/ ShellEnvChangeIdle
    \/ EnvChangeDuringGather
    \/ ExternalDirChange
    \/ DaemonRestart
    \/ AskCacheHit
    \/ AskGather
    \/ NativeGatherFinish
    \/ CancelOrExpirePending
    \/ DropSupply
    \/ SupplyDeliver

Spec == Init /\ [][Next]_vars

Safe == bad = "none"
================================================================================
