# Adapter and engine contract

This is the rule for deciding where new behavior goes. It states the target,
then lists where the current Zsh adapter and protocol differ from it.
[`shell-adapters.md`](shell-adapters.md) gives the reasons behind the adapter
features that exist; this page is what a new feature is checked against.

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
   while the shell is idle, is answered at the next call. A change of the
   screen that the shell does not report at all is outside the rule; see "Not
   protected".

## Not protected

A change made outside the shell while the shell is busy, such as a directory
replaced at the same path during a gather or while the picker is open. Comparing
values cannot detect a change that is undone before the comparison, and the
specification below finds a failure even with all of rule 8 in force.

A change of the screen that the shell does not report to the adapter: output
from another program over the popup, a terminal cleared by its emulator, a
resize in a shell that reports neither the change nor the size, or a widget
that erases the screen. Zsh gives a widget no sign that it is about to repaint.
The Zsh adapter draws the popup again after `clear-screen` and `.clear-screen`,
which it knows by name; a widget that erases the screen under another name
leaves no popup until something the redraw hook compares changes.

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

## Under the proxy (experimental)

[`proxy.md`](proxy.md) describes a process that runs the shell on a
pseudo-terminal of its own and shows the popup itself (issue #246). Under it
the adapter gathers and asks the daemon as above, but nothing it writes
reaches the terminal as it is. It reports to the proxy by escape sequences in
the shell's output, which the proxy takes out of the stream, and the daemon
puts a frame between two such reports; "How the adapter is heard" there gives
their form.

| Part of the contract | Without the proxy | Under the proxy |
|---|---|---|
| Draw | Write the given bytes | Write the given bytes. The request names the proxy's key (`proxy_key=`), and the engine has put the frame between a `frame-begin` and a `frame-end` report. The first says where the popup is, how far the engine scrolled, the terminal size it was rendered for, and how to ask the daemon for it again. A daemon that does not name `proxy_frame=2` in its handshake is not asked, and there is no popup. Nor is there for a reply whose first line does not say `handed_over=1` |
| Clear | Remove the popup | Report `clear` |
| Terminal cursor position | Asked of the terminal | Asked of the proxy (`cursor?`), which answers from its model of the screen |
| Tab | The picker is told where the popup is, so that it can take it away | Report `clear`; the picker then draws on the terminal itself |
| A resize | The adapter forgets the popup; there is none until the next key (the rule 9 row below) | The adapter does nothing. The proxy asks the daemon for the popup again (`popup_again=1`), without a call into the shell |

Where it falls short of the rules, open:

- Rule 4: where the automatic popup would be rendered by a subprocess, as
  without a daemon, there is none. The subprocess draws on the terminal
  itself, which the proxy would take for the shell's output, so the adapter
  does not start it.
- Rule 9: the proxy has one request to the daemon out at a time, and waits up
  to 5 seconds for its answer. It asks for a place once, until a request goes
  for another place or a popup drawn from the answer goes. If no answer
  comes, or the daemon cannot be reached, the shell waits with no popup at
  that place until a request goes for another place or the next key.

Which side of the contract the proxy is on, the adapter's or the engine's, is
not settled.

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

Three TLA+ specifications in
[`design/adapter-contract-spec`](design/adapter-contract-spec) check parts of
the rules. `sh docs/design/adapter-contract-spec/check.sh` runs every
configuration with `tlc` and checks that each one holds, or breaks the property
named for it; CI runs it when a specification or this page changes. The header
of each module says what it assumes and what it leaves out. None is tied to the
Rust or Zsh sources: the first two check the design, and the third a model of
the redraw hook written by hand from the code.

| Specification | What it checks | What follows, within the model |
|---|---|---|
| `AdapterContract.tla` | Rule 8: no popup is drawn and no edit applied from candidates that belong to another word, prefix or environment, under every interleaving of typing, other edits, environment changes, slow gathers, Tab and daemon restarts | Each of 8.1, 8.2 and 8.3 is needed, and together they are enough. A change from outside the shell is not covered, as "Not protected" says. A source that wrongly declares its set independent of the prefix breaks reuse |
| `WireVersions.tla` | Rule 6 where the adapter, the binary on disk and the running daemon are of different versions | A request has to be held to what the daemon named at the moment it is sent; deciding earlier is not enough. Announcing a body part by the verb is needed when a daemon can be older than the adapter believes. Tab is not covered by the handshake (see the rule 6 row for Tab below) |
| `Asking.tla` | Rule 9 for the automatic popup: whenever the shell waits for a key and none is typed ahead, the screen holds the answer to a request for the current text. Weaker than the rule: the text before the cursor stands for the whole snapshot, and nothing is required where the adapter decides for the engine | Holds, provided Zsh runs the redraw hook after the last key of a burst. The insertion widget the adapter borrows while keys are typed ahead is then not needed for the property; without that, it covers only a burst that ends in an insertion, and only if borrowing it succeeds. The two resize rows below are violations |

## Other shells

The tables under "What the adapter sends" and "What the engine returns" name no
Zsh syntax. Six throwaway adapters each drove the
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

Each ran on the subprocess path only, so neither the daemon nor an automatic
popup was exercised, and none handled every reply code. Five of the six needed
a helper program to read the cursor position, which is why that fact is
optional and falls to the engine. The prototypes were not kept.

## Where the code differs today

From reads of the adapter and protocol between 2026-11-28 and 2026-11-30. Every
row has since been made to happen, the last of them on 2026-12-01: in Zsh
5.9.2 under a pseudo-terminal on Linux, with a daemon and without one where the
row applies, and by a request sent straight to the socket or the binary where a
clause is about a reply alone. macOS and a real terminal emulator were not part
of that.

| Rule | Difference | Status |
|---|---|---|
| Roles | The adapter sequences the sources: native completion; only when it returns nothing, a file query where the position allows one, otherwise the command tables by prefix; and when there is still nothing, the tables again by first character for typo rescue. It gathers rescue names only for a command word of three characters or more. The engine holds the same number a second time, for whether a typo is allowed at all. On Tab the adapter asks for single-candidate acceptance as a constant; whether the set has one candidate, and is inserted without a popup, is the engine's decision. The blank-line skip is in the rule 9 row | confirmed |
| Roles | The adapter decides when native completion is run a second time: when the first run returns nothing and either a chained selection just happened or nothing follows the last space, which is not always where the word starts | confirmed |
| 1 | Command position has two definitions, and candidate kinds need both to agree: the native context, and a handwritten tokenizer that splits the line at `\|`, `\|&`, `\|\|`, `&&`, `&`, `;` and line breaks. The tokenizer alone is what the engine is told and what the command-table fallback and typo rescue go by. It does not take the word after an assignment (`FOO=1 gi`), after an opening `(` or after `if` for a command word. Nor the word after a precommand such as `sudo`, which is intended for kinds: such a name runs as an external program | confirmed |
| 1 | The typed word is the native one after a gather and "text after the last space" for the cache probe and for popup reuse. The engine splits the snapshot the same way to name a cache entry, and stores a gathered set only when the two words agree, so a word that starts elsewhere (after `>`, `;` or a quote) is never cached | confirmed |
| Roles | The adapter sends no snapshot, so nothing is cached, on the first word of the line, outside top-level command editing, when the working directory cannot be verified, when the buffer, working directory and home exceed 16,384 characters together or the buffer contains a NUL (Tab passes the values as arguments), and to a daemon without `snapshot=1`. The first is a decision the engine could make; the adapter makes it to save a round trip | confirmed |
| 8 | The adapter keeps the lookup environment in three places and compares it itself: the one it last asked about (the redraw hook), the one the visible popup was drawn for (reuse on Tab), and the one a file query was captured under (checked after the gather). The engine receives the values and uses them only to name cache entries. A request holds one snapshot, so the engine cannot do 8.2. The adapter does it for the file query only: when a completer changes the directory during a gather, it drops the file query. What native completion returned in that gather is still sent, under the snapshot taken after it, and the engine draws and stores it | confirmed |
| 2 | The engine computes a reuse token on the socket and on the subprocess render. The adapter reads neither and sends the constant `1` when Tab, with a daemon, reuses the popup on the screen. The engine tests only that a token is present: the real token, `1`, `0` and any other text get the same reply, and what is reused is found by the adapter's popup key only when the request has no snapshot, as on the first word. With a snapshot the engine finds the set in its candidate cache by the snapshot, and the popup key is not consulted | confirmed |
| 4 | A file lookup that fails (an unreadable directory, or one over the scan limits) is `EMPTY` on the socket and exit status 1 on the subprocess render, the same as no candidates, and `DONE 5` on Tab, which then does not fall back to native completion. A directory that does not exist is no candidates on every path. A request the daemon cannot read gets `ERROR …` on the socket. Arguments the binary cannot read get a usage error from it, with or without a daemon. Tab does not treat a candidate list cut short as an error. One candidate that is not UTF-8 therefore gives no automatic popup, costs the shell its daemon for up to a second, and on Tab completes from the candidates before it. A set over 1 MiB shows no popup on any path, through `ERROR payload too large`, exit status 1 and `DONE 4`; on Tab the key then goes to native completion | confirmed |
| 4 | A filter containing a line break (a carriage return or a line feed), and a file request to a daemon without `filesystem=2`, are rendered through the subprocess and, on Tab, by the binary without a daemon. Nothing is stored for them: every call runs native completion again and starts a process, and Tab cannot reuse the popup. For the line break the subprocess still asks the running daemon to draw, in the binary request format, which has no snapshot and no popup key. For the file request the cache is still asked on every key after the first word, and misses. No popup was seen for a filter with a line feed, only for one with a carriage return | confirmed |
| 4 | Terminal size comes from `COLUMNS`/`LINES` on the socket render and on Tab without a daemon, and from the terminal itself on the subprocess render and on Tab with a daemon, whose client ignores the size it is passed. Where the terminal reports no size, the automatic popup and Tab disagree about whether a popup fits | confirmed |
| 6 | A daemon with the first revision of the file query (`filesystem=1`) knows the `render-files` and `complete-files` verbs. If it takes the place of a newer daemon between the handshake and the request, it reads a file request that carries no snapshot, such as one on the first word of the line, by its own revision. It ignores the newer flags and answers as its own revision would, with no error: hidden files are missing from the popup, a name typed in another case finds nothing, and for a `~/` word Tab inserts a path relative to the working directory. Nothing tells the adapter. A request with a snapshot has a `+snapshot` verb, which that daemon refuses by closing without a reply; the adapter marks the daemon unavailable, reads its handshake again up to a second later, and from then on sends it no file requests. That revision was never on `main` | confirmed |
| 6 | Tab passes the snapshot to the binary on disk on the strength of the daemon's handshake, and the file arguments whatever the handshake says. A binary that does not know an argument exits with a usage error. After a run with a daemon, the adapter then forgets what the daemon understands and runs the binary again without a daemon and without the snapshot, which works only if the snapshot was the one thing the binary did not know. Otherwise Tab is left to the shell's own completion. The adapter reads the same daemon's handshake again up to a second later, so a later Tab on a line that sends a snapshot repeats the failed run. Running `daemon stop` on install, as [`configuration.md`](configuration.md) requires, avoids the snapshot failure after a downgrade. It does not avoid the file arguments, which a binary that lacks them is still given on Tab and for the automatic popup. Nor does it help with a second installation, which shares the per-user socket | confirmed |
| 9 | With nothing but spaces before the cursor, or in a terminal under 4 rows or 8 columns, the redraw hook clears the popup itself and asks nothing. Tab asks in both cases. Asked about a blank line, the engine draws whatever candidates it is given, so the first skip is a decision the engine does not make today. The size test repeats the engine's `Popup::fits_terminal`, which rule 3 keeps in the engine; the two agree at both limits | confirmed |
| 9 | After a resize with a popup up, Zsh has erased the popup and the adapter forgets it without asking again, so the shell waits with no popup until the next key. Asking from the resize trap was tried and is not the way: a resize that arrives during a pass loses typed keys to a second cursor query, and a widget run from a trap replaces `LASTWIDGET`, which breaks joined kills, `yank-pop` and history search by prefix. Open until the popup is drawn another way | confirmed |
| 9 | When a terminal too small for a popup grows, Zsh does not run the redraw hook for the resize, and at the next key the hook asks nothing unless something it compares has changed: it compares the line, the cursor and the lookup environment, not the size. The trap cannot ask, for the reasons in the row above | confirmed |
| Budgets | The cursor position is asked of the terminal on every changed key that draws | confirmed |
| — | A candidate sent as the bare line `END`, with no columns after it, is the end of the candidate list on the socket and on Tab. The Zsh adapter sends columns with every candidate, but joins candidates with line feeds without checking their text for one, so a match containing a line `END` still ends the list there. The subprocess render reads its input to the end and lists the pieces as candidates. On every path a match containing a line feed becomes more than one candidate | confirmed |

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
