# Completion IR: requirements

A draft. It lists what a shell-independent representation of a completion
request and its answer has to satisfy, and what is still to be decided. It
proposes no encoding and no types yet.

The requirements come from the rows of "Where the code differs today" in
[the adapter and engine contract](../adapter-contract.md) that concern the
shape of what crosses the boundary. Those rows were left unfixed on purpose,
to be closed by this work. Each requirement names the row it answers by its
rule.

## What the IR is

Two values and nothing else:

- **A request**: the facts an adapter reports, as listed under "What the
  adapter sends" in the contract.
- **An answer**: one of the instructions listed under "What the engine
  returns".

Today there is no such value. There are three request formats (text lines on
the socket, arguments to the binary, and a binary request from the subprocess
to the daemon), and each carries a different subset of the facts.

## Requirements on the request

| # | Requirement | Answers | Today |
|---|---|---|---|
| Q1 | One request value, the same on every path. A path may carry it differently; it may not carry less | Rule 4, all three rows; rule 6, Tab | Three formats. The binary request has no snapshot and no popup key; arguments have a length limit and cannot hold a NUL |
| Q2 | A candidate is a structured value. Its text may contain a line feed. Text that is not valid in the request's encoding is refused or carried by a stated rule, the same on every path. No candidate text can end the list | The `END` row; rule 4, unreadable request | Lines joined by line feeds, ended by a bare `END`; a match with a line feed becomes several candidates; one that is not UTF-8 gives three different results |
| Q3 | The word being completed and the command position are each stated once, from the shell's own facts. The engine does not split the buffer again to find either | Rule 1, both rows | Two definitions of each; the engine splits at the last space to name a cache entry |
| Q4 | A gather result carries the snapshot taken before the gather and the one taken after it | Rule 8 | One snapshot, taken after. Candidates computed in one directory are stored as belonging to another |
| Q5 | Every request carries the snapshot. Whether a result is stored is the engine's decision | Roles, snapshot exemptions | The adapter sends none on the first word and in four other cases |
| Q6 | The adapter reports what each source offers; the engine chooses among sources and holds every threshold. Names that have not been matched against the word travel as a part of their own, never among candidates that have | Roles, source order; Roles, second native run | The adapter sequences the sources and holds the three-character threshold. The engine assumes every candidate already matches the word |
| Q7 | Terminal size and cursor position are fields of the request, and the engine uses the fields | Rule 4, terminal size | Tab with a daemon ignores the size it is passed |
| Q8 | The lookup environment is sent as values. The adapter keeps at most the last request it sent, to avoid sending it twice | Rule 8 | Three stores, compared by the adapter |

## Requirements on the answer

| # | Requirement | Answers | Today |
|---|---|---|---|
| A1 | One set of answers on every path. "No candidates", "the lookup failed" and "too large to show" are three answers, each the same everywhere | Rule 4, replies | `EMPTY`, exit status 1 and `DONE 4`/`DONE 5`, which merge and split these differently on each path |
| A2 | "Draw" is rows of styled text and a wish for where they go. Whoever places them turns them into terminal output | Rule 9, both resize rows; Budgets | Terminal bytes for one position, computed by the engine from a cursor position the adapter asked the terminal for |
| A3 | An identifier in an answer either identifies something or is not sent | Rule 2 | The reuse token is computed, ignored by the adapter, and tested only for presence |
| A4 | Where no popup is wanted, the engine says so. The adapter does not decide by itself that a line is blank or a terminal too small | Rule 9, blank and small | The redraw hook decides both and asks nothing |

A2 is what lets the way the popup is drawn be chosen later. The same answer
has to be usable by the direct write of today, by the shell's own completion
list (#241) and by a process between the terminal and the shell (#246). With
a placer that keeps the rows, a resize can be answered without calling the
shell, which is what the two resize rows wait for.

## Requirements on versions

| # | Requirement | Answers | Today |
|---|---|---|---|
| V1 | A receiver that does not know the revision of a request refuses it with a reply. It never reads the request as an older one | Rule 6, older daemon | Flags added under an existing verb are ignored by an older daemon, which answers as if they were absent |
| V2 | The binary on disk is held to what it understands in the same way as the daemon, and by the same statement | Rule 6, Tab | File arguments are passed whatever was learned; a refusal is a usage error, found by running it |

## Constraints the IR must stay within

- **The input path budget** in the contract: no request when nothing changed,
  one round trip when the engine can answer, two when a gather is needed.
- **No added work in Zsh.** A request has to be cheap to write with builtins.
  Fields prefixed by their length, as the snapshot and the file query already
  use, cost no parsing and no quoting on the Zsh side.
- **What the engine assumes about candidates.** Single-candidate acceptance,
  the fallback to native completion on Tab, the cache and filtering inside an
  open popup all take the candidates for already matched. Q6 keeps that true.

## To be decided

1. **A4 against the budget.** Asking the engine on a blank line costs a round
   trip on keys that cost none today. Either the engine is asked, or the
   contract names "nothing before the cursor" as a case the adapter may answer
   itself.
2. **The picker session.** Tab opens a session in which the binary reads keys
   and draws frames until a selection. Whether the IR covers that exchange, or
   only the request that opens it and the edit that ends it.
3. **One change or several.** The requirements can be met path by path
   (socket first, then Tab, then the subprocess) with the old formats kept
   alongside, or in one change that removes them. The first is safer to
   review; the second avoids a period with four formats.
4. **The subprocess path.** Without a daemon each request starts a process.
   Q1 either gives that path the full request, or the path is reduced to
   starting a daemon and nothing else.
