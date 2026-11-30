cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
# A completer the test can hold: with "hold" present it reports that it is
# gathering and waits for "go", so keys can be made to arrive meanwhile.
_slow() {
    if [[ -e "$HOME/hold" ]]; then
        rm -f "$HOME/hold"
        print -r -- 1 > "$HOME/gathering"
        while [[ ! -e "$HOME/go" ]]; do sleep 0.01; done
    fi
    compadd abc abcd
}
slow() { : }
compdef _slow slow
source "$ZACRS_PLUGIN"
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
# Runs after the plugin's hook on every redraw: the text on either side of
# the cursor, the text before the cursor that the plugin last finished a
# pass for, and whether its popup is up. Then, that a pass was put off.
_test_seen() {
    print -r -- "$LBUFFER|$RBUFFER|$_zacrs_prev_lbuffer|$_zacrs_popup_visible" > "$HOME/seen"
    (( _zacrs_redraw_deferred )) && print -r -- 1 > "$HOME/deferred"
}
add-zle-hook-widget line-pre-redraw _test_seen
PROMPT='> '
RPROMPT=''
ZSH

start_shell

# clear_line: an empty line, with nothing left over from the case before.
clear_line() {
    send_keys $'\x15'
    wait_file seen '|||0'
    rm -f "$HOME/deferred" "$HOME/gathering" "$HOME/go"
}

# Each case completes at a word position of its own, "slow <n> ", so that the
# daemon has no candidates stored for it and the pass has to gather.
typeset -i position=0
typeset stem=''
next_position() {
    clear_line
    stem="slow $(( ++position )) "
}

# burst <keys> <typed of the word, before the cursor> <after the cursor>:
# the keys arrive while a pass for the bare position is gathering. The pass is
# put off, and whatever key ends the burst, the plugin then finishes a pass
# for the final text and its popup is up.
burst() {
    next_position
    : > "$HOME/hold"
    send_keys "$stem"
    wait_file gathering 1
    rm -f "$HOME/deferred"
    send_keys "$1"
    : > "$HOME/go"
    wait_file deferred 1
    wait_file seen "$stem$2|$3|$stem$2|1"
}

burst 'ab' 'ab' ''
burst $'ab\x7f' 'a' ''
burst $'ab\e[D' 'a' 'b'
burst $'ab c\x17' 'ab ' ''
# The line is as the gathering pass saw it, by a key that changes nothing and
# by keys that undo each other. That pass's result was dropped for the keys,
# so the popup has to come from a new pass.
burst $'\x06' '' ''
burst $'a\x7f' '' ''

# The popup is up and the shell is waiting. A key and the key that undoes it
# arrive together: the first puts its pass off because more is typed ahead,
# and the second brings the text back to what the popup was for.
next_position
send_keys "$stem"
wait_file seen "$stem||$stem|1"
rm -f "$HOME/deferred"
send_keys $'a\x7f'
wait_file deferred 1
wait_file seen "$stem||$stem|1"

print -r -- 'ok: a burst of keys ends with a pass for the final text, whatever its last key'
