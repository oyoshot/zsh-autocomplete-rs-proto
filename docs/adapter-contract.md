# Adapter and engine contract

This is the rule for deciding where new behavior goes. It states the target,
then lists where the current Zsh adapter and protocol differ from it.
[`shell-adapters.md`](shell-adapters.md) records how individual features were
built; this page is what a new feature is checked against.

## Roles

**The adapter reports facts and carries out instructions.** A fact is something
only the shell can know: the edit buffer and cursor, the shell's own lexing of
the line, what native completion offers, the working directory and options, and
what the terminal is doing. Carrying out means applying an edit the engine
returned, writing the bytes it rendered, and running native completion when
told to. Writing an edit in the shell's own syntax, quoting included, is part
of carrying it out: the engine says which literal text or path goes in, and the
adapter spells it for its shell.

**The engine decides and remembers.** It chooses which candidates to offer and
from which source, whether a stored set may be reused, how they are filtered and
ordered, what is too large or too slow to show, and what an edit is. It holds
the candidate cache and the popup session.

A check for any change: if the adapter contains an `if` whose inputs the engine
could have, the decision belongs in the engine and the adapter sends the inputs.

## What the adapter sends

| Fact | Required | Source in Zsh | Notes |
|---|---|---|---|
| Edit state | yes | `BUFFER`, `CURSOR`, editor kind | One snapshot per request |
| Word being completed | yes | Native completion (`IPREFIX`, `PREFIX`, `words`, `CURRENT`) | The adapter does not split on spaces itself |
| Candidates | yes | Native completion, shell tables | Text, and description and kind where the shell has them |
| Lookup environment | yes | `PWD`, `HOME`, the options that change completion | Sent as values, not folded into a key the engine cannot read |
| Command context | no | Native lexer | Command words through the cursor, and whether the cursor is on the command word |
| Whether a candidate set is independent of the typed prefix | no | Declared by the source of the set; native completers cannot declare it | See "First use" |
| Terminal cursor position | no | A terminal query | The engine asks the terminal itself when the adapter cannot |
| Terminal size | no | `COLUMNS`, `LINES` | The engine asks the terminal itself when the adapter cannot |
| Pending input | no | `PENDING` | So a request can be put off (rule 9) and an answer no longer wanted skipped, not so the adapter decides what is shown |
| A call on every key | no | The `line-pre-redraw` hook | Without it the adapter serves Tab only |

A shell that cannot supply a required fact from its own facilities does not get
an adapter. When an optional fact is missing the engine takes the cautious
answer: a set not declared independent of the prefix is never reused for a
longer one, and without a call on every key there is no automatic popup.

## What the engine returns

Each request gets exactly one of these, on every path:

| Instruction | Adapter action |
|---|---|
| Draw | Write the given bytes; remember the reported popup position |
| Clear | Remove the popup |
| Gather | Run native completion for this position and send the result |
| Edit | Put the stated literal text or path in the stated range, written in the shell's syntax; optionally accept the line |
| Use native | Hand the key to the shell's own widget |
| Nothing | Leave everything as it is |

"Gather" is what `CACHE_MISS` already means. Naming it lets the engine also
answer "Nothing" where gathering is not wanted, without a new reply word for
each reason.

## Rules

1. **One definition per concept.** The word being completed and the command
   position come from native facts. Every request uses the same ones.
2. **Identifiers are opaque and minted by one side.** The engine does not parse
   an adapter key, and the adapter does not interpret an engine token.
3. **Limits and thresholds live in the engine.** The adapter holds no size
   limit, length threshold or timeout that changes what the user sees.
   Transport timeouts are mechanics and stay in the adapter.
4. **The same condition gets the same answer on every path.** Socket and
   subprocess differ in transport only.
5. **Every request gets a reply line.** A daemon that cannot serve a request
   says so; it does not close the connection silently.
6. **Unknown tokens are ignored; new replies are opt-in.** A sender states
   which replies it understands. The handshake names capabilities. A request
   whose body has a structured part says so in its verb, not in a token, so
   that a receiver that does not know the part refuses it instead of reading
   the part as something else. A part revised under the same verb gets no such
   protection: a receiver with the older revision reads it its own way.
