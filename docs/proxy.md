# The proxy (experimental)

`zsh-autocomplete-rs proxy -- zsh` runs the shell on a pseudo-terminal and
stands between it and the terminal. It is hidden from `--help` and exists to try the idea in issue #246: the automatic popup is shown by
a process that sees everything the shell draws and hears of a resize itself.
Nothing changes for a shell that is not started this way.

Under the proxy the adapter still gathers candidates and has the daemon render
the popup. It does not draw on the terminal. It reports to the proxy, and
passes on the frame, which the daemon has put between two reports; the proxy
shows it.

## Starting it from `.zshrc`

Source `zsh-autocomplete-rs.proxy.zsh` first in `.zshrc`:

```zsh
source /path/to/zsh-autocomplete-rs.proxy.zsh
```

An interactive shell on a terminal then starts the proxy with a second shell
under it and waits. A shell given a command (`zsh -ic …`) or a script starts
none. The second shell is the same zsh as the waiting one where `/proc` says
which file that is, and the one zsh was started as otherwise. It is a login
shell if the waiting one is, so `.zprofile` runs in both, and `.zlogin` and
`.zlogout` in the second only. That second shell reads `.zshrc` again, finds
itself under the proxy, and goes on to the rest of the file. Its `SHLVL` is
that of the waiting shell, so a prompt that shows nesting shows none. When it
exits, the waiting shell exits with its status.

The proxy is a child of the waiting shell, not a replacement for it. If the
proxy dies or is asked to end (`SIGTERM`), the waiting shell says so and goes
on through `.zshrc` as a shell without the proxy: the session is still there,
without what was in the shell that went with the proxy. The terminal is put
back in the waiting shell's modes (`ttyctl -f` while the proxy runs). The
proxy tells the end of the shell from its own by writing the shell's status to
a pipe the waiting shell reads (`--done-file /dev/fd/3`); an exit status alone
cannot, since `exit 137` and a kill look the same.

Set `ZACRS_NO_PROXY` to anything to start no proxy.

## What the proxy does

- It keeps a model of the screen, fed every byte the shell writes. The popup
  goes to the real terminal only, so the model holds what is under it, and
  removing the popup is drawing those rows again from the model.
- It writes bytes of its own only where the shell's output is between escape
  sequences and between characters.
- It asks the terminal where the cursor is at the start, after a resize, and
  when a full-screen program gives the screen back, unless it draws the whole
  screen again from the model then, which puts the cursor where the model has
  it. The adapter's own question on each key is answered from the model.
- A terminal has its new size a moment before the proxy hears of it, and a
  popup drawn or removed in that moment lands on rows the model does not
  expect. On a resize with a popup up, or within 250 ms of one being drawn or
  removed, the proxy draws the whole screen again from the model instead of
  asking. Lines the terminal had rewrapped are then as the model has them.
- When the line moves without the adapter being called (a resize, or a widget
  that clears the screen), it waits until the shell has been quiet for 30 ms,
  checks that the screen still shows the text the popup was for, and asks the
  daemon for the popup again at the new place. No widget runs in the shell. A
  daemon that does not take the connection at once is not waited for.
- It has one request out at a time, and waits up to 5 seconds for the
  answer. Keys and the shell's output pass meanwhile. The daemon serves one
  connection at a time, and renders a request the proxy has stopped waiting
  for before the next, so a second request would only wait behind the
  first. Once a request ends, however it ends, the place where the line is
  then is asked for, if the request was for another.
- It asks for a place once, until a request goes for another place or a
  popup drawn from the answer goes: the answer for the same place and text
  would be the same. A line that passes elsewhere and comes back, with no
  request gone for where it passed, is not asked for again.
- It draws an answer once the line is where it asked for, the shell's output
  is between sequences, no full-screen program has the screen, the terminal
  has said where its cursor is or not said so in 300 ms, the screen shows the
  text the popup was for, and the shell has been quiet for 30 ms. Every
  answer waits for that. One that comes before then, such as with the cursor
  elsewhere for the moment or the shell's output stopped inside a sequence,
  is kept. It drops a kept answer when the adapter reports, or when a
  request goes for another place.
