-------------------------------- MODULE Asking --------------------------------
(* When the adapter asks, and when it may stay silent.                        *)
(*                                                                            *)
(* AdapterContract.tla checks that nothing wrong is shown. An adapter that    *)
(* never asked would pass it. This module checks rule 9 for the automatic     *)
(* popup: whenever the shell waits for a key with nothing typed ahead, the    *)
(* text before the cursor has been asked about, unless an exemption holds.    *)
(*                                                                            *)
(* The adapter's redraw hook, as in the code:                                 *)
(*   - with no key typed ahead, give back the insertion widget;               *)
(*   - nothing changed since the last pass: do nothing;                       *)
(*   - the terminal is too small for a popup: remember the text, do not ask;  *)
(*   - keys are typed ahead: clear the popup, forget the text and put the     *)
(*     pass off, which borrows the insertion widget;                          *)
(*   - otherwise remember the text. A blank line is not asked about. Any      *)
(*     other is, and keys may arrive meanwhile. If any did, the result is     *)
(*     dropped and the text forgotten; the pass is put off, or, when the keys *)
(*     came in with the terminal's reply, they are queued again and nothing   *)
(*     else is done.                                                          *)
(* A pass that was put off is resumed by the borrowed insertion widget, on    *)
(* the last key typed ahead, if that key is an insertion and the widget is    *)
(* still borrowed.                                                            *)
(*                                                                            *)
(* Forgetting stores the empty text, as the code does, so an empty line       *)
(* after forgetting counts as unchanged.                                      *)
(*                                                                            *)
(* What ZLE does is an assumption, HookSkips = "never": the redraw hook runs  *)
(* after every key, the last of a burst included. A pseudo-terminal test in   *)
(* the repository observes that on one Zsh version. "putOff" lets ZLE skip    *)
(* the hook after a key while a pass is put off; "any", after any key.        *)
(*                                                                            *)
(* Not modelled: Tab; the engine's answer (a pass that asks is taken to end   *)
(* with the popup for its text, even an empty one); the daemon's cache; a     *)
(* lookup environment that changes; the text after the cursor; and the        *)
(* insertion widget staying borrowed for abbreviations, which only adds       *)
(* resumed passes.                                                            *)
EXTENDS Integers

CONSTANTS
    MaxPending,           \* how many keys may be typed ahead at once
    ForgetsBeforeGather,  \* a pass put off before it asked forgets the text
    HookSkips,            \* "never", "putOff" or "any"
    OnlyInsertions,       \* every key is an insertion
    Resizes               \* the terminal may change size

VARIABLES text, pending, done, shown, gathering, hookDue, putOff, wrapped, small
vars == <<text, pending, done, shown, gathering, hookDue, putOff, wrapped, small>>

Texts == 0..2        \* 0 is the empty line
None  == -1
Forgotten == 0

TypeOK ==
    /\ text \in Texts /\ pending \in 0..MaxPending
    /\ done \in Texts /\ shown \in Texts \cup {None}
    /\ gathering \in BOOLEAN /\ hookDue \in BOOLEAN
    /\ putOff \in BOOLEAN /\ wrapped \in BOOLEAN /\ small \in BOOLEAN

Init ==
    /\ text = 0 /\ pending = 0 /\ done = Forgotten /\ shown = None
    /\ gathering = FALSE /\ hookDue = FALSE
    /\ putOff = FALSE /\ wrapped = FALSE
    /\ small \in BOOLEAN

\* The user types. The shell reads no key while a pass runs; it queues.
Arrive ==
    /\ pending < MaxPending
    /\ pending' = pending + 1
    /\ UNCHANGED <<text, done, shown, gathering, hookDue, putOff, wrapped, small>>

MaySkip == HookSkips = "any" \/ (HookSkips = "putOff" /\ putOff)

\* ZLE handles one queued key. The borrowed insertion widget resumes a pass
\* that was put off: it forgets the text and runs the hook itself.
Handle ==
    /\ ~gathering /\ ~hookDue /\ pending > 0
    /\ pending' = pending - 1
    /\ \E insertion \in (IF OnlyInsertions THEN {TRUE} ELSE BOOLEAN), t \in Texts :
        /\ text' = t
        /\ IF insertion /\ wrapped /\ putOff /\ pending' = 0
           THEN /\ done' = Forgotten /\ putOff' = FALSE /\ wrapped' = FALSE
                /\ hookDue' = TRUE
           ELSE /\ UNCHANGED <<done, putOff, wrapped>>
                /\ hookDue' \in (IF MaySkip THEN BOOLEAN ELSE {TRUE})
    /\ UNCHANGED <<shown, gathering, small>>

PutOff ==
    /\ shown' = None /\ putOff' = TRUE /\ wrapped' = TRUE

Hook ==
    /\ ~gathering /\ hookDue
    /\ hookDue' = FALSE
    /\ IF text = done
       THEN /\ wrapped' = (wrapped /\ pending > 0)
            /\ UNCHANGED <<done, shown, gathering, putOff>>
       ELSE IF small
       THEN /\ done' = text /\ shown' = None
            /\ wrapped' = (wrapped /\ pending > 0)
            /\ UNCHANGED <<gathering, putOff>>
       ELSE IF pending > 0
       THEN /\ PutOff
            /\ done' = IF ForgetsBeforeGather THEN Forgotten ELSE done
            /\ UNCHANGED gathering
       ELSE /\ done' = text /\ putOff' = FALSE /\ wrapped' = FALSE
            /\ IF text = 0
               THEN shown' = None /\ UNCHANGED gathering
               ELSE gathering' = TRUE /\ UNCHANGED shown
    /\ UNCHANGED <<text, pending, small>>

Finish ==
    /\ gathering
    /\ gathering' = FALSE
    /\ IF pending = 0
       THEN shown' = text /\ UNCHANGED <<done, putOff, wrapped>>
       ELSE /\ done' = Forgotten
            /\ \/ PutOff
               \/ shown' = None /\ UNCHANGED <<putOff, wrapped>>
    /\ UNCHANGED <<text, pending, hookDue, small>>

\* The hook compares the text, not the size, so it makes no difference
\* whether a resize runs it.
Resize ==
    /\ Resizes /\ ~gathering
    /\ small' = ~small
    /\ hookDue' \in {hookDue, TRUE}
    /\ UNCHANGED <<text, pending, done, shown, gathering, putOff, wrapped>>

Next == Arrive \/ Handle \/ Hook \/ Finish \/ Resize

Spec == Init /\ [][Next]_vars

\* The shell waits for a key and nothing is typed ahead.
Waiting == ~gathering /\ ~hookDue /\ pending = 0

\* Rule 9: while the shell waits, the text has been asked about, or the line
\* is empty, or no popup fits.
Asked == Waiting => (shown = text \/ small \/ text = 0)

\* A control, to be violated: a popup is shown at all.
NeverShown == shown = None
===============================================================================
