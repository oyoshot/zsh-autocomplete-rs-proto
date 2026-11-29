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
(*   client   the binary on disk. Tab runs it, and it writes the request.     *)
(*   daemon   the running daemon, started from the binary that was on disk    *)
(*            at the time. Installing a binary does not restart it.           *)
(*                                                                            *)
(* One binary is modelled. Shells that use different binaries share the       *)
(* daemon's socket, and one of them starting the daemon from an older binary  *)
(* is, for this model, an older binary installed and the daemon restarted.    *)
(*                                                                            *)
(* The adapter learns what the daemon understands from its handshake and      *)
(* asks again after a refusal. What it knows can be out of date: the daemon   *)
(* may have been restarted since.                                             *)
(*                                                                            *)
(* Not modelled: what a body contains, replies other than a refusal, and      *)
(* whether every path in the daemon sends a reply (rule 5). That last one is  *)
(* a property of the code, not of the exchange.                               *)
EXTENDS Naturals

CONSTANTS
    Newest,          \* the newest version explored
    VerbAnnounces,   \* rule 6: a body part is announced by the request's verb
    AsksCapability,  \* rule 6: the adapter sends only what the daemon named
    Downgrades       \* an older binary may take the place of a newer one

\* Ghost values: `shook` is the daemon's version at the last handshake, and
\* the three flags record what has gone wrong.
VARIABLES adapter, client, daemon, known, shook, misread, turned, rejected
vars == <<adapter, client, daemon, known, shook, misread, turned, rejected>>

Versions == 0..Newest
Caps(v)  == 1..v
Unknown  == Newest + 1    \* `known` before a handshake

Min(a, b) == IF a <= b THEN a ELSE b

TypeOK ==
    /\ adapter \in Versions /\ client \in Versions /\ daemon \in Versions
    /\ known \in Versions \cup {Unknown} /\ shook \in Versions
    /\ misread \in BOOLEAN /\ turned \in BOOLEAN /\ rejected \in BOOLEAN

Init ==
    /\ adapter \in Versions /\ client \in Versions /\ daemon \in Versions
    \* A daemon newer than the binary on disk is what a downgrade leaves.
    \* Without one, known <= daemon <= client always, and nothing is refused.
    /\ Downgrades \/ client >= daemon
    /\ known = Unknown /\ shook = daemon
    /\ misread = FALSE /\ turned = FALSE /\ rejected = FALSE

Install(v) ==
    /\ Downgrades \/ v >= client
    /\ client' = v
    /\ UNCHANGED <<adapter, daemon, known, shook, misread, turned, rejected>>

Restart ==
    /\ daemon' = client
    /\ UNCHANGED <<adapter, client, known, shook, misread, turned, rejected>>

\* The daemon names what it understands; the adapter keeps what it knows of.
Handshake ==
    /\ known = Unknown
    /\ known' = Min(adapter, daemon) /\ shook' = daemon
    /\ UNCHANGED <<adapter, client, daemon, misread, turned, rejected>>

\* The body parts the adapter may put in a request.
MaySend == Caps(IF AsksCapability THEN known ELSE adapter)

\* The daemon receives a request carrying the parts `sent`.
\*   With a verb per part, a daemon that lacks one does not know the verb and
\*   turns the request away. With a token per part, it ignores the tokens it
\*   does not know and reads the body as if those parts were absent.
\* Being turned away by the daemon the adapter last shook hands with is
\* flagged: the handshake did not warn of it, and another will say the same.
Receive(sent) ==
    LET lacks == sent \ Caps(daemon) # {}
        away  == VerbAnnounces /\ lacks
    IN  /\ misread' = (misread \/ (~VerbAnnounces /\ lacks))
        /\ turned' = (turned \/ (away /\ daemon = shook))
        /\ known' = IF away THEN Unknown ELSE known

\* The automatic popup writes to the daemon's socket itself.
SocketRequest ==
    /\ known # Unknown
    /\ \E sent \in SUBSET MaySend : Receive(sent)
    /\ UNCHANGED <<adapter, client, daemon, shook, rejected>>

\* Tab passes the parts to the client as arguments. A client that lacks one
\* rejects its arguments and nothing reaches the daemon; the adapter then
\* treats the daemon as unavailable, as after any failed request. That is
\* flagged when the daemon is the one that named the parts.
TabRequest ==
    /\ known # Unknown
    /\ \E sent \in SUBSET MaySend :
        IF sent \subseteq Caps(client)
        THEN Receive(sent) /\ UNCHANGED rejected
        ELSE /\ rejected' = (rejected \/ daemon = shook)
             /\ known' = Unknown
             /\ UNCHANGED <<misread, turned>>
    /\ UNCHANGED <<adapter, client, daemon, shook>>

Next ==
    \/ \E v \in Versions : Install(v)
    \/ Restart \/ Handshake \/ SocketRequest \/ TabRequest

Spec == Init /\ [][Next]_vars

\* No daemon reads one part of a body as another.
NoMisread == ~misread

\* The daemon turns a request away only if it changed after the handshake.
TurnedAwayOnlyAfterChange == ~turned

\* The client accepts what the daemon it runs beside named.
ClientAccepts == ~rejected
===============================================================================