- What the shell writes after a frame's start mark is held until its end mark.
  An end mark that has not come after a second, or after more than a frame can
  be, never will: the adapter was cut off. What was held then goes to the
  terminal as the shell's output, and so does any part of the popup in it,
  which stays until the shell draws over it.

## How the adapter is heard

The proxy puts two variables in the shell's environment:

| Variable | Value |
|---|---|
| `ZACRS_PROXY` | The name of the terminal the proxy made. The adapter reports only when this is its own `$TTY`, so a shell that inherits the variable on another terminal works as usual. |
| `ZACRS_PROXY_KEY` | A key made up for this run, of letters and digits. The adapter reads it once, and with any other key does not report. |

A report is an escape sequence in the shell's output, which the proxy takes out
of the stream. The daemon writes `frame-begin` and `frame-end` around a frame
it renders, and the adapter passes them on; the adapter writes the others.

```text
ESC ] 59269672 ; <key> ; <report> BEL
```

A sequence with another key, such as one in a file shown with `cat`, is passed
on to the terminal like any other.

| Report | Meaning |
|---|---|
| `cursor?` | Where is the cursor? The proxy answers on the shell's input in the terminal's form, `ESC [ row ; column R`. The adapter asks before it hands a frame over or takes the popup away, so the proxy drops the request for the popup before, and any answer to it. After asking, the adapter may instead put its pass off for keys typed ahead, and then reports `clear` only if it has a popup up. Either way the proxy holds no request until a later pass of the adapter's hands a frame over, so a resize before then brings no popup back. |
| `frame-begin;<row>;<height>;<scrolled>;<rows>;<columns>` | The bytes up to `frame-end` are a popup on `height` rows from `row`, for which the engine scrolled the screen by `scrolled` rows, rendered for a terminal of `rows` by `columns`. A frame for another size than the terminal has is not shown. May be followed by `US <socket> US <popup key> US <prefix>`: how to ask the daemon for this popup again. |
| `frame-end` | The end of the frame. |
| `clear` | No popup belongs on the screen. |

## What the daemon is asked

The adapter adds `proxy_key=<key>` to a render request, so that the daemon
puts the frame between `frame-begin` and `frame-end` reports with that key.
It asks this only of a daemon that names `proxy_frame=2` in its handshake.
It asks a daemon that does not again what it can do, on a key at least a
second after it last said, since one that can may take its place after an
update. The daemon's reply then says `handed_over=1` in its first line. A
daemon that took the socket over since the handshake may not know the key,
and would send the frame as it is: the adapter writes no frame whose first
line does not say so, and asks the daemon again what it can do. When the request is too long for a report, the daemon leaves it out of
`frame-begin`, and the popup comes back with the next key instead.

The proxy asks for a popup again with:

```text
render <row> <column> <columns> <rows> popup_key=<key> popup_again=1
<prefix>
END
```

The daemon answers with the popup it last showed for `popup_key`, rendered for
the new cursor and size with the options it was shown with, and only if
`prefix` is the text it was shown for. Otherwise it answers `EMPTY`.

## Not done

- A proxy that dies takes the shell under it along: its history of the
  session, its variables and its jobs. The shell that waited goes on.
- Started from `.zshrc`, every terminal has one shell more, which only waits.
- No key is taken from the shell. The picker opened by Tab draws itself as
  before; the adapter tells the proxy to take the popup away first.
- Without a daemon the adapter shows no automatic popup under the proxy, nor
  with one that does not name `proxy_frame=2` in its handshake, such as a
  daemon that was running before an update.
- A daemon that has not answered in 5 seconds or could not be reached gives
  no popup at that place until a request goes for another place or the next
  key. Nor does one that has started again since the popup was shown: it has
  forgotten the popup and answers that it has none.
- After a resize only the cursor's row in the model is put right. A terminal
  that rewraps its lines can leave the model wrong elsewhere until the shell
  redraws.
- A full redraw after a resize draws the screen as the model has it. What was
  on the terminal before the proxy started is not in the model and goes, and
  a line the model cut when the terminal narrowed stays cut when it widens.
