cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
source "$ZACRS_PLUGIN"
# Keep candidate generation deterministic; rendering and ZLE are real.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    # Ten candidates fill a popup of max_visible = 10 rows.
    _zacrs_captured=($'ls\tcommand' $'lsblk\tcommand' $'lscpu\tcommand'
        $'lsattr\tcommand' $'lsfd\tcommand' $'lsipc\tcommand' $'lslocks\tcommand'
        $'lslogins\tcommand' $'lsmem\tcommand' $'lsns\tcommand')
}
zle -N _zacrs_compsys
_test_ready() {
    print -r -- "$$" > "$HOME/pid"
    print -r -- "$TTY" > "$HOME/tty"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
# A key that redraws the line without editing it.
bindkey '^Y' redisplay
PROMPT='> '
RPROMPT=''
ZSH

start_shell
case "$ZACRS_TEST_CASE" in
    shrink)
        # The cursor is on row 20. The popup shows max_visible = 10 rows
        # below it, so it scrolls the screen by 8 rows and the cursor ends on
        # row 12.
        dsr_row=20
        send_keys ls
        wait_output 'the automatic popup' '┌' '┘' $'\e8\e[8A'
        ;;
    grows)
        # Too small for a popup: the line is typed and nothing is drawn.
        stty rows 3 < "$(<"$HOME/tty")"
        wait_output 'the line redrawn by Zsh in the small terminal' $'\e[J> '
        pty_output=''
        send_keys ls
        wait_output 'the typed line' 'ls'
        settle
        assert_no_popup 'in a terminal too small for one'
        ;;
    *)
        send_keys ls
        wait_output 'the automatic popup' '┌' '┘'
        ;;
esac

if [[ "$ZACRS_TEST_CASE" == unchanged ]]; then
    # A SIGWINCH without a new size (a multiplexer attaching, for one) makes
    # Zsh redraw nothing, so the popup stays on screen, and the plugin still
    # knows its rows: the next frame clears the ones it no longer covers.
    # The signal arrives while the next frame waits for the cursor position,
    # after the edit has made the popup's recorded line stale.
    pty_output=''
    dsr_winch="$(<"$HOME/pid")"
    send_keys b
    wait_output 'the old popup rows cleared by the next frame' $'\e[14;1H\e[2K' '┌'
    [[ "$pty_output" != *$'\e[J'* ]] || fail 'Zsh redrew the line without a resize'
    [[ -z "$dsr_winch" ]] || fail 'sent no SIGWINCH'
    print -r -- 'ok: a SIGWINCH without a resize keeps the popup'
    exit 0
fi

# On a resize, Zsh redraws the line and erases from its prompt to the bottom
# of the screen, the popup with it. The plugin then asks again, with no key
# pressed, and draws the popup where the terminal now reports the cursor. It
# clears none of the popup's old rows, which may now show other lines.
pty_output=''
case "$ZACRS_TEST_CASE" in
    moved)
        # The taller terminal pulls 4 lines of scrollback in above the line:
        # the cursor is then on row 6, and rows 3 to 14 show other lines.
        dsr_row=6
        stty rows 30 < "$(<"$HOME/tty")"
        ;;
    narrow) stty cols 80 < "$(<"$HOME/tty")" ;;
    shrink)
        # In 10 rows the cursor is on the last row, 10.
        dsr_row=10
        stty rows 10 < "$(<"$HOME/tty")"
        ;;
    grows) stty rows 24 < "$(<"$HOME/tty")" ;;
esac
wait_output 'the line redrawn by Zsh' $'\e[J> ls'
wait_output 'the end of the popup drawn after the resize' '┌' '┘' $'\e[?2026l'
typeset after_redraw="${pty_output##*$'\e[J> ls'}"
[[ "$after_redraw" == *'┌'*'┘'* ]] || fail 'drew the popup before Zsh redrew the line'
[[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared rows the popup had left'
case "$ZACRS_TEST_CASE" in
    narrow|grows)
        [[ "$after_redraw" == *$'\e[3;'*'┌'* ]] || fail 'drew the popup away from the line'
        ;;
    moved)
        [[ "$after_redraw" == *$'\e[7;'*'┌'* ]] || fail 'drew the popup away from the moved cursor'
        [[ "$after_redraw" != *$'\e[3;'* ]] || fail 'drew on the rows the popup left'
        ;;
    shrink)
        # The redraw shows max_visible = 7 of the 10 candidates, 9 rows with
        # the border, so the cursor goes up by 9.
        [[ "${pty_output##*'┘'}" == *$'\e8\e[9A'* ]] ||
            fail "the redraw moved the cursor to the wrong row: ${(qqq)${pty_output##*'┘'}}"
        ;;
esac

# A key that does not edit the line then finds nothing to do.
pty_output=''
send_keys $'\x19'
settle
[[ "$pty_output" != *'┌'* ]] || fail 'drew the popup a second time for the same line'

print -r -- "ok: a resize draws the popup again with no key pressed ($ZACRS_TEST_CASE)"
