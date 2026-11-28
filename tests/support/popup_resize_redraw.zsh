cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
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
    print -r -- "$TTY" > "$HOME/tty"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
PROMPT='> '
RPROMPT=''
ZSH

start_shell
case "$ZACRS_TEST_CASE" in
    shrink)
        # The cursor is on row 20. The popup leaves room for max_visible = 10
        # rows below it, so it scrolls the screen by 8 rows and the cursor
        # ends on row 12.
        dsr_row=20
        send_keys ls
        wait_output 'the automatic popup' '┌' '┘' $'\e8\e[8A'
        ;;
    *)
        send_keys ls
        wait_output 'the automatic popup' '┌' '┘'
        ;;
esac

# On a resize, Zsh redraws the line and erases from its prompt to the bottom
# of the screen, the popup with it. The plugin then draws nothing: no popup,
# and no clears of the popup's old rows, which may now show other lines.
pty_output=''
case "$ZACRS_TEST_CASE" in
    grow|moved) stty rows 30 < "$(<"$HOME/tty")" ;;
    narrow) stty cols 80 < "$(<"$HOME/tty")" ;;
    shrink) stty rows 10 < "$(<"$HOME/tty")" ;;
esac
wait_output 'the line redrawn by Zsh' $'\e[J> ls'
# Give a redraw by the plugin time to arrive.
for attempt in {1..30}; do
    drain_pty
    sleep 0.01
done
[[ "$pty_output" != *'┌'* ]] || fail 'drew the popup in the resize trap'
[[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared rows in the resize trap'

# The next key draws the popup again where the terminal reports the cursor.
pty_output=''
case "$ZACRS_TEST_CASE" in
    grow|narrow)
        send_keys b
        wait_output 'the popup redrawn by the next key' $'\e[3;' '┌' '┘'
        ;;
    moved)
        # The taller terminal pulled 4 lines of scrollback in above the line:
        # the cursor is now on row 6, and rows 3 to 7 show other lines.
        dsr_row=6
        send_keys b
        wait_output 'the popup redrawn below the moved cursor' $'\e[7;' '┌' '┘'
        [[ "$pty_output" != *$'\e[3;'* ]] || fail 'drew on the rows the popup left'
        ;;
    shrink)
        # In 10 rows the cursor is on the last row, 10. The redraw scrolls by
        # 9 rows to leave room for max_visible = 7 rows: the cursor goes up
        # by 9.
        dsr_row=10
        send_keys b
        wait_output 'the end of the redraw' '┌' '┘' $'\e[?2026l'
        [[ "${pty_output##*'┘'}" == *$'\e8\e[9A'* ]] ||
            fail "the redraw moved the cursor to the wrong row: ${(qqq)${pty_output##*'┘'}}"
        ;;
esac

print -r -- "ok: a resize leaves the popup to the next redraw ($ZACRS_TEST_CASE)"