7. **No shell code crosses the boundary.** The engine never returns text for the
   adapter to evaluate, and the adapter never evaluates candidate text.
8. **Results are tied to the snapshot they were computed for.** The snapshot is
   the edit state, the word being completed and the lookup environment.
   1. Every request carries it. The engine serves a stored candidate set or a
      drawn popup only for the snapshot it came from, or for one the reuse rule
      allows.
   2. A gather result carries the snapshot observed after the gather as well.
      The engine discards a result whose two snapshots differ, because a
      completer may change the working directory or an option.
   3. The adapter applies an edit only if its snapshot still equals the one the
      request was made with. This is a comparison of two values it already
      holds, not a judgement about the edit.

   The adapter may also remember the last snapshot it sent, in order not to
   send the same request twice. It does not use a remembered snapshot to decide
   whether a popup or a cached set is still good; that is 8.1.
9. **At rest, the screen holds the engine's decision for what is there now.**
   This binds an adapter that is called on every key. When a call into it ends
   and the shell waits for a key with none typed ahead, the popup on the
   screen, or its absence, is what the engine decided in reply to a request
   for the current snapshot at the current terminal size: by "Draw", by
   "Clear", or by "Nothing" where one of those was already in place. The
   adapter has not changed it since. It leaves a request out only when that
   already holds. An adapter that can see keys typed ahead may put the
   request off until the last of them; they do not cancel it. One that cannot
   asks on each key. The adapter does not decide for the engine:
   where no popup is wanted, as on a blank line or in a terminal too small,
   the engine says "Clear".

   A resize the shell can report to the adapter is a call like a key. A
   change the adapter is not called for, such as a trap changing the directory
   while the shell is idle, is answered at the next call. A resize in a shell
   that reports neither the change nor the size is outside the rule.

## Not protected

A change made outside the shell while the shell is busy, such as a directory
replaced at the same path during a gather or while the picker is open. Comparing
values cannot detect a change that is undone before the comparison, and the
specification below finds a failure even with all of rule 8 in force.

## Budgets on the input path

| Situation | Daemon round trips | Processes started |
|---|---|---|
| Snapshot and terminal size unchanged since the last request, whose answer is still on the screen | 0 | 0 |
| Snapshot changed, engine can answer | 1 | 0 |
| Snapshot changed, gather needed | 2 | 0, apart from what native completion starts |

"Unchanged" means the whole snapshot. A `cd` leaves the buffer alone and still
changes it.

Without a daemon the adapter starts one process per render or completion. That
path keeps behavior, not speed.

## Not yet specified

The contract says who decides. It does not yet give numbers or rules for:

- **Latency.** No target for key-to-popup time, such as a 95th or 99th
  percentile. The round-trip budget above bounds the count, not the duration.
- **Memory.** The daemon keeps 8 candidate sets, 16 popups and 128 abbreviation
  sessions, each set at most 1 MiB. There is no stated total and no per-shell
  share.
- **Cancellation.** What happens to a request, or a slow gather, once the
  snapshot has moved on. Rule 8 makes a late answer harmless; it does not stop
  the work.
- **Isolation between shells.** Several shells share one daemon and one cache.
  One shell's slow request can delay another's: from a read of the code, the
  daemon accepts requests on a single thread and collects file candidates
  there.
- **Failure.** A daemon restart, a timeout or a reply cut short must leave the
  edit buffer and pending keys untouched. This is the intent of the current
  code and is not written as a rule.

## Checked against a model

[`design/adapter-contract-spec/AdapterContract.tla`](design/adapter-contract-spec/AdapterContract.tla)
is a TLA+ specification of the exchange. TLC explores every interleaving of
typing, erasing, other edits, environment changes, slow gathers, Tab and daemon
restarts for two word positions, two environments and prefixes of up to two
characters over two letters. A violation is a popup drawn, or an edit applied,
from candidates that belong to another word, prefix or environment, or that
lack candidates.

