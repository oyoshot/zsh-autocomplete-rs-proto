mkdir -p "$HOME/project" "$XDG_CONFIG_HOME/zacrs"
: > "$HOME/project/README.md"
print -rl -- '[completion]' 'expand_abbreviation_on_space = true' \
    'expand_abbreviation_on_enter = true' '' '[abbreviations]' 'gs = "print expanded"' \
    > "$XDG_CONFIG_HOME/zacrs/config.toml"

cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    zmodload() {
        [[ "$1" == (zsh/net/socket|zsh/net/unix) ]] && return 1
        builtin zmodload "$@"
    }
fi
cd "$HOME/project"
# A user with this option set sees a warning on the edit line for every
# parameter a function creates without declaring it.
setopt warn_create_global
# Helpers return through REPLY, and zsocket writes it. The probe reports the
# global, which must still hold what the user left there.
typeset -g REPLY=user-value
# Plugin managers source from inside a function, where an undeclared
# assignment at the top of a file warns as well.
_test_load() { source "$ZACRS_PLUGIN"; }
_test_load
_test_ready() { print -r -- "$TTY" > "$HOME/tty"; print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$(( ++_test_probes )):$BUFFER:$REPLY" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
typeset -gi _test_probes=0
PROMPT='> '
RPROMPT=''
ZSH

typeset -i probes=0
# check <step> <buffer>: the buffer is as expected, the user's REPLY is
# untouched, and nothing warned.
check() {
    send_keys $'\x19'
    wait_file probe "$(( ++probes )):${2}:user-value"
    drain_pty
    [[ "$pty_output" != *'created globally'* ]] \
        || fail "an undeclared global was created $1: ${(M)${(f)pty_output}:#*created globally*}"
}

start_shell
check 'while loading' ''
# The automatic popup: a gather, the cursor query and a render.
send_keys 'ls R'
wait_output 'the popup for the file' 'README.md'
check 'by the popup' 'ls R'
# Tab: the session, an applied edit and the borrowed insertion widget.
send_keys $'\t'
check 'by Tab' 'ls README.md '
send_keys $'\x15'
if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
    # Abbreviations are expanded by the daemon, over the socket.
    send_keys 'gs '
    check 'by Space expansion' 'print expanded '
    send_keys $'\x15'
    send_keys 'gs'
    check 'before Enter' 'gs'
    # Enter expands and runs the command, so the next probe is on a new line.
    rm -f "$HOME/ready"
    pty_output=''
    send_keys $'\r'
    wait_output 'the expanded command to run' $'\nexpanded'
    wait_file ready ready
    check 'by Enter expansion' ''
fi
# A command position and a second word, so each context helper has run. The
# title is the query, so it shows that this render has finished.
pty_output=''
send_keys 'echo a; l'
wait_output 'the popup at command position' ' l '
check 'at command position' 'echo a; l'
# A resize is handled in the signal handler, which asks the daemon for a
# frame. Without a daemon it draws nothing to wait for.
pty_output=''
stty rows 30 < "$(<"$HOME/tty")"
[[ "$ZACRS_TEST_DAEMON" == 0 ]] || wait_output 'the frame after the resize' $'\e[?2026l'
check 'by the resize' 'echo a; l'
send_keys $'\x15'
# Reloading meets a running daemon, so the handshake goes over the socket.
rm -f "$HOME/ready"
send_keys ' _test_load'$'\r'
wait_file ready ready
check 'by a reload' ''
print -r -- 'ok: the adapter creates no undeclared globals and leaves REPLY alone'
