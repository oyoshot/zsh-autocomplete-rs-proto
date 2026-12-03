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

# The daemon is started here, not by the adapter, for its process id: the
# adapter uses one that is already running.
"$ZACRS_BIN" daemon start >/dev/null 2>&1 &!
typeset -i daemon=$! attempt
for attempt in {1..300}; do
    [[ -S "$XDG_RUNTIME_DIR/zacrs.sock" ]] && break
    sleep 0.01
done
[[ -S "$XDG_RUNTIME_DIR/zacrs.sock" ]] || fail 'the daemon did not start'

# The terminal reports the cursor on row 3: the prompt is the third line.
dsr_row=3 dsr_col=1
zpty -b zacrs_popup 'stty rows 24 cols 100; tty > "$HOME/tty"; exec env ZACRS_PROXY_LOG="$HOME/proxy.log" "$ZACRS_BIN" proxy -- zsh -di'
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
# The frame the adapter handed is the one shown: the proxy has not asked the
# daemon for another.
[[ "$(<"$HOME/proxy.log")" != *'asked the engine again'* ]] ||
    fail 'the proxy asked the daemon again for a popup the adapter had handed it'
print -r -- 'ok: the proxy shows the popup the adapter hands it'

wait_log() {
    local attempt
    for attempt in {1..300}; do
        drain_pty
        [[ "$(<"$HOME/proxy.log")" == *"$1"* ]] && return 0
        sleep 0.01
    done
    fail "waiting for the proxy to log ${(qqq)1}"
}

# A resize with the popup up. The terminal may have moved the popup anywhere
# before the proxy heard of it, so the proxy draws the screen again from what
# it knows the shell drew. Zsh redraws its line; the adapter is not called,
# and the popup comes back for the new size without a key.
pty_output=''
case "$ZACRS_TEST_CASE" in
    narrow) stty cols 80 < "$(<"$HOME/tty")" ;;
    moved) stty rows 30 < "$(<"$HOME/tty")" ;;
    silent)
        # The daemon is busy and does not answer when first asked; it is
        # asked once more a while later.
        trap 'kill -CONT $daemon 2>/dev/null || :; cleanup' EXIT
        kill -STOP $daemon
        stty cols 80 < "$(<"$HOME/tty")"
        wait_log 'the engine did not answer'
        kill -CONT $daemon
        ;;
esac
wait_output 'the screen drawn again and the popup back' $'\e[2J' $'\e[4;' '┌' '┘'
settle
# The popup is under the line, and stays: the last thing drawn on row 4 is
# its top, and nothing clears the screen after it.
setopt extended_glob
row4="${pty_output##*$'\e[4;'}"
[[ "$row4" == <->H($'\e['[0-9\;]#[mK])#┌* ]] ||
    fail "the last thing drawn on row 4 is not the popup's top: ${(q+)row4[1,80]}"
[[ "${pty_output##*┌}" != *$'\e['(|[0-2])J* ]] || fail 'the screen was cleared after the popup'
[[ "$pty_output" != *$'\e[6n'* ]] || fail 'asked the terminal about a screen the proxy had just drawn'
[[ "$pty_output" != *59269672* ]] || fail "a report for the proxy reached the terminal"
[[ "$(<"$HOME/proxy.log")" == *'asked the engine again'* ]] || fail 'the popup did not come from the daemon'
if [[ "$ZACRS_TEST_CASE" == silent ]]; then
    # The popup drawn is the frame the daemon gave when asked once more, for
    # the place it did not answer for.
    typeset -a log_lines=("${(@f)$(<"$HOME/proxy.log")}") asked_before asked_after
    integer unanswered=${log_lines[(i)the engine did not answer: *]} n
    integer drawn=${log_lines[(I)the engine answered: size=*-> drawn]}
    for (( n = 1; n <= $#log_lines; n++ )); do
        [[ "${log_lines[n]}" == 'asked the engine again for '* ]] || continue
        # The cursor and the size the request went for.
        if (( n < unanswered )); then
            asked_before+=("${${log_lines[n]#asked the engine again for }%%: size=*}")
        else
            asked_after+=("${${log_lines[n]#asked the engine again for }%%: size=*}")
        fi
    done
    (( unanswered <= $#log_lines && drawn > unanswered && $#asked_before && $#asked_after == 1 )) &&
        [[ "${asked_after[1]}" == "${asked_before[-1]}" ]] ||
        fail "the popup did not come from asking once more: ${(F)log_lines}"
fi
print -r -- "ok: under the proxy the popup comes back after a resize without a key ($ZACRS_TEST_CASE)"
# What follows is the same whether the daemon answered at once.
[[ "$ZACRS_TEST_CASE" != silent ]] || exit 0

# With the line emptied the popup goes, and a resize does not bring it back.
send_keys $'\x15'
settle
# Long enough after the popup went for the terminal to have had the size the
# proxy knows: the screen is not drawn again, only the cursor asked for.
sleep 0.2
pty_output=''
case "$ZACRS_TEST_CASE" in
    narrow) stty cols 90 < "$(<"$HOME/tty")" ;;
    moved) stty rows 24 < "$(<"$HOME/tty")" ;;
esac
wait_output 'the terminal asked again' $'\e[6n'
settle
assert_no_popup 'for an empty line after a resize'
print -r -- 'ok: under the proxy a resize shows nothing for a line without a popup'
