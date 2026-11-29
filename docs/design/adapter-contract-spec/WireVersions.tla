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
(* The adapter learns what the daemon understands from its handshake and      *)
(* asks again after a refusal. What it knows can be out of date: the daemon   *)
(* may have been restarted since.                                             *)
(*                                                                            *)
(* Not modelled: what a body contains, replies other than a refusal, and      *)
(* whether every path in the daemon sends a reply (rule 5). That last one is  *)
(* a property of the code, not of the exchange.                               *)
EXTENDS Naturals, FiniteSets

CONSTANTS
    Newest,          \* the newest version explored
    VerbAnnounces,   \* rule 6: a body part is announced by the request's verb
    AsksCapability,  \* rule 6: the adapter sends only what the daemon named
    Downgrades       \* an older binary may be installed over a newer one

VARIABLES adapter, client, daemon, known, shook, misread, refused
vars == <<adapter, client, daemon, known, shook, misread, refused>>

Versions == 0..Newest
Caps(v)  == 1..v
Unknown  == Newest + 1    \* `known` before a handshake

Min(a, b) == IF a <= b THEN a ELSE b

Init ==
    /\ adapter \in Versions /\ client \in Versions /\ daemon \in Versions
    \* A daemon newer than the binary on disk is what a downgrade leaves.
    /\ Downgrades \/ client >= daemon
    /\ known = Unknown /\ shook = daemon
    /\ misread = FALSE /\ refused = FALSE

Install(v) ==
    /\ Downgrades \/ v >= client
    /\ client' = v
    /\ UNCHANGED <<adapter, daemon, known, shook, misread, refused>>

Restart ==
    /\ daemon' = client
    /\ UNCHANGED <<adapter, client, known, shook, misread, refused>>

\* The daemon names what it understands; the adapter keeps what it knows of.
Handshake ==
    /\ known = Unknown
    /\ known' = Min(adapter, daemon) /\ shook' = daemon
    /\ UNCHANGED <<adapter, client, daemon, misread, refused>>

\* The body parts the adapter may put in a request.
MaySend == Caps(IF AsksCapability THEN known ELSE adapter)

\* The daemon receives a request carrying the parts `sent`.
\*   With a verb per part, a daemon that lacks one does not know the verb and
\*   refuses. With a token per part, it ignores the tokens it does not know
\*   and reads the body as if those parts were absent.
\* A refusal that the daemon's handshake did not warn of is flagged unless the
\* daemon has changed since: then asking again cures it.
Receive(sent) ==
    LET lacks == sent \ Caps(daemon) # {}
        turned_away == VerbAnnounces /\ lacks
    IN  /\ misread' = (misread \/ (~VerbAnnounces /\ lacks))
        /\ refused' = (refused \/ (turned_away /\ daemon = shook))
        /\ known' = IF turned_away THEN Unknown ELSE known

\* The automatic popup writes to the daemon's socket itself.
SocketRequest ==
    /\ known # Unknown
    /\ \E sent \in SUBSET MaySend : Receive(sent)
    /\ UNCHANGED <<adapter, client, daemon, shook>>

\* Tab passes the parts to the client as arguments. A client that lacks one
\* rejects its arguments and nothing reaches the daemon; the adapter then
\* treats the daemon as unavailable, as after any failed request.
TabRequest ==
    /\ known # Unknown
    /\ \E sent \in SUBSET MaySend :
        IF sent \subseteq Caps(client)
        THEN Receive(sent)
        ELSE /\ refused' = (refused \/ daemon = shook)
             /\ known' = Unknown
             /\ UNCHANGED misread
    /\ UNCHANGED <<adapter, client, daemon, shook>>

Next ==
    \/ \E v \in Versions : Install(v)
    \/ Restart \/ Handshake \/ SocketRequest \/ TabRequest

Spec == Init /\ [][Next]_vars

\* No daemon reads one part of a body as another.
NoMisread == ~misread

\* A request is refused only when the daemon changed after the handshake.
RefusedOnlyAfterChange == ~refused
===============================================================================
