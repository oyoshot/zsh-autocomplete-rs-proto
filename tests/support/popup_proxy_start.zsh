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
    print -r -- "${${:-/proc/$$/exe}:A}:${options[login]}" > "$HOME/shell"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
PROMPT='> '
RPROMPT=''
ZSH

dsr_row=3 dsr_col=1
# The proxy ends early, by the signal `$1`. The shell that waited is still
# there, says so, and goes on as a shell without the proxy: it draws the popup
# itself, and the terminal is in the modes it had.
proxy_ends_early() {
    rm -f "$HOME/ready"
    kill -$1 "${$(<"$HOME/state")#*:}"
    wait_output 'the note that the proxy ended' 'the proxy ended early'
    wait_file ready ready
    [[ "$(<"$HOME/state")" == 0:* ]] || fail "still in proxy mode: $(<"$HOME/state")"
    pty_output=''
    send_keys ls
    wait_output 'the popup drawn by the adapter itself' $'\e[6n' '┌' '┘'
    pty_output=''
    send_keys $'\x15stty -a; print modes-$(( 6 * 7 ))\n'
    wait_output 'the terminal modes' modes-42
    [[ "$pty_output" != *-isig* && "$pty_output" != *-icanon* && "$pty_output" != *-echo[[:space:]]* ]] ||
        fail "the terminal is left in the proxy's modes: $pty_output"
    send_keys $'exit 5\n'
    wait_file "$waiting_status" 5
    print -r -- "ok: a proxy that ends by SIG$1 leaves a working shell behind"
}

case "$ZACRS_TEST_CASE" in
    command)
        # A shell given a command runs it, and nothing else.
        zpty -b zacrs_popup 'stty rows 24 cols 100; exec zsh -dic "print -r -- ran-\$(( 6 * 7 ))"'
        wait_output 'the command' ran-42
        settle
        shells=("${(@f)$(<"$HOME/shells")}")
        (( ${#shells} == 1 )) || fail "a proxy started for a shell given a command: $shells"
        print -r -- 'ok: zsh -ic runs its command without the proxy'
        return 0
        ;;
    login)
        # Another zsh than the first in PATH, as a login shell.
        cp "${commands[zsh]:A}" "$HOME/other-zsh"
        zpty -b zacrs_popup 'stty rows 24 cols 100; exec "$HOME/other-zsh" -dil'
        ;;
    *)
        zpty -b zacrs_popup 'stty rows 24 cols 100; exec zsh -di'
        ;;
esac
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
    login)
        # The shell the user sees is the zsh that was started, and a login
        # shell like it. Where there is no /proc, which zsh is not known.
        shell="$(<"$HOME/shell")"
        [[ "$shell" == *:on ]] || fail "the shell under the proxy is not a login shell: $shell"
        [[ ! -e /proc/self/exe || "$shell" == "$HOME/other-zsh:on" ]] ||
            fail "the shell under the proxy is another zsh: $shell"
        send_keys $'exit 7\n'
        wait_file "$waiting_status" 7
        print -r -- 'ok: a login shell has the same zsh under the proxy, as a login shell'
        ;;
    killed) proxy_ends_early KILL ;;
    stopped) proxy_ends_early TERM ;;
esac
