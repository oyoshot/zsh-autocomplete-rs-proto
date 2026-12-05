# Shell adapter boundaries

The rule for deciding whether new behavior belongs in the adapter or the engine
is in [the adapter and engine contract](adapter-contract.md). This page gives
the reasons behind the adapter features that exist, where the code does not
state them.

## Abbreviation edits on Enter and Space

The engine owns configuration, exact abbreviation lookup, selection protection
and the literal edit. It does not classify reserved words, operators,
declarations, quoting or command boundaries from shell text: each adapter
supplies those as facts from its own shell.

A target is an unquoted command word, a verified replacement range and a
normalized command context. Range offsets count Unicode characters, as cursor
offsets do. The engine checks that the range is valid and holds the exact
trigger before replacing it. Where the adapter cannot establish the context,
there is no edit.

An adapter for another shell has to obtain the same facts from a native
facility and decline when it cannot. Passing one shell's raw tokens into a
common list of reserved words or operators is not supported.

What crosses the boundary:

| Operation | Fields |
| --- | --- |
| `reset` | No fields |
| `select` | Edit start, selection applied (`0`/`1`), identity known, word identity, word start |
| `accept`, `space` | Buffer, identity known, word identity, word start, word end, verified target available (`0`/`1`), normalized command context |

Word identity is the shell's literal first token, not its value after
expansion. It is compared only on the requests in the table above, not on
every keystroke, so a word the user selected, edited away from and returned to
stays protected. This avoids tracking every keystroke
and a request on every redraw. An unknown identity ends selection tracking for
the editing session; protection is not restored silently by a later edit. A new
line starts a new session.

Why the Zsh adapter establishes the target as it does:

- It asks its existing completion widget for context only, with the query
  cursor at the end of the command word and not at the editing cursor. Inside
  function parentheses Zsh otherwise reports a declaration as plain command
  words.
- It enables `COMPLETE_ALIASES` for the query alone, so that an alias name is
  reported literally.
- It requires the parser's command words to cover the whole lexical input, and
  native quoting to leave the command word unchanged. That excludes quoted
  words, substitutions and patterns wherever the cursor is. Reserved words are
  rejected, function declarations and command lists do not pass, and
  continuation prompts offer no target. Redirections are not supported.
- It offers a target only at a primary prompt: in a recursive editor, `vared`
  or `select` the input may be replacement text and not a command line. For
  Space, the cursor also has to be at the end of the command word.
- Before a Space query it checks `SUFFIX_ACTIVE`. A pending completion suffix
  goes straight to the insertion widget, because asking for completion context
  would consume that state even when nothing is edited.

On failure the input is kept. A malformed reply disables expansion until the
adapter is reloaded. A transport failure disables edits for the current line;
the adapter reconnects at the next new line, never while accepting or applying
a selection. A session the daemon no longer has leaves the line as typed.

Both need `edit_context=2` in the daemon's handshake. The opt-ins in the
configuration reach the adapter in the same handshake, as `enter_expansion=1`
and `space_expansion=1`. With both off, no abbreviation work is done on Enter
or Space.

How the adapter shares `self-insert` and the line hooks with other plugins is
in [design/zsh-integration-ownership.md](design/zsh-integration-ownership.md).

## Candidate set limit

The engine offers a popup only for a candidate set of at most 1 MiB. For a
larger set a render request draws nothing and a completion request sends Tab to
the shell's own completion. The limit is the same on every path, so a popup
that is drawn can always be selected from. The adapter does not hold the
limit: it sends the candidates and follows the reply.

## Files

The engine lists files itself and builds structured candidates, so file names
do not pass through line-delimited text. The order of sources is native
completion first, then files and the shell's command tables only when native
completion returns nothing.

When the Zsh adapter asks for files:

- Only at the end of an unquoted literal word of a simple command, an empty
  argument included. It captures the native words and prefix before a completer
  can change them, and lexes the whole buffer to check the capture only when
  native completion returned nothing.
- Not for quoted or escaped words, substitutions, patterns, a cursor inside a
  word, continuation or recursive editors, or arguments after an aliased head
  or a precommand modifier such as `exec`. Those stay with native completion.
- A bare command word goes to the command tables; `./` and `~/` paths are
  files.

What the lookup is tied to:

- Each request carries an absolute base: the working directory, or `HOME` for a
  home-relative path. The adapter checks that `$PWD` still names the shell's
  real working directory before asking or reusing.
- Before the picker opens, the adapter records the physical directory. A change
  of directory while the picker is open prevents a relative edit.
- A completer that changes the directory or `HOME` after the context was
  captured invalidates the query.

Shell options carried into the lookup: with `CASE_GLOB` off, names match
without regard to case; with `CASE_PATHS` also off, so do the typed parent
directories. `GLOB_DOTS` lets a name without a leading dot match hidden
entries.

How a selection is inserted:

- The path is kept apart from its display text and from configured suffixes.
  Exact file name bytes, tabs and line breaks included, survive collection and
  selection; names that are not UTF-8 are skipped, never converted.
- Zsh quotes the path with its own quoting before the suffix is applied, and
  also quotes a token that matches an alias.
- Extending the word to the candidates' common prefix is off for files, so that
  cancelling cannot leave unquoted display text on the line.
- A home-relative candidate is displayed as typed and inserted as a quoted
  expanded path.
- A reply that is cut short or does not decode leaves the input as it was.

Limits: 1 MiB of candidate rows and path data for a query, 1 MiB of path data
for each level of parent directories when matching without regard to case, and
65,536 directory entries scanned in all. Past a limit, or on an error while
reading a directory, the whole set is dropped: a partial set must not be
selected from automatically.

Linux and macOS are validated, with the Zsh adapter, Unix sockets and a
pseudo-terminal. Paths are built through the host's own path handling, which
does not amount to a working Windows runtime.