- The check that the screen still shows the popup's text compares the end of
  the text before the cursor with the word the popup is for. A longer word
  that ends with it, such as `ag` for `g`, passes too. For an empty word, as
  after `git `, nothing is compared.
- The proxy answers the adapter's `cursor?` from its model even while it waits
  for the terminal to say where its cursor is. If the terminal's answer moves
  the model before the adapter's frame comes, the frame is drawn for the row
  the adapter was told, not the one the line is on.
- A popup is drawn again where it was as long as the line stays on its row.
  When the shell draws the line again at another column without the adapter
  being called, such as with a prompt that changes width, the popup stays
  where it was until the next key or until the line leaves its row.
- A request sent again is for the column the adapter asked for. The proxy
  learns how far that is from where the cursor rests when it draws the
  adapter's frame, after the shell has drawn the key. A frame rendered for
  the size before a resize is not drawn, so the distance measured for the
  popup before it is used. After a key of another width than that popup's,
  such as a wide character after a narrow one, the popup asked for again is a
  column off until the next key.
- A terminal's answer and Shift+F3 are the same bytes. Until the terminal
  answers a question of the proxy's, for at most 3.3 s, the key is taken for
  the answer. The proxy asks at the start, after a resize, and when a
  full-screen program gives the screen back, unless it draws the whole screen
  again then.
- The terminal's answer about its cursor moves the model only where the
  shell's output is between sequences. If the shell's output stays inside one
  until 300 ms after the question, the proxy stops waiting and drops the
  answer, and the model keeps the row it had, which the adapter is then told.
- Tested in tmux and on a pseudo-terminal a test plays the terminal of, and
  used day to day in herdr inside Ghostty, on Linux under WSL. Not yet tried
  in other terminal emulators, or on macOS.

## Inside herdr

This is a workaround for herdr alone, on Linux only. All of it is in
`src/proxy/herdr.rs`, with its test in `tests/support/popup_proxy_herdr.zsh`;
the proxy calls it in three places and starts its stand-in as the hidden
command `herdr-stand-in`.
Outside herdr none of it runs. Remove it once herdr sees an agent under a
program that runs the shell on a terminal of its own.

[herdr](https://herdr.dev) shows coding agents in a sidebar. It knows an
agent by the processes in front on a pane's terminal, and under the proxy the
proxy is in front while the agent is in front on the proxy's own terminal.
herdr's issue #803 tracks the same gap for other tools that wrap the shell in
a terminal of their own. herdr documents a hint for such wrappers: a process
in front whose environment has `HERDR_AGENT=<agent>` is taken for that agent,
and the screen is read with the agent's rules. herdr ignores a name it does
not know.

With `HERDR_ENV=1` in its environment, the proxy uses it:

- It looks once a second at which process group is in front on its own
  terminal.
- When one other than the shell has been in front for a second, it starts a
  stand-in, `zsh-autocomplete-rs herdr-stand-in`, with `HERDR_AGENT` set to
  the program's name and the program's working directory. For an interpreter
  such as `node` or `python3`, the name is that of the script.
- The stand-in leads a new process group, and the proxy joins it and puts it
  in front. herdr looks for an agent only for a few seconds after a group
  first comes in front, so a stand-in added to a group already in front would
  not be seen.
- When the program leaves, or is stopped, the stand-in goes, and the proxy
  goes back to the group of the shell that waits for it, which it also rests
  in from the start. A job brought back with `fg` gets a stand-in again.
  herdr then sees the shell it started in front, as without the proxy, and
  forgets the agent at once.

Not done:

- A shell without job control (`unsetopt MONITOR`) runs every command in its
  own process group, so nothing else is ever in front and no agent is shown.
- A proxy that leads its session, started as the pane's own process rather
  than from a shell, cannot join another process group, and no agent is shown.
- It finds the program in front through `/proc`, which other systems lack.
- An agent started by a launcher whose name is neither the agent's nor an
  interpreter's is not shown.
- While an agent runs, `ps` shows the stand-in, and herdr shows the stand-in,
  not the agent, as the process in front. At the prompt herdr shows the
  directory of the shell that waits, not of the shell under the proxy.
