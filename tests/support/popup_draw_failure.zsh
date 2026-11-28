cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
source "$ZACRS_PLUGIN"
# Keep candidate generation deterministic; rendering and ZLE are real.
# "l" shows 10 of 13 rows; "lb" shows one.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=($'lb\tcommand')
    local i
    for i in {01..12}; do
        _zacrs_captured+=("la$i"$'\tcommand')
    done
}
zle -N _zacrs_compsys
# Fail every frame read once the test asks for it, as a daemon that stalls
# mid-frame would.
sysread() {
    [[ -e "$HOME/fail" ]] && return 4
    builtin sysread "$@"
}
_test_ready() {
    print -r -- "$TTY" > "$HOME/tty"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
_test_probe() {
    print -r -- "$BUFFER:$_zacrs_popup_visible:$_zacrs_daemon_available" > "$HOME/probe"
}
zle -N _test_probe
bindkey '^Y' _test_probe
PROMPT='> '
RPROMPT=''
ZSH

# The cursor position reply puts the cursor on row 2, so the first popup
# takes 1-based rows 3 to 14: a frame around 10 rows.
typeset -r last_popup_row=$'\e[14;1H\e[2K'

start_shell
send_keys l
wait_output 'the first popup' '┌' ' 1–10 / 13 ' '┘'
# The next frame would be 3 rows. Its header arrives, then the read fails:
# the 12 rows on screen must still be cleared.
: > "$HOME/fail"
pty_output=''
send_keys b
wait_output 'the old popup rows to be cleared' "$last_popup_row"
: > "$HOME/probe"
send_keys $'\x19'
wait_file probe 'lb:0:0'
assert_no_popup 'after the failed read'

print -r -- "ok: a failed frame read clears the popup on screen"
