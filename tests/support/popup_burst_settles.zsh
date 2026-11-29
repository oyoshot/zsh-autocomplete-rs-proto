cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
# Slow enough that keys sent together arrive while it runs.
_slow() { sleep 0.2; compadd abc abd; }
slow() { : }
compdef _slow slow
source "$ZACRS_PLUGIN"
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
# Runs after the plugin's hook on every redraw: the line, the cursor, the
# text before the cursor that the plugin last finished a pass for, and
# whether its popup is up. Also notes that a pass was put off.
_test_seen() {
    (( _zacrs_redraw_deferred )) && : > "$HOME/deferred"
    print -r -- "$BUFFER|$CURSOR|$_zacrs_prev_lbuffer|$_zacrs_popup_visible" > "$HOME/seen"
}
add-zle-hook-widget line-pre-redraw _test_seen
PROMPT='> '
RPROMPT=''
ZSH

start_shell

# burst <keys> <line> <cursor> <popup>: keys typed while a pass is gathering.
# The pass is put off, and whatever key ends the burst, the plugin then
# finishes a pass for the text before the cursor and shows its popup.
burst() {
    local attempt
    send_keys $'\x15'
    wait_file seen '|0||0'
    rm -f "$HOME/deferred"
    send_keys 'slow '
    # Answer the cursor position query first, so that the burst lands in the
    # gather that follows it and not in the wait for that reply.
    for attempt in {1..8}; do
        drain_pty
        sleep 0.01
    done
    send_keys "$1"
    for attempt in {1..300}; do
        drain_pty
        [[ -e "$HOME/deferred" ]] && break
        sleep 0.01
    done
    [[ -e "$HOME/deferred" ]] || fail "no pass was put off for ${(qqq)1}"
    wait_file seen "$2|$3|${2[1,$3]}|$4"
    drain_pty
}

burst 'ab' 'slow ab' 7 1
burst $'ab\x7f' 'slow a' 6 1
burst $'ab\e[D' 'slow ab' 6 1
# Back where the first pass started: its result was dropped for the keys
# that followed, so the popup has to come from a new pass.
burst $'a\x7f' 'slow ' 5 1
burst $'ab c\x17' 'slow ab ' 8 1
# Nothing before the cursor: there is nothing to complete, and no popup.
burst $'ab\x01' 'slow ab' 0 0

# The popup is up and the shell is waiting. A key and the key that undoes it
# arrive together: the first clears the popup because more is typed ahead,
# and the second brings the text back to what the popup was for.
send_keys $'\x15'
wait_file seen '|0||0'
send_keys 'slow '
wait_file seen 'slow |5|slow |1'
rm -f "$HOME/deferred"
send_keys $'a\x7f'
# The marker reads the same before the keys are handled, so first see that
# the pass for the first key was put off.
for attempt in {1..300}; do
    drain_pty
    [[ -e "$HOME/deferred" ]] && break
    sleep 0.01
done
[[ -e "$HOME/deferred" ]] || fail 'the key and its undo did not arrive together'
wait_file seen 'slow |5|slow |1'

print -r -- 'ok: a burst of keys ends with a pass for the final text, whatever its last key'