| Configuration | Environment may change | Result |
|---|---|---|
| `Rule8Quiet` | Only by a widget, which the redraw hook follows | Holds (72,385 states). A popup on screen also always matches the snapshot while the shell waits for a key |
| `Rule8` | Also with no hook following: a trap while idle, a completer during a gather, a trap before an edit is applied | Holds (860,940 states) |
| `WithoutEngineCompare` | As `Rule8`, without 8.1 for popups | Violated: a trap changes the directory, then Tab selects from the popup drawn before |
| `WithoutPostGather` | As `Rule8`, without 8.2 | Violated: a completer changes the directory and the result is drawn as if it had not |
| `WithoutEditCheck` | As `Rule8`, without 8.3 | Violated: the directory changes after the picker closes and the edit is still applied |
| `OutsideChanges` | Also from outside the shell | Violated, as "Not protected" says |
| `WrongDeclaration` | As `Rule8`, and a source may wrongly declare its set independent of the prefix | Violated: a reused set lacks candidates |

Each part of rule 8 is therefore needed, and together they are enough, within
the model. `sh docs/design/adapter-contract-spec/check.sh` runs every
configuration on this page and checks that each holds, or breaks the property
its row names. It needs `tlc`.
CI runs it with the latest TLC release when a specification or this page
changes.

What the results rest on:

- The shell handles no key while a hook, a gather or the picker runs. Keys
  typed meanwhile are queued. This holds for Zsh widgets and hooks.
- Code that changes the environment and restores it counts as not having
  changed it.
- The word position stands for everything else in the edit state: the other
  words, the cursor and the text after it. The model does not look inside it.
- Whether a set depends on the typed prefix is given to the model, not derived.
  `WrongDeclaration` shows what follows when it is given wrongly.
- Nothing ties the specification's actions to the Rust or Zsh sources. It checks
  the design, not the code.

### Versions that differ

[`design/adapter-contract-spec/WireVersions.tla`](design/adapter-contract-spec/WireVersions.tla)
checks rule 6 where the adapter, the binary on disk and the running daemon are
of different versions. A version understands the structured body parts
introduced up to it (the file query, then the snapshot, then one more that
stands for the next). Installing a binary does not restart the daemon. The
adapter decides what a request carries, may have a request fail and ask the
daemon again, and then sends. TLC explores four versions of each, in every
combination the configuration allows.

"Older binaries appear" means a downgrade, or a second installation: shells
that use different binaries share the socket and any of them may start the
daemon, so the daemon can be older or newer than the binary a shell finds.

| Configuration | Older binaries appear | Result |
|---|---|---|
| `WireUpgrades` | No | Holds (1,710 states), and says little: what the adapter knows is then never more than the daemon and the binary understand, so nothing is refused. It is the control for the rows below |
| `WireDowngrade` | Yes | Holds (18,432 states): a daemon turns a request away for a part it lacks only if it changed after the handshake. Requests are turned away in this configuration, so the property is not empty |
| `WireStalePlan` | Yes, and a request is held to what the daemon named only when it is decided | Violated: a request fails, the adapter asks again and an older daemon answers, and the request decided before still carries the part |
| `WireNoCapability` | No, and the adapter sends whatever it knows how to | Violated: a daemon that has not changed since the handshake turns the request away |
| `WireTokens` | Yes, and a body part is announced by a token on a plain verb | Violated: a daemon restarted from an older binary ignores the token and takes the body for one without the part |
| `WireTokensUpgrades` | No, with tokens | Holds (1,710 states): tokens go wrong only when a daemon can be older than the adapter believes |
| `WireDowngradeTab` | Yes | Violated: the binary on disk rejects arguments named in a handshake since which neither it nor the daemon has changed |
| `WireAsksClient` | Yes, and the adapter also asks the binary what it understands | Holds (9,728 states). The code does not do this |

What follows from the results, within the model:

