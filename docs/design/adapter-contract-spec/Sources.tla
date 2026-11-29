-------------------------------- MODULE Sources --------------------------------
(* Which source the candidates for one snapshot come from, and who decides.   *)
(* This is the target for the "Roles" rows of the contract page, not the code *)
(* as it is: today the adapter decides.                                       *)
(*                                                                            *)
(* The adapter reports facts and carries out instructions:                    *)
(*   - It runs native completion and sends what it returned, with two facts   *)
(*     native completion establishes: whether a file query is valid here, and *)
(*     whether the word is a bare command word.                               *)
(*   - Told to gather again, it runs native completion once more. Told to     *)
(*     gather commands, it sends the names in the shell's command tables that *)
(*     share the word's first character.                                      *)
(* The engine decides: it draws from what it was sent, lists files itself     *)
(* from a valid query, or asks for one more gather.                           *)
(*                                                                            *)
(* One request is modelled, for a snapshot that does not change; rule 8 and   *)
(* AdapterContract.tla cover a snapshot that does. The facts are chosen at    *)
(* the start and are what the shell would report:                             *)
(*   native   what native completion returns: "some", "none", or "lazy" for a *)
(*            completer that returns nothing the first time and candidates    *)
(*            the second, as a completion function still being loaded does    *)
(*   empty    nothing is typed of the word                                    *)
(*   query    a file query is valid at this position                          *)
(*   files    the queried directory has a matching entry                      *)
(*   bare     the word is a command word without a slash                      *)
(*   names    what the command tables hold: a name with the typed "prefix",   *)
(*            only "near" ones (same first character), or "none"              *)
(*   long     the word is long enough for a near match to be offered          *)
EXTENDS Naturals, Sequences

CONSTANTS
    EngineDecides,   \* the target; FALSE is the adapter's order in the code
    Cached           \* the request starts with a cache probe that misses

VARIABLES facts, path, asked, shown, trips, tried
vars == <<facts, path, asked, shown, trips, tried>>

Facts ==
    { f \in [native : {"some", "none", "lazy"}, empty : BOOLEAN,
             query : BOOLEAN, files : BOOLEAN, bare : BOOLEAN,
             names : {"prefix", "near", "none"}, long : BOOLEAN] :
        \* A bare command word keeps the command tables; a file query is
        \* valid at an argument or for a word with a slash.
        /\ f.query => ~f.bare
        /\ f.files => f.query
        /\ f.names # "none" => f.bare
        \* With nothing typed there is no near match, only every name.
        /\ f.empty => ~f.long /\ f.names # "near" }

\* What native completion returns on its n-th run.
Native(n) == facts.native = "some" \/ (facts.native = "lazy" /\ n >= 2)

\* What the popup must come from. A second native run is wanted where a lazy
\* completer is likely: with nothing typed.
Want ==
    IF Native(IF facts.empty THEN 2 ELSE 1) THEN "native"
    ELSE IF facts.query THEN (IF facts.files THEN "files" ELSE "nothing")
    ELSE IF facts.bare /\ facts.names = "prefix" THEN "commands"
    ELSE IF facts.bare /\ facts.long /\ facts.names = "near" THEN "rescue"
    ELSE "nothing"

Init ==
    /\ facts \in Facts /\ path \in {"auto", "tab"}
    /\ asked = <<>> /\ shown = "pending" /\ tried = 0
    /\ trips = IF Cached THEN 1 ELSE 0

Done(source) == shown' = source /\ UNCHANGED <<facts, path, asked, tried>>

\* The adapter runs native completion and sends the result. Without a cache
\* probe this is the first thing it does; after a miss it is what the miss
\* asks for.
GatherNative ==
    /\ shown = "pending"
    /\ tried = 0 \/ (Len(asked) = tried + 1 /\ asked[Len(asked)] = "native")
    /\ tried' = tried + 1 /\ trips' = trips + 1
    /\ asked' = IF tried = 0 THEN <<"native">> ELSE asked
    /\ UNCHANGED <<facts, path, shown>>

\* The engine answers a native result.
AnswerNative ==
    /\ shown = "pending" /\ tried >= 1 /\ Len(asked) = tried
    /\ asked[Len(asked)] = "native"
    /\ IF Native(tried) THEN Done("native") /\ UNCHANGED trips
       ELSE IF EngineDecides
       THEN IF facts.empty /\ tried = 1
            THEN /\ asked' = Append(asked, "native")
                 /\ UNCHANGED <<facts, path, shown, trips, tried>>
            ELSE IF facts.query
            THEN Done(IF facts.files THEN "files" ELSE "nothing") /\ UNCHANGED trips
            ELSE IF facts.bare
            THEN /\ asked' = Append(asked, "commands")
                 /\ UNCHANGED <<facts, path, shown, trips, tried>>
            ELSE Done("nothing") /\ UNCHANGED trips
       ELSE \* The code today: the adapter goes on by itself. Only the
            \* automatic popup runs native completion again; the command
            \* tables are read in a subshell at any position.
            IF path = "auto" /\ facts.empty /\ tried = 1
            THEN /\ asked' = Append(asked, "native")
                 /\ UNCHANGED <<facts, path, shown, trips, tried>>
            ELSE IF facts.query
            THEN Done(IF facts.files THEN "files" ELSE "nothing") /\ UNCHANGED trips
            ELSE /\ asked' = Append(asked, "commands")
                 /\ UNCHANGED <<facts, path, shown, trips, tried>>

\* The adapter reads the command tables and sends the names; the engine
\* answers. Today the adapter does both halves and no request is made.
GatherCommands ==
    /\ shown = "pending" /\ Len(asked) > 0 /\ asked[Len(asked)] = "commands"
    /\ trips' = IF EngineDecides THEN trips + 1 ELSE trips
    /\ shown' = IF facts.bare /\ facts.names = "prefix" THEN "commands"
                ELSE IF facts.bare /\ facts.long /\ facts.names = "near" THEN "rescue"
                ELSE "nothing"
    /\ UNCHANGED <<facts, path, asked, tried>>

\* An answered request stays answered.
Rest == shown # "pending" /\ UNCHANGED vars

Next == GatherNative \/ AnswerNative \/ GatherCommands \/ Rest

Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ WF_vars(Next)

Count(source) == Len(SelectSeq(asked, LAMBDA s : s = source))

\* The popup comes from the source the order calls for, on either path.
RightSource == shown # "pending" => shown = Want

\* The command tables are read only for a bare command word.
CommandsOnlyWhenBare == Count("commands") > 0 => facts.bare

\* No source is asked for more often than the order allows.
Bounded == Count("native") <= 2 /\ Count("commands") <= 1

\* A request that native completion answers costs one exchange after the
\* probe; each further gather costs one more.
Budget == trips <= (IF Cached THEN 1 ELSE 0) + Count("native") + Count("commands")

\* The request ends.
Ends == <>(shown # "pending")
===============================================================================
