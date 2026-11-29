mkdir -p "$HOME/project"
: > "$HOME/project/README.md"

cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
cd "$HOME/project"
source "$ZACRS_PLUGIN"
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$(( ++_test_probes )):$BUFFER:$_zacrs_daemon_available" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
typeset -gi _test_probes=0
PROMPT='> '
RPROMPT=''
ZSH

typeset -i probes=0
# settle <buffer>: the redraw hook has finished with this buffer, on a daemon.
settle() {
    send_keys $'\x19'
    wait_file probe "$(( ++probes )):${1}:1"
    drain_pty
}
queries() {
    local rest="$pty_output"
    REPLY=0
    while [[ "$rest" == *$'\e[6n'* ]]; do
        rest="${rest#*$'\e[6n'}"
        (( ++REPLY ))
    done
}

start_shell
wait_file ready ready

send_keys ls
# The first probe may arrive as type-ahead, which defers the redraw hook. The
# second one runs only after the hook has seen the final buffer.
settle ls
settle ls
queries
typeset -i before=$REPLY

# A new word: the daemon has no set for it, so the adapter gathers and sends
# the result. The terminal is asked where the cursor is once for both requests.
send_keys ' '
wait_output 'the popup for the gathered files' 'README.md'
settle 'ls '
queries
(( REPLY == before + 1 )) ||
    fail "a key that gathered asked for the cursor position $(( REPLY - before )) times"

print -r -- 'ok: a key that gathers asks for the cursor position once'
