# The shell runs under `zsh-autocomplete-rs proxy`; this script is the
# terminal the proxy runs on.
cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
source "$ZACRS_PLUGIN"
# Keep candidate generation deterministic; rendering and ZLE are real.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=($'ls\tcommand' $'lsblk\tcommand' $'lscpu\tcommand')
}
zle -N _zacrs_compsys
_test_ready() {
    print -r -- "$_zacrs_proxy:$_zacrs_daemon_available:$LINES:$COLUMNS" > "$HOME/state"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
PROMPT='> '
RPROMPT=''
ZSH

# The terminal reports the cursor on row 3: the prompt is the third line.
dsr_row=3 dsr_col=1
zpty -b zacrs_popup 'stty rows 24 cols 100; tty > "$HOME/tty"; exec "$ZACRS_BIN" proxy -- zsh -di'
wait_file ready ready
[[ "$(<"$HOME/state")" == 1:1:24:100 ]] ||
    fail "the shell is not under the proxy, has no daemon or has another size: $(<"$HOME/state")"
[[ "$pty_output" == *$'\e[6n'* ]] || fail 'the proxy did not ask the terminal for its cursor at the start'

pty_output=''
send_keys ls
# The proxy knows where the cursor is: the popup is under row 3, and the
# terminal is not asked again.
wait_output 'the automatic popup' $'\e[4;' '┌' '┘'
settle
[[ "$pty_output" != *$'\e[6n'* ]] || fail 'asked the terminal for the cursor on a key'
[[ "$pty_output" != *59269672* ]] || fail "a report for the proxy reached the terminal"
print -r -- 'ok: the proxy shows the popup the adapter hands it'

# A resize: Zsh redraws its line and erases below it. The adapter is not
# called, and the popup comes back for the new size without a key.
pty_output=''
case "$ZACRS_TEST_CASE" in
    narrow)
        stty cols 80 < "$(<"$HOME/tty")"
        wait_output 'the popup back after the resize' $'\e[6n' $'\e[4;' '┌' '┘'
        ;;
    moved)
        # The taller terminal pulled 4 lines of scrollback in above the line.
        dsr_row=7
        stty rows 30 < "$(<"$HOME/tty")"
        wait_output 'the popup back below the moved line' $'\e[6n' $'\e[8;' '┌' '┘'
        [[ "${pty_output##*$'\e[6n'}" != *$'\e[4;'* ]] || fail 'drew on the rows the popup left'
        ;;
esac
[[ "$pty_output" != *59269672* ]] || fail "a report for the proxy reached the terminal"
print -r -- "ok: under the proxy the popup comes back after a resize without a key ($ZACRS_TEST_CASE)"

# Enter takes the popup away, and a resize does not bring it back.
send_keys $'\x15'
settle
pty_output=''
case "$ZACRS_TEST_CASE" in
    narrow) stty cols 90 < "$(<"$HOME/tty")" ;;
    moved) stty rows 24 < "$(<"$HOME/tty")" ;;
esac
wait_output 'the terminal asked again' $'\e[6n'
settle
assert_no_popup 'for an empty line after a resize'
print -r -- 'ok: under the proxy a resize shows nothing for a line without a popup'
