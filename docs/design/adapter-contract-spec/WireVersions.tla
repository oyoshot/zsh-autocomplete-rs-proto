----------------------------- MODULE WireVersions -----------------------------
(* Which requests an adapter may send when the adapter, the client binary and *)
(* the running daemon are of different versions.                              *)
(*                                                                            *)
(* A capability is a structured part of a request body that a version         *)
(* introduced: 1 is the file query, 2 is the snapshot, 3 stands for the next  *)
(* one. Version v understands capabilities 1..v. A request carries a set of   *)
(* them, followed by the filter and the candidates.                           *)
(*                                                                            *)
(* Three things have a version:                                               *)
(*   adapter  the shell code. It does not change while the shell runs.        *)
(*   client   the binary this shell finds on disk. Tab runs it, and it writes *)
(*            the request.                                                    *)
(*   daemon   the running daemon, started from a binary. Installing a binary  *)
(*            does not restart it.                                            *)
(*                                                                            *)
(* One binary is modelled. Shells that use different binaries share the       *)
(* daemon's socket, and any of them may start the daemon. For the shell being *)
(* modelled, a daemon started by a shell with another binary is a binary      *)
(* installed, the daemon restarted, and the first binary installed again; it  *)
(* needs Downgrades whichever of the two binaries is the older.               *)
(*                                                                            *)
(* The adapter learns what the daemon understands from its handshake. It      *)
(* forgets when a request fails and asks again. What it knows can be out of   *)
(* date: the daemon may have been restarted since. It decides what a request  *)
(* will carry before it sends it, and a failure in between makes it ask       *)
(* again before the request goes out.                                         *)
(*                                                                            *)
(* Not modelled: what a body contains or the order of its parts; a part that  *)
(* a later version revised under the same verb, which an older daemon reads   *)
(* by its own revision instead of refusing; refusals for other reasons (a     *)
(* malformed or oversized body); replies; whether every path in the daemon    *)
(* sends a reply (rule 5); capabilities as independent flags (the model       *)
(* orders them); the `render` subcommand's binary protocol, which has no      *)
(* handshake; and abbreviation requests. No liveness is checked: the model    *)
(* says what can go wrong once, not how often.                                *)
(*                                                                            *)
(* Ghost values, not visible to either side: `shook` and `seen` are the       *)
(* daemon's and the client's versions at the last handshake, and three flags  *)
(* record what has gone wrong.                                                *)
EXTENDS Integers

CONSTANTS
    Newest,          \* the newest version explored
    VerbAnnounces,   \* rule 6: a body part is announced by the request's verb
    Checks,          \* rule 6: when the adapter holds a request to what the
                     \* daemon named: "send" (as it goes out), "decide" (only
                     \* when it is decided) or "never"
    AsksClient,      \* not in the code: the adapter also asks the binary on
                     \* disk what it understands
    Downgrades       \* an older binary may take the place of a newer one

VARIABLES adapter, client, daemon, known, plan, shook, seen,
          misread, turned, rejected
versions == <<adapter, client, daemon>>
ghosts   == <<shook, seen>>
flags    == <<misread, turned, rejected>>
vars     == <<versions, known, plan, ghosts, flags>>

Versions == 0..Newest
Caps(v)  == 1..v
Unknown  == -1            \* `known` before a handshake
NoPlan   == {0}           \* not a set of capabilities

Min(a, b) == IF a <= b THEN a ELSE b

TypeOK ==
    /\ adapter \in Versions /\ client \in Versions /\ daemon \in Versions
    /\ known \in Versions \cup {Unknown}
    /\ plan \in (SUBSET Caps(Newest)) \cup {NoPlan}
    /\ shook \in Versions /\ seen \in Versions
    /\ misread \in BOOLEAN /\ turned \in BOOLEAN /\ rejected \in BOOLEAN

Init ==
    /\ adapter \in Versions /\ client \in Versions /\ daemon \in Versions
    \* A daemon newer than the binary on disk is what a downgrade leaves.
    \* Without one, known <= daemon <= client always.
    /\ Downgrades \/ client >= daemon
    /\ known = Unknown /\ plan = NoPlan
    /\ shook = daemon /\ seen = client
    /\ misread = FALSE /\ turned = FALSE /\ rejected = FALSE

Install(v) ==
    /\ Downgrades \/ v >= client
    /\ client' = v
    /\ UNCHANGED <<adapter, daemon, known, plan, ghosts, flags>>

Restart ==
    /\ daemon' = client
    /\ UNCHANGED <<adapter, client, known, plan, ghosts, flags>>

\* The daemon names what it understands; the adapter keeps what it knows of.
Handshake ==
    /\ known = Unknown
    /\ known' = LET named == Min(adapter, daemon)
                IN  IF AsksClient THEN Min(named, client) ELSE named
    /\ shook' = daemon /\ seen' = client
    /\ UNCHANGED <<versions, plan, flags>>

\* The adapter decides which body parts its next request carries.
Decide ==
    /\ known # Unknown /\ plan = NoPlan
    /\ plan' \in SUBSET Caps(IF Checks = "decide" THEN known ELSE adapter)
    /\ UNCHANGED <<versions, known, ghosts, flags>>

\* A request fails for a reason outside the model, such as a daemon that is
\* gone. The adapter forgets what the daemon understands.
Fail ==
    /\ known # Unknown
    /\ known' = Unknown
    /\ UNCHANGED <<versions, plan, ghosts, flags>>

\* What goes out for the decided request.
Sent == IF Checks = "send" THEN plan \cap Caps(known) ELSE plan

\* The daemon receives a request carrying the parts `sent`.
\*   With a verb per part, a daemon that lacks one does not know the verb and
\*   turns the request away. With a token per part, it ignores the tokens it
\*   does not know and reads the body as if those parts were absent: that is
\*   what `misread` means, so with verbs it cannot happen by definition.
\* Being turned away by the daemon the adapter last shook hands with is
\* flagged: the handshake did not warn of it, and another will say the same.
\* The adapter forgets on a refusal as on any failure; safety does not rest
\* on that.
Receive(sent) ==
    LET lacks == sent \ Caps(daemon) # {}
        away  == VerbAnnounces /\ lacks
    IN  /\ misread' = (misread \/ (~VerbAnnounces /\ lacks))
        /\ turned' = (turned \/ (away /\ daemon = shook))
        /\ known' = IF away THEN Unknown ELSE known

\* The automatic popup writes to the daemon's socket itself.
SocketRequest ==
    /\ known # Unknown /\ plan # NoPlan
    /\ Receive(Sent)
    /\ plan' = NoPlan
    /\ UNCHANGED <<versions, ghosts, rejected>>

\* Tab passes the parts to the client as arguments. A client that lacks one
\* rejects its arguments and nothing reaches the daemon; the adapter then
\* forgets, as after any failed request. That is flagged when neither the
\* daemon nor the binary has changed since the handshake: asking again will
\* name the same parts.
TabRequest ==
    /\ known # Unknown /\ plan # NoPlan
    /\ IF Sent \subseteq Caps(client)
       THEN Receive(Sent) /\ UNCHANGED rejected
       ELSE /\ rejected' = (rejected \/ (daemon = shook /\ client = seen))
            /\ known' = Unknown
            /\ UNCHANGED <<misread, turned>>
    /\ plan' = NoPlan
    /\ UNCHANGED <<versions, ghosts>>

Next ==
    \/ \E v \in Versions : Install(v)
    \/ Restart \/ Handshake \/ Decide \/ Fail \/ SocketRequest \/ TabRequest

Spec == Init /\ [][Next]_vars

\* No daemon reads one part of a body as another.
NoMisread == ~misread

\* A daemon turns a request away for a part it lacks only if it changed after
\* the handshake.
TurnedAwayOnlyAfterChange == ~turned

\* The client accepts what was named while it and the daemon were as they are.
ClientAccepts == ~rejected
===============================================================================
