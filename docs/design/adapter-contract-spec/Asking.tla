-------------------------------- MODULE Asking --------------------------------
(* What the screen holds when the shell comes to rest (rule 9).               *)
(*                                                                            *)
(* AdapterContract.tla checks that nothing wrong is shown. An adapter that    *)
(* never asked would pass it. This module checks, for the automatic popup,    *)
(* that whenever the shell waits for a key with none typed ahead, the screen  *)
(* holds the engine's answer for the text before the cursor.                  *)
(*                                                                            *)
(* It follows the branches of _zacrs_auto_popup, the redraw hook of the Zsh   *)
(* adapter; the cache probe, the gather and the render are one step:          *)
(*   - with no key typed ahead, give back the insertion widget;               *)
(*   - nothing changed since the last pass: do nothing;                       *)
(*   - the terminal is too small for a popup: remember the text, clear, and   *)
(*     do not ask;                                                            *)
(*   - keys are typed ahead: clear the popup, forget the text and put the     *)
(*     pass off, which borrows the insertion widget;                          *)
(*   - otherwise remember the text. With nothing but spaces before the        *)
(*     cursor, clear and do not ask. Else ask, and keys may arrive meanwhile. *)
(*     If any did, the answer is carried out all the same (a stored set),     *)
(*     or it is dropped and the text forgotten; then the pass is put off, or, *)
(*     when the keys came in with the terminal's reply, they are queued       *)
(*     again and nothing else is done.                                        *)
(* A pass that was put off is resumed by the borrowed insertion widget        *)
(* (_zacrs_deferred_self_insert), on the last key typed ahead, if that key    *)
(* is an insertion and the widget is still borrowed. A resize that Zsh        *)
(* reports (TRAPWINCH) forgets the popup and the text and runs the hook.      *)
(* With ResizeAsks FALSE it is as the code was: only a popup on the screen    *)
(* was forgotten, and no hook ran.                                            *)
(*                                                                            *)
(* Forgetting stores the empty text, as the code does, so an empty line       *)
(* after forgetting counts as unchanged.                                      *)
(*                                                                            *)
(* Assumed of Zsh: with HookSkips = "never", the redraw hook runs after       *)
(* every key, the last of a burst included; "borrowed" lets Zsh skip it       *)
(* after a key while the insertion widget is borrowed; "any", after any key.  *)
(* Zsh runs no redraw hook of its own after a resize. Borrowing the insertion *)
(* widget succeeds when Borrows is TRUE and is never tried when it is FALSE.  *)
(*                                                                            *)
(* The property is an invariant of the states where the shell waits, not a    *)
(* temporal property: that the shell comes to wait, which needs every         *)
(* request to end, is not part of it.                                         *)
(*                                                                            *)
(* Not modelled: Tab and the other widgets that write what the hook           *)
(* remembers; a widget that erases the screen itself, as clear-screen does;   *)
(* what the engine answers (a request that is made ends with its   *)
(* answer on the screen, a popup or none); a pass that ends without the       *)
(* engine's answer, through a failed request or draw or a candidate list of   *)
(* blank lines; the rest of the snapshot, that is the text after the cursor,  *)
(* the editor and the lookup environment; the size an answer was for, beyond  *)
(* whether a popup fits; and abbreviations, which keep the insertion widget   *)
(* borrowed and expand on a space without resuming a pass. One count stands   *)
(* for the keys Zsh has not read and the keys the adapter queued again,       *)
(* which the hook cannot see as typed ahead.                                  *)
EXTENDS Integers

CONSTANTS
    MaxPending,           \* how many keys may be typed ahead at once
    ForgetsBeforeGather,  \* a pass put off before it asked forgets the text
    HookSkips,            \* "never", "borrowed" or "any"
    OnlyInsertions,       \* every key is an insertion
    Borrows,              \* putting a pass off borrows the insertion widget
    Resizes,              \* "no", "grows" (from too small) or "fitting"
    ResizeAsks            \* a resize runs the hook

VARIABLES
    text,       \* before the cursor; 0 is nothing but spaces
    pending,    \* keys typed ahead
    done,       \* the text the hook remembers
    standing,   \* the text whose answer the screen holds, or None
    gathering,  \* a request is being made
    hookDue,    \* the redraw hook is about to run
    borrowed,   \* the insertion widget is borrowed, for a pass put off
    small       \* no popup fits the terminal
vars == <<text, pending, done, standing, gathering, hookDue, borrowed, small>>

Texts == 0..2
None  == -1
Forgotten == 0

TypeOK ==
    /\ text \in Texts /\ pending \in 0..MaxPending
    /\ done \in Texts /\ standing \in Texts \cup {None}
    /\ gathering \in BOOLEAN /\ hookDue \in BOOLEAN
    /\ borrowed \in BOOLEAN /\ small \in BOOLEAN

Init ==
    /\ text = 0 /\ pending = 0 /\ done = Forgotten /\ standing = None
    /\ gathering = FALSE /\ hookDue = FALSE /\ borrowed = FALSE
    /\ small \in CASE Resizes = "grows"   -> {TRUE}
                   [] Resizes = "fitting" -> {FALSE}
                   [] OTHER               -> BOOLEAN

\* The user types. The shell reads no key while a pass runs; it queues.
Arrive ==
    /\ pending < MaxPending
    /\ pending' = pending + 1
    /\ UNCHANGED <<text, done, standing, gathering, hookDue, borrowed, small>>

MaySkip == HookSkips = "any" \/ (HookSkips = "borrowed" /\ borrowed)

\* ZLE handles one queued key. The borrowed insertion widget resumes a pass
\* that was put off: it forgets the text and runs the hook itself.
Handle ==
    /\ ~gathering /\ ~hookDue /\ pending > 0
    /\ pending' = pending - 1
    /\ \E insertion \in (IF OnlyInsertions THEN {TRUE} ELSE BOOLEAN), t \in Texts :
        /\ text' = t
        /\ IF insertion /\ borrowed /\ pending' = 0
           THEN done' = Forgotten /\ borrowed' = FALSE /\ hookDue' = TRUE
           ELSE /\ UNCHANGED <<done, borrowed>>
                /\ hookDue' \in (IF MaySkip THEN BOOLEAN ELSE {TRUE})
    /\ UNCHANGED <<standing, gathering, small>>

PutOff == standing' = None /\ borrowed' = Borrows

Hook ==
    /\ ~gathering /\ hookDue
    /\ hookDue' = FALSE
    /\ IF text = done
       THEN /\ borrowed' = (borrowed /\ pending > 0)
            /\ UNCHANGED <<done, standing, gathering>>
       ELSE IF small
       THEN /\ borrowed' = (borrowed /\ pending > 0)
            /\ done' = text /\ standing' = None
            /\ UNCHANGED gathering
       ELSE IF pending > 0
       THEN /\ PutOff
            /\ done' = IF ForgetsBeforeGather THEN Forgotten ELSE done
            /\ UNCHANGED gathering
       ELSE /\ done' = text /\ borrowed' = FALSE
            /\ IF text = 0
               THEN standing' = None /\ UNCHANGED gathering
               ELSE gathering' = TRUE /\ UNCHANGED standing
    /\ UNCHANGED <<text, pending, small>>

Finish ==
    /\ gathering
    /\ gathering' = FALSE
    /\ \/ standing' = text /\ UNCHANGED <<done, borrowed>>
       \/ /\ pending > 0
          /\ done' = Forgotten
          /\ \/ PutOff
             \/ standing' = None /\ UNCHANGED borrowed
    /\ UNCHANGED <<text, pending, hookDue, small>>

\* The terminal changes size while the shell waits. Zsh erases a popup on the
\* screen. The adapter forgets it and the text and runs the hook; before, it
\* forgot only a popup that was up and ran nothing.
Resize ==
    /\ Resizes # "no" /\ ~gathering /\ ~hookDue
    /\ Resizes = "grows" => small
    /\ small' = FALSE
    /\ IF ResizeAsks
       THEN standing' = None /\ done' = Forgotten /\ hookDue' = TRUE
       ELSE /\ UNCHANGED hookDue
            /\ \/ standing # None /\ standing' = None /\ done' = Forgotten
               \/ UNCHANGED <<standing, done>>
    /\ UNCHANGED <<text, pending, gathering, borrowed>>

Next == Arrive \/ Handle \/ Hook \/ Finish \/ Resize

Spec == Init /\ [][Next]_vars

\* The shell waits for a key and nothing is typed ahead.
Waiting == ~gathering /\ ~hookDue /\ pending = 0

\* Rule 9 as the code keeps it: at rest the screen holds the answer for the
\* text. Where the code answers for the engine (nothing but spaces, or no
\* room for a popup) nothing is required here.
AtRest == Waiting => (standing = text \/ small \/ text = 0)

\* A control, to be violated: an answer is put on the screen at all.
NeverAnswered == standing = None
===============================================================================
