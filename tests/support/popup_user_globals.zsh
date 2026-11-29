mkdir -p "$HOME/project"
: > "$HOME/project/README.md"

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
# Helpers return through REPLY, and zsocket writes it. Read-only, any write
# that is not to a function's own local is an error on the edit line.
typeset -gr REPLY=user-value
# Plugin managers source from inside a function, where an undeclared
# assignment at the top of a file warns as well.
_test_load() { source "$ZACRS_PLUGIN"; }
_test_load
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$(( ++_test_probes )):$BUFFER" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
typeset -gi _test_probes=0
PROMPT='> '
RPROMPT=''
ZSH

check_warnings() {
    drain_pty
    [[ "$pty_output" != *'created globally'* ]] \
        || fail "an undeclared global was created $1: ${(M)${(f)pty_output}:#*created globally*}"
    [[ "$pty_output" != *'read-only variable'* ]] \
        || fail "the user's REPLY was written $1: ${(M)${(f)pty_output}:#*read-only variable*}"
}

start_shell
check_warnings 'while loading'
# The automatic popup: a gather, the cursor query and a render.
send_keys 'ls R'
wait_output 'the popup for the file' 'README.md'
# Tab: the session, an applied edit and the borrowed insertion widget.
send_keys $'\t'
send_keys $'\x19'
wait_file probe '1:ls README.md '
check_warnings 'by the popup and Tab'
# A command position and a second word, so each context helper has run. The
# title is the query, so it shows that this render has finished.
pty_output=''
send_keys $'\x15'
send_keys 'echo a; l'
wait_output 'the popup at command position' ' l '
send_keys $'\x19'
wait_file probe '2:echo a; l'
check_warnings 'at command position'
print -r -- 'ok: the adapter creates no undeclared globals and leaves REPLY alone'
