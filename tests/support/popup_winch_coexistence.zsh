cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
typeset -gi _test_winch_count=0
_test_record_winch() {
    (( ++_test_winch_count ))
    print -r -- "${_test_winch_count}:${LINES}:${COLUMNS}" > "$HOME/winch"
}
case "$ZACRS_TEST_ORDER" in
    before-fn)
        TRAPWINCH() { _test_record_winch; }
        ;;
    before-trap)
        trap '_test_record_winch' WINCH
        ;;
esac
source "$ZACRS_PLUGIN"
# Reloading must also leave any user WINCH handler untouched.
if [[ "$ZACRS_TEST_ORDER" == before-* ]]; then
    source "$ZACRS_PLUGIN"
fi
if [[ "$ZACRS_TEST_ORDER" == after-* ]]; then
    if (( ${+functions[TRAPWINCH]} )) || [[ "$(trap)" == *WINCH* ]]; then
        print -r -- unexpected-winch > "$HOME/winch-leaked"
    fi
fi
case "$ZACRS_TEST_ORDER" in
    after-fn)
        TRAPWINCH() { _test_record_winch; }
        ;;
    after-trap)
        trap '_test_record_winch' WINCH
        ;;
esac
# Keep candidate generation deterministic; rendering and ZLE are real.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=($'ls\tcommand' $'lsblk\tcommand' $'lscpu\tcommand'
        $'lsattr\tcommand' $'lsfd\tcommand' $'lsipc\tcommand' $'lslocks\tcommand'
        $'lslogins\tcommand' $'lsmem\tcommand' $'lsns\tcommand')
}
zle -N _zacrs_compsys
_test_ready() {
    _test_winch_count=0
    rm -f "$HOME/winch"
    print -r -- "$TTY" > "$HOME/tty"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
bindkey '^Y' redisplay
PROMPT='> '
RPROMPT=''
ZSH

start_shell
[[ ! -e "$HOME/winch-leaked" ]] || fail 'adapter installed or kept a WINCH handler'
send_keys ls
wait_output 'the automatic popup' '┌' '┘'

# Resize the terminal: any user/plugin WINCH handler runs, Zsh redraws the
# line, and the adapter neither draws nor clears old rows.
pty_output=''
stty rows 30 < "$(<"$HOME/tty")"
wait_file winch '1:30:100'
wait_output 'the line redrawn by Zsh' $'\e[J> ls'
settle
[[ "$pty_output" != *'┌'* ]] || fail 'drew the popup on resize'
[[ "$pty_output" != *$';1H\e[2K'* ]] || fail 'cleared rows on resize'

# The next key sees the new size, forgets the old popup without clearing its
# rows, and redraws below the moved cursor.
pty_output=''
dsr_row=6
send_keys $'\x19'
wait_output 'the popup redrawn below the moved cursor' $'\e[7;' '┌' '┘'
[[ "$pty_output" != *$'\e[3;'* ]] || fail 'touched the rows the popup left'

print -r -- "ok: WINCH handler coexists with the adapter ($ZACRS_TEST_ORDER)"
