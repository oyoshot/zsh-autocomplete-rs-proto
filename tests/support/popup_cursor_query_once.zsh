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
# Runs after the plugin's hook on every redraw and reports the buffer that
# hook has finished with. A probe key would itself be type-ahead and make the
# plugin defer.
_test_seen() { print -r -- "$BUFFER:$_zacrs_prev_lbuffer:$_zacrs_daemon_available" > "$HOME/seen"; }
add-zle-hook-widget line-pre-redraw _test_seen
_test_stderr() { print -u2 -r -- '__ZACRS_STDERR_ALIVE__'; }
zle -N _test_stderr
bindkey '^Y' _test_stderr
PROMPT='> '
RPROMPT=''
ZSH

# settle <buffer>: the redraw hook has finished with this buffer, on a daemon.
settle() {
    wait_file seen "${1}:${1}:1"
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

pty_output=''
send_keys $'\x19'
wait_output 'shell stderr to remain intact after cursor queries' '__ZACRS_STDERR_ALIVE__'

print -r -- 'ok: a key that gathers asks for the cursor position once and keeps stderr intact'
