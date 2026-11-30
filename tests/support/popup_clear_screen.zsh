cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    zmodload() {
        [[ "$1" == (zsh/net/socket|zsh/net/unix) ]] && return 1
        builtin zmodload "$@"
    }
fi
source "$ZACRS_PLUGIN"
# Keep candidate generation deterministic; rendering and ZLE are real.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=($'ls\tcommand' $'lsblk\tcommand' $'lscpu\tcommand')
}
zle -N _zacrs_compsys
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$BUFFER|$_zacrs_popup_visible" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
bindkey '^O' .clear-screen
# A widget of the same name that clears nothing and empties the line.
_test_fake_clear() { BUFFER=''; }
_test_replace_clear() { zle -N clear-screen _test_fake_clear; }
zle -N _test_replace_clear
bindkey '^T' _test_replace_clear
PROMPT='> '
RPROMPT=''
ZSH

probe() {
    : > "$HOME/probe"
    send_keys $'\x19'
    wait_file probe "$1"
}

# The whole popup has to come after the clear: one drawn before it is erased
# with the rest of the screen.
# wait_popup_after_clear <clears>: after that many clears, the last of them
# is followed by a popup.
wait_popup_after_clear() {
    local attempt clear=$'\e[2J'
    local -a parts
    for attempt in {1..300}; do
        drain_pty
        # The output between the clears, so one part more than there are.
        parts=( "${(@ps:$clear:)pty_output}" )
        (( ${#parts} > $1 )) && [[ "${parts[-1]}" == *'┌'*'cpu'*'└'* ]] && return 0
        sleep 0.01
    done
    fail "waiting for a popup after $1 clear(s): saw $(( ${#parts} - 1 ))"
}

start_shell
send_keys 'ls'
wait_output 'the popup before the screen is cleared' '┌' 'cpu' '└'
probe 'ls|1'

# Clearing the screen erases the popup and changes nothing the plugin
# compares. The popup comes back all the same, for the widget and for the
# builtin under its own name.
typeset key
for key in $'\x0c' $'\x0f'; do
    pty_output=''
    send_keys "$key"
    wait_popup_after_clear 1
    probe 'ls|1'
done

# Two clears typed ahead: the first pass is put off, and the one that runs
# is for a line the plugin takes for changed.
pty_output=''
send_keys $'\x0c\x0c'
wait_popup_after_clear 2
probe 'ls|1'

# The line and the clear typed ahead together, with no popup up before.
send_keys $'\x15'
probe '|0'
pty_output=''
send_keys $'ls\x0c'
wait_popup_after_clear 1
probe 'ls|1'

# A widget named clear-screen that clears nothing: the popup's rows are still
# on the screen and have to be erased, not just forgotten.
send_keys $'\x14'
pty_output=''
send_keys $'\x0c'
probe '|0'
[[ "$pty_output" == *$'\e[2K'* ]] || fail 'left the popup rows of a line that was emptied'
[[ "$pty_output" != *$'\e[2J'* ]] || fail 'the stand-in widget cleared the screen after all'

print -r -- 'ok: the popup is drawn again after the screen is cleared'
