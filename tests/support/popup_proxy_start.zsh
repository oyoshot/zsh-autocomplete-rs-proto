# .zshrc starts the proxy itself, as a user would have it. This script is the
# terminal.
cat > "$HOME/.zshrc" <<'ZSH'
print -r -- "$$" >> "$HOME/shells"
[[ -e "$HOME/first-level" ]] || print -r -- "$SHLVL" > "$HOME/first-level"
# Each shell leaves its exit status behind; the first is the one that waits.
zshexit() { print -r -- "$?" > "$HOME/status.$$" }
source "${ZACRS_PLUGIN:h}/zsh-autocomplete-rs.proxy.zsh"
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
    print -r -- "$_zacrs_proxy:$PPID" > "$HOME/state"
    print -r -- "$SHLVL" > "$HOME/level"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
PROMPT='> '
RPROMPT=''
ZSH

dsr_row=3 dsr_col=1
zpty -b zacrs_popup 'stty rows 24 cols 100; exec zsh -di'
wait_file ready ready
[[ "$(<"$HOME/state")" == 1:* ]] || fail "the shell is not under the proxy: $(<"$HOME/state")"
(( ${#${(f)"$(<"$HOME/shells")"}} == 2 )) || fail "expected the shell that waits and the one under the proxy"
waiting_status="status.${${(f)"$(<"$HOME/shells")"}[1]}"
# The shell the user sees is no deeper than one started without the proxy.
[[ "$(<"$HOME/level")" == "$(<"$HOME/first-level")" ]] ||
    fail "SHLVL is $(<"$HOME/level") under the proxy, $(<"$HOME/first-level") in the shell that waits"
print -r -- 'ok: sourcing the file from .zshrc puts the shell under the proxy'

case "$ZACRS_TEST_CASE" in
    exit)
        # The exit status of the shell under the proxy is the session's,
        # also one that looks like a signal.
        send_keys $'exit 130\n'
        wait_file "$waiting_status" 130
        [[ "$pty_output" != *'ended early'* ]] || fail 'took an exit for the proxy dying'
        (( ${#${(f)"$(<"$HOME/shells")"}} == 2 )) || fail 'the waiting shell went on after an exit'
        print -r -- 'ok: the shell that waits exits with the status of the one under the proxy'
        ;;
    killed)
        # The proxy dies. The shell that waited is still there, says so, and
        # goes on as a shell without the proxy: it draws the popup itself.
        rm -f "$HOME/ready"
        kill -KILL "${$(<"$HOME/state")#*:}"
        wait_output 'the note that the proxy ended' 'the proxy ended early'
        wait_file ready ready
        [[ "$(<"$HOME/state")" == 0:* ]] || fail "still in proxy mode: $(<"$HOME/state")"
        pty_output=''
        send_keys ls
        wait_output 'the popup drawn by the adapter itself' $'\e[6n' '┌' '┘'
        send_keys $'\x15exit 5\n'
        wait_file "$waiting_status" 5
        print -r -- 'ok: a proxy that dies leaves a working shell behind'
        ;;
esac