- A request has to be held to what the daemon named at the moment it is sent.
  That is enough: deciding by the capability as well changes no result. Looking
  only when the request is decided is not enough (`WireStalePlan`). The code
  did that for the snapshot in the automatic popup until a review of this model
  found it; file queries were already checked when sent.
- Announcing a part by the verb is needed when a daemon can be older than the
  adapter believes. That no daemon reads one part as another with verbs is how
  the model defines misreading, not something it finds: it does not model the
  order of the parts, a part revised under the same verb, or what the daemon
  does with a body it has misread. In the code an older daemon would take the
  part for the filter.
- `WireDowngradeTab` is a limit of the code today. The capability comes from
  the daemon's handshake, but Tab hands the values to the binary on disk as
  arguments. `WireAsksClient` holds because the adapter then knows no more than
  the binary understands.

What the code does around that limit, from reading it: when Tab passes an
argument the binary does not know, the binary exits with a usage error, the
adapter forgets what the daemon understands, and Tab runs the binary again
without a daemon. That second run leaves out the snapshot and the arguments
that only a daemon session uses, and keeps the file arguments, so it works only
if the snapshot was the one thing the binary did not know; otherwise Tab is
left to the shell's own completion. Tab passes such an argument only when it
has one to send: a snapshot has conditions of its own (see "Where the code
differs today"), and file arguments need a file query. The model shows a single
rejection; it checks no liveness, so whether the rejection recurs, which
depends on a later redraw asking the daemon again, is outside it.
[`configuration.md`](configuration.md) requires an install or a switch of
binaries to run `daemon stop`. That avoids the state after a downgrade, not
with a second installation, which shares the per-user socket.

Not modelled: what a body contains and the order of its parts; a part revised
under the same verb; refusals for other reasons, such as a malformed or
oversized body; capabilities as independent flags (the model orders them); the
`render` subcommand's binary protocol, which has no handshake; abbreviation
requests; replies and which of them a sender has opted into; and whether every
path in the daemon sends a reply (rule 5), which is a property of the code. No
liveness is checked.

### What the screen holds at rest

[`design/adapter-contract-spec/Asking.tla`](design/adapter-contract-spec/Asking.tla)
checks rule 9 for the automatic popup, in the form the code keeps it. Neither
specification above requires the adapter to ask at all. This one follows
the branches of `_zacrs_auto_popup`, the redraw hook of the Zsh adapter: what it
remembers, when it puts a pass off for typed-ahead keys, and how the insertion
widget it borrows meanwhile resumes one. TLC explores up to three keys typed
ahead at any moment, arriving also while a request is being made, over three
texts, one of which stands for nothing but spaces before the cursor.

The property: whenever the shell waits for a key and none is typed ahead, the
screen holds the answer to a request for the current text. It is weaker than
rule 9:

- The text before the cursor stands for the whole snapshot, and the size an
  answer was for is not tracked beyond whether a popup fits.
- Where the adapter decides for the engine, with only spaces before the cursor
  or in a terminal too small, nothing is required. Those are differences
  listed under "Where the code differs today".
- A request that is not dropped for keys typed ahead is taken to end with the
  engine's answer on the screen. A pass that ends without one, through a
  failed request or draw, is outside the model.
- A key leaves what is on the screen alone unless the hook then changes it.
  A widget that erases the screen itself, as `clear-screen` does, is outside
  the model; see the row for it under "Where the code differs today".

| Configuration | Differs from the model of the code in | Result |
|---|---|---|
| `Asks` | Nothing | Holds (139 states) |
| `AsksWithoutWidget` | Putting a pass off does not borrow the insertion widget | Holds (118 states) |
| `AsksAnswers` | Nothing; the property is instead that no answer ever reaches the screen | Violated, as it must be: answers are reached. That the property fails where nothing asks is `AsksHookSkipped` |
| `AsksBeforeFix` | A pass put off before it asked keeps the remembered text, as the code did | Violated: an answer is on the screen with keys typed ahead, one of them clears it and a later one brings the text back, which the hook takes for unchanged |
| `AsksHookSkipped` | Zsh may skip the redraw hook after any key; every key is an insertion | Violated after one key: nothing else asks |
| `AsksBorrowedSkipped` | Zsh may skip the hook while the insertion widget is borrowed | Violated: the last key typed ahead is not an insertion, so the borrowed widget does not run |
| `AsksBorrowedSkippedInsertions` | The same, and every key is an insertion | Holds (136 states) |
| `AsksGrows` | A terminal too small for a popup may grow | Violated: the text typed while it was small is remembered, and growing asks nothing |
| `AsksResized` | A terminal a popup fits may change size | Violated: with a popup up, Zsh erases it, the adapter forgets it, and nothing asks until the next key |

What follows from the results, within the model:

- `AsksBeforeFix` is a fault the model found in the code. A test on a
  pseudo-terminal reproduced it, and putting a pass off now forgets the text.
  The request it makes afterwards is for a snapshot already asked about, whose
  answer the adapter had taken off the screen.
- `Asks` rests on Zsh running the redraw hook after the last key of a burst.
  The same test shows the popup for the final text after bursts that end in a
  deletion, a cursor movement and a word kill, on one Zsh version; the
  borrowed widget runs only on insertions, so there the hook made the request.
  The test does not count hook runs after the keys in between.
- With that, the borrowed insertion widget is not needed for the property
  (`AsksWithoutWidget`). Without it, the widget covers one case
  (`AsksBorrowedSkippedInsertions`), and only if borrowing succeeds, which
  the model assumes and the code does not guarantee when another plugin has
  replaced the widget.
- `AsksGrows` and `AsksResized` are the two resize rows under "Where the code
  differs today". Zsh reports a resize to the adapter through `TRAPWINCH`,
  which is the call rule 9 means; both take it that a resize runs no redraw
  hook besides, as one run on a pseudo-terminal with Zsh 5.9.2 showed. A
  resize while the engine's answer was "no popup" changes nothing in the
  adapter, and the model, which does not track sizes, sees no fault there.

The property is an invariant of the states where the shell waits, not a
temporal property. That the shell comes to wait, which needs every request to
end, is not part of the specification. What else it leaves out is listed at
the top of the module: Tab and the other widgets that write what the hook
remembers are not followed, and one count stands for the keys Zsh has not read
and the keys the adapter has queued again, which the hook cannot see as typed
ahead.

### Who chooses the source

[`design/adapter-contract-spec/Sources.tla`](design/adapter-contract-spec/Sources.tla)
is the target for the "Roles" rows below, not the code as it is. It follows one
request for a snapshot that does not change.

The adapter runs native completion and sends the result with two facts that
native completion establishes: whether a file query is valid at the position,
and whether the word is a bare command word. The engine draws from that, lists
files itself, or replies with one more "Gather": native completion again, where
a completer still being loaded is likely (nothing is typed of the word), or the
shell's command tables. For the tables the adapter sends the names that share
the word's first character, and the engine picks those with the typed prefix or,
for a word that is long enough, the near ones. The order stays as it is today:
native, then files, then command names, then near command names.

TLC checks every combination of what the shell could report (51 of them, on
both the automatic popup and Tab) against that order:

| Configuration | Result |
|---|---|
| `SourcesEngine`, `SourcesEngineUncached` | Hold (374 states each): the popup comes from the source the order calls for on both paths; the command tables are read only for a bare command word; native completion runs at most twice and the tables are read at most once; each gather costs one exchange; the request ends |
| `SourcesTodayCommands` | Violated by the code's order: with no native result and no file query, the adapter reads the command tables at an argument too |
| `SourcesTodaySource` | Violated by the code's order: Tab does not run a lazy completer a second time, so it shows nothing where the automatic popup shows candidates |
| `SourcesTodayRest` | Holds (367 states): the code's order is bounded and ends as well |

The two violations are rows of "Where the code differs today". The cost of the
target is one more exchange where native completion returns nothing for a bare
command word, and one more where it is run again. Today those cases cost a
subshell and a second native run in the adapter, and no exchange.

The model takes as given that a file query and a bare command word exclude
each other, which holds when both come from native completion; the code's
handwritten command-position check can disagree with it (rule 1 row). It does
not model a snapshot that changes between two gathers, which rule 8 covers, a
daemon that does not know the new reply, or the subprocess path, where a reply
that asks for a gather means starting the process again.

## Other shells

The two tables above name no Zsh syntax. Six throwaway adapters each drove the
unchanged engine binary through Tab, a selection and the resulting edit in a
pseudo-terminal, on one Linux machine:

| Shell | Word and candidates from | Edit applied by | Gaps found |
|---|---|---|---|
| fish 4.9 | `commandline -ct`, `complete -C` | `commandline -rt` | Cursor position not available; no call on every key |
| bash 5.3 | `COMP_WORDS` and `COMPREPLY` inside programmable completion | Returning one `COMPREPLY` entry | Cursor position not available; no descriptions; no call on every key |
| PowerShell 7.6 | `CommandCompletion.CompleteInput` | `PSConsoleReadLine.Replace` | None for Tab |
| Nushell 0.116 | `commandline complete --detailed` | `commandline edit` | Cursor position not available |
| xonsh 0.25 | The prompt_toolkit completer | The prompt_toolkit buffer | Cursor position not available |
| Elvish 0.21 | `edit:wordify`, a completer the adapter chooses | `edit:current-command` | No single "complete this line" call, so command names were not covered |

Each ran three or four scenarios once, on the subprocess path only, so neither
the daemon nor an automatic popup was exercised, and none handled every reply
code. Five of the six needed a helper program to read the cursor position, which
is why that fact is optional and falls to the engine. The prototypes were not
kept: they were 20 to 40 lines each, untested, and depended on that helper.

## Where the code differs today

From reads of the adapter and protocol between 2026-11-28 and 2026-11-30. Items marked "read" were
found by reading and not confirmed by running.

| Rule | Difference | Status |
|---|---|---|
| Roles | Source order (native, then files, then command tables), the three-character threshold for typo rescue, the blank-buffer skip and "always accept a single candidate on Tab" are decided in the adapter | read |
| Roles | The adapter decides when native completion is run a second time: when the first run returns nothing and either a chained selection just happened or nothing follows the last space, which is not always where the word starts | confirmed |
| 1 | Command position has two definitions, and candidate kinds need both to agree: the native context, and a handwritten tokenizer that splits the line at `\|`, `\|&`, `\|\|`, `&&`, `&`, `;` and line breaks. The tokenizer alone is what the engine is told and what the command-table fallback and typo rescue go by. It does not take the word after an assignment (`FOO=1 gi`), after an opening `(` or after `if` for a command word. Nor the word after a precommand such as `sudo`, which is intended for kinds: such a name runs as an external program | confirmed |
| 1 | The typed word is the native one after a gather and "text after the last space" for the cache probe and for popup reuse. The engine splits the snapshot the same way to name a cache entry, and stores a gathered set only when the two words agree, so a word that starts elsewhere (after `>`, `;` or a quote) is never cached | confirmed |
| Roles | The adapter sends no snapshot, so nothing is cached, on the first word of the line, outside top-level command editing, when the working directory cannot be verified, when the buffer, working directory and home exceed 16,384 characters together or the buffer contains a NUL (Tab passes the values as arguments), and to a daemon without `snapshot=1`. The first is a decision the engine could make; the adapter makes it to save a round trip | confirmed |
| 8 | The adapter stores the lookup environment three times and compares it itself; the engine receives the values and uses them only to name cache entries | read |
| 2 | The engine computes a reuse token; the adapter discards it and sends the constant `1` | read |
| 4 | A failed file lookup and a malformed request each produce different replies on the socket, the subprocess render and Tab. An oversized set has the same result for the user on all three, through three different replies | read |
| 4 | A filter containing a line break, and a file request to a daemon without `filesystem=2`, go to the subprocess, where nothing is cached or reused | read |
| 4 | Terminal size comes from `COLUMNS`/`LINES` on the socket and from the terminal on the subprocess | read |
| 5 | A popup session the daemon ends on a read error, a truncated key or its 60 s idle timeout closes with no final line | read |
| 6 | What the daemon said about abbreviation requests is read when the adapter starts and is not forgotten when a popup request fails, so such a request can rest on a handshake with a daemon that has since been replaced | read |
| 6 | A daemon with the first revision of the file query knows the `render-files` verb and reads a request by its own revision, ignoring newer flags, if it takes the place of a newer daemon between the handshake and the request | read |
| 9 | With nothing but spaces before the cursor, or in a terminal under 4 rows or 8 columns, the adapter clears the popup itself and asks nothing. The first is the blank-buffer skip above; the size test repeats the engine's `Popup::fits_terminal`, which rule 3 keeps in the engine | read |
| 9 | After a resize with a popup up, Zsh has erased the popup and the adapter forgets it without asking again, so the shell waits with no popup until the next key | confirmed |
| 9 | `clear-screen` erases the popup and changes nothing the hook compares, so the shell waits with no popup until something does change | read |
| 9 | When Enter expands an abbreviation and editing continues, the adapter clears the popup and remembers the expanded line as handled, so nothing is asked about it | read |
| 9 | When a terminal too small for a popup grows, the redraw hook asks nothing until something it compares changes: it compares the line, the cursor and the lookup environment, not the size | read |
| Budgets | The cursor position is asked of the terminal on every changed key that draws | confirmed |
| Budgets | At an argument position where native completion finds nothing and no file request is valid, each changed key starts a subshell for a command-table gather that can only return something at command position | read |
| — | A candidate sent as the bare line `END`, with no columns after it, is the end of the candidate list. The Zsh adapter sends columns with every candidate, but joins candidates with line breaks without checking their text for one, so a match containing a line `END` still ends the list | read |

The last row is a limit of the framing, not a design gap.

## First use: reusing a gathered set for longer prefixes

Today the cache serves a stored set only for the identical prefix, so every new
character runs native completion again.

**The mechanism.** The engine may serve a stored set for a longer prefix in an
otherwise equal snapshot, filtering it itself. This is correct exactly when
gathering with the longer prefix would return the stored set filtered by that
prefix. Call such a set independent of the prefix.

**Who may say so.** Only the source of the set, as a declaration it can stand
behind:

- A provider the engine owns knows its own behavior. The file provider lists
  one directory, and that listing serves every longer prefix inside it.
- The user can declare a command context in configuration, for example that the
  arguments of `yay -S` are a fixed list.
- A native completer is arbitrary code and declares nothing. Its sets are served
  for the identical snapshot only, as today.

Without a declaration the engine requires an exact match. Nothing is inferred.

### Considered and not adopted: inferring independence

An earlier draft had the engine infer independence from what the adapter can
observe: the set was gathered with a non-empty prefix, and every native
`compadd` call was passed more words than matched. It is not adopted, for two
reasons.

It is not sound. A completer may choose its list from the prefix and still pass
words that do not match:

```zsh
_example() {
    if [[ $PREFIX == ab* ]]; then
        compadd abc abcd xyz
    else
        compadd apple apricot xyz
    fi
}
```

At `a` three words are passed and two match, so the set looks independent. At
`ab` native completion offers `abc` and `abcd`; the stored set has neither.

Its benefit is not shown. Measured on one machine over the 468 installed
commands that have a completer (about 20,000 inputs, 35,799 pairs of a prefix
and a longer one), the inference would have reused 4,041 pairs, 11%, or 3,703
of the 16,278 typed-prefix gathers that returned candidates, 23%. No pair missed
a candidate because of the inference, and the 251 pairs where a longer prefix
produced new candidates were all refused. But that counts how often it would
apply, not how much sooner a popup appears. Native completion took 9 to 15 ms
for `git` and `sudo` and about 400 ms for `yay -S` on that machine; where it is
already fast, skipping it buys little.

Revisit it when profiling of key-to-popup time shows that re-running native
completion dominates in contexts a declaration cannot cover. That needs the
latency target listed under "Not yet specified".
