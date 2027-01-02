cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
typeset -gi _test_gathers=0
_counted() {
    (( ++_test_gathers ))
    print -r -- "$_test_gathers" > "$HOME/gathers"
    compadd status stash stop sync alpha
}
counted() { : }
compdef _counted counted
source "$ZACRS_PLUGIN"
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_seen() {
    print -r -- "$LBUFFER|$_zacrs_prev_lbuffer|$_zacrs_popup_visible|$_zacrs_daemon_available" > "$HOME/seen"
}
add-zle-hook-widget line-pre-redraw _test_seen
PROMPT='> '
RPROMPT=''
ZSH

settle_seen() {
    wait_file seen "${1}|${1}|1|1"
    drain_pty
}

start_shell

send_keys 'counted '
settle_seen 'counted '
send_keys 's'
settle_seen 'counted s'
send_keys 't'
settle_seen 'counted st'
send_keys 'a'
settle_seen 'counted sta'

typeset -i gathers_before="$(<"$HOME/gathers")"
(( gathers_before >= 4 )) || fail "expected at least 4 gathers while typing forward, got $gathers_before"

pty_output=''
send_keys $'\x7f'
wait_plain 'popup after first Backspace' ' st ' 'stop' 'status' '└'
settle_seen 'counted st'

pty_output=''
send_keys $'\x7f'
wait_plain 'popup after second Backspace' ' s ' 'sync' 'stop' '└'
settle_seen 'counted s'

pty_output=''
send_keys $'\x7f'
wait_plain 'popup after third Backspace' 'alpha' 'sync' '└'
settle_seen 'counted '

typeset -i gathers_after="$(<"$HOME/gathers")"
(( gathers_after == gathers_before )) ||
    fail "Backspace re-ran the completer $(( gathers_after - gathers_before )) times"

print -r -- 'ok: Backspace reuses cached exact-prefix snapshots without re-gathering'
