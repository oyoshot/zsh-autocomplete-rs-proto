cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
if [[ "$ZACRS_TEST_CASE" == grows ]]; then
    stty rows 3 cols 100
else
    stty rows 24 cols 100
fi
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
if [[ "${ZACRS_TEST_DAEMON:-1}" == 0 ]]; then
    zmodload() {
        [[ "$1" == (zsh/net/socket|zsh/net/unix) ]] && return 1
        builtin zmodload "$@"
    }
fi
source "$ZACRS_PLUGIN"
# Keep candidate generation deterministic; rendering and ZLE are real.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    if [[ "$ZACRS_TEST_CASE" == tab-gather-silent && -e "$HOME/resize-on-gather" ]]; then
        rm -f "$HOME/resize-on-gather"
        stty rows 30 < "$TTY"
        sleep 0.05
    fi
    # Ten candidates fill a popup of max_visible = 10 rows.
    _zacrs_captured=($'ls\tcommand' $'lsblk\tcommand' $'lscpu\tcommand'
        $'lsattr\tcommand' $'lsfd\tcommand' $'lsipc\tcommand' $'lslocks\tcommand'
        $'lslogins\tcommand' $'lsmem\tcommand' $'lsns\tcommand')
}
zle -N _zacrs_compsys
ls() { :; }
_test_tab() {
    zle _zacrs_complete_popup
    print -r -- done > "$HOME/tab-done"
}
zle -N _test_tab
bindkey '^I' _test_tab
_test_ready() {
    print -r -- "$$" > "$HOME/pid"
    print -r -- "$TTY" > "$HOME/tty"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
# A key that redraws the line without editing it.
bindkey '^Y' redisplay
bindkey '^G' send-break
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
        # Too small for a popup: typing must draw nothing.
        send_keys ls
        settle
        assert_no_popup 'in a small terminal'
        # Growing the terminal runs no redraw hook, so no popup appears yet.
        pty_output=''
        stty rows 24 < "$(<"$HOME/tty")"
        wait_output 'the line redrawn by Zsh' $'\e[J> ls'
        settle
        assert_no_popup 'on resize alone'
        # The next key, even one that does not edit the line, sees the new size
        # and draws the popup.
        pty_output=''
        send_keys $'\x19'
        wait_output 'the popup drawn after growing' $'\e[3;' '┌' '┘'
        print -r -- 'ok: growing a small terminal draws the popup on the next key'
        exit 0
        ;;
    dismissed)
        # Dismiss the popup via Tab + Esc, then resize: a non-editing key must
        # not reopen the dismissed popup.
        send_keys ls
        wait_output 'the automatic popup' '┌' '┘'
        pty_output=''
        send_keys $'\t'
        wait_output 'the popup session' $'\e[7m'
        pty_output=''
        send_keys $'\e'
        wait_file tab-done done
        pty_output=''
        stty rows 30 < "$(<"$HOME/tty")"
        wait_output 'the line redrawn by Zsh' $'\e[J> ls'
        pty_output=''
        send_keys $'\x19'
        settle
        assert_no_popup 'after resizing a dismissed popup'
        print -r -- 'ok: resizing after dismissing a popup does not reopen it'
        exit 0
        ;;
    tab-gather-silent)
        # Resize during Tab candidate collection when the cursor query gets no
        # reply: Tab must not fall back to the pre-resize popup cursor row (2),
        # and must not clear the old popup rows (3..14).
        send_keys ls
        wait_output 'the automatic popup' '┌' '┘'
        : > "$HOME/resize-on-gather"
        dsr_silent=1
        pty_output=''
        send_keys $'\t'
        wait_output 'the popup session drawn after gather-time resize' $'\e[7m'
        [[ "$pty_output" != *$'\e[3;'* ]] || fail 'reused pre-resize cursor row or cleared old row 3'
        send_keys $'\e'
        wait_file tab-done done
        print -r -- 'ok: gather-time resize on Tab ignores stale popup cursor'
        exit 0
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
# of the screen, the popup with it. The plugin then draws nothing: no popup,
# and no clears of the popup's old rows, which may now show other lines.
pty_output=''
case "$ZACRS_TEST_CASE" in
    moved|tab|enter|break) stty rows 30 < "$(<"$HOME/tty")" ;;
    narrow) stty cols 80 < "$(<"$HOME/tty")" ;;
    shrink) stty rows 10 < "$(<"$HOME/tty")" ;;
esac
wait_output 'the line redrawn by Zsh' $'\e[J> ls'
settle
[[ "$pty_output" != *'┌'* ]] || fail 'drew the popup on resize'
[[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared rows on resize'

# The next key forgets the old popup without clearing its rows, and redraws
# where the terminal reports the cursor.
pty_output=''
case "$ZACRS_TEST_CASE" in
    narrow)
        send_keys $'\x19'
        wait_output 'the popup redrawn by the next key' $'\e[3;' '┌' '┘'
        ;;
    moved)
        # The taller terminal pulled 4 lines of scrollback in above the line:
        # the cursor is now on row 6, and rows 3 to 14 show other lines.
        dsr_row=6
        send_keys $'\x19'
        wait_output 'the popup redrawn below the moved cursor' $'\e[7;' '┌' '┘'
        [[ "$pty_output" != *$'\e[3;'* ]] || fail 'drew on the rows the popup left'
        ;;
    tab)
        # Tab opens a fresh session below the moved cursor without clearing
        # the old popup's rows.
        dsr_row=6
        send_keys $'\t'
        wait_output 'the popup session below the moved cursor' $'\e[7;' $'\e[7m'
        [[ "$pty_output" != *$'\e[3;'* ]] || fail 'touched the rows the popup left on Tab'
        [[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared old popup rows on Tab'
        send_keys $'\e'
        ;;
    enter)
        rm -f "$HOME/ready"
        send_keys $'\r'
        wait_file ready ready
        [[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared old popup rows on Enter'
        ;;
    break)
        rm -f "$HOME/ready"
        send_keys $'\x07'
        wait_file ready ready
        [[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared old popup rows on send-break'
        ;;
    shrink)
        # In 10 rows the cursor is on the last row, 10. The redraw shows
        # max_visible = 7 of the 10 candidates, 9 rows with the border, so
        # the cursor goes up by 9.
        dsr_row=10
        send_keys $'\x19'
        wait_output 'the end of the redraw' '┌' '┘' $'\e[?2026l'
        [[ "${pty_output##*'┘'}" == *$'\e8\e[9A'* ]] ||
            fail "the redraw moved the cursor to the wrong row: ${(qqq)${pty_output##*'┘'}}"
        ;;
esac

print -r -- "ok: a resize leaves the popup to the next key ($ZACRS_TEST_CASE)"
