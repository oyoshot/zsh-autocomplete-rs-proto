# .zshrc starts the proxy itself, as a user would have it. This script is the
# terminal.
cat > "$HOME/.zshrc" <<'ZSH'
print -r -- "$$" >> "$HOME/shells"
[[ -e "$HOME/first-level" ]] || print -r -- "$SHLVL" > "$HOME/first-level"
# Each shell leaves its exit status behind; the first is the one that waits.
zshexit() { print -r -- "$?" > "$HOME/status.$$" }
source "${ZACRS_PLUGIN:h}/zsh-autocomplete-rs.proxy.zsh"
# Without job control a command runs in the shell's own process group, and
# nothing else is ever in front inside the proxy.
[[ "$ZACRS_TEST_CASE" == herdr ]] || unsetopt MONITOR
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
# Inside herdr the proxy shows which program is in front inside it.
[[ "$ZACRS_TEST_CASE" == herdr ]] && export HERDR_ENV=1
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
    herdr)
        proxy="${$(<"$HOME/state")#*:}"
        # <pid>: sets reply to the group in front on its terminal and its own.
        groups_of() {
            local stat="$(<"/proc/$1/stat")"
            local -a fields=(${=${stat##*\) }})
            reply=($fields[6] $fields[3])
        }
        # Sets REPLY to what the proxy's children in front carry for herdr.
        hinted() {
            local -a reply kids
            groups_of $proxy
            local front=$reply[1] kid task
            for task in /proc/$proxy/task/*(N); do
                kids+=(${=${"$(<$task/children)"}})
            done
            REPLY=''
            for kid in $kids; do
                [[ -r /proc/$kid/environ ]] || continue
                groups_of $kid
                (( reply[2] == front )) || continue
                REPLY+="${${(0)"$(</proc/$kid/environ)"}[(r)HERDR_AGENT=*]} "
            done
        }
        # The proxy and the terminal's front are in <group>, for <what>.
        wait_groups() {
            local -a reply
            for attempt in {1..300}; do
                drain_pty
                groups_of $proxy
                [[ "$reply" == "$1 $1" ]] && return 0
                sleep 0.01
            done
            fail "$2: the proxy and the front are in $reply, not $1"
        }
        # With the shell in front inside, the shell that waits is in front
        # outside too, with the proxy in its group, as herdr expects of a pane
        # at its prompt.
        waiting=${${(f)"$(<"$HOME/shells")"}[1]}
        wait_groups $waiting 'at the start'
        print -r -- 'ok: with the shell in front, the proxy rests in the group of the shell that waits'
        local -a reply
        send_keys $'sleep 3\n'
        for attempt in {1..300}; do
            drain_pty
            hinted
            [[ "$REPLY" == *HERDR_AGENT=* ]] && break
            sleep 0.01
        done
        [[ "$REPLY" == 'HERDR_AGENT=sleep ' ]] || fail "nothing in front tells herdr about sleep: ${(qqq)REPLY}"
        groups_of $proxy
        (( reply[1] == reply[2] && reply[2] != waiting )) || fail 'the proxy is not in the new group in front'
        print -r -- 'ok: a stand-in in a new group in front tells herdr which program runs inside'
        pty_output=''
        wait_output 'the prompt after sleep' $'\e[J> '
        settle
        hinted
        [[ "$REPLY" != *HERDR_AGENT=* ]] || fail "the stand-in stayed after the program: $REPLY"
        wait_groups $waiting 'after the program'
        pty_output=''
        send_keys $'print still-here\n'
        wait_output 'the shell still answering' still-here
        print -r -- 'ok: the stand-in goes with the program and the proxy rests again'
        send_keys $'exit 3\n'
        wait_file "$waiting_status" 3
        print -r -- 'ok: the exit status still comes through'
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
