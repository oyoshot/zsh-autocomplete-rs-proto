# The workaround for herdr, src/proxy/herdr.rs: inside herdr the proxy shows
# which program is in front inside it. .zshrc starts the proxy, as a user's
# would, and keeps job control on: without it a command runs in the shell's
# own process group, and nothing else is ever in front. This script is the
# terminal.
cat > "$HOME/.zshrc" <<'ZSH'
print -r -- "$$" >> "$HOME/shells"
# Each shell leaves its exit status behind; the first is the one that waits.
zshexit() { print -r -- "$?" > "$HOME/status.$$" }
source "${ZACRS_PLUGIN:h}/zsh-autocomplete-rs.proxy.zsh"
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
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
PROMPT='> '
RPROMPT=''
ZSH

dsr_row=3 dsr_col=1
export HERDR_ENV=1
zpty -b zacrs_popup 'stty rows 24 cols 100; exec zsh -di'
wait_file ready ready
[[ "$(<"$HOME/state")" == 1:* ]] || fail "the shell is not under the proxy: $(<"$HOME/state")"
proxy="${$(<"$HOME/state")#*:}"
shells=("${(@f)$(<"$HOME/shells")}")
waiting=$shells[1] inner=$shells[2]

# <pid>: sets reply to the group in front on its terminal and its own. Fails
# for a process that has gone.
groups_of() {
    local stat
    { stat="$(<"/proc/$1/stat")" } 2>/dev/null || return 1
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
    local environ
    for kid in $kids; do
        # A child may be on its way out, and its files under /proc no longer
        # readable, between one look and the next.
        groups_of $kid || continue
        (( reply[2] == front )) || continue
        { environ=$(</proc/$kid/environ) } 2>/dev/null || continue
        REPLY+="${${(0)environ}[(r)HERDR_AGENT=*]} "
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

# Waits until what the proxy's children in front carry for herdr is `$1`,
# for `$2`. The proxy looks once a second.
wait_hinted() {
    for attempt in {1..400}; do
        drain_pty
        hinted
        [[ "$REPLY" == "$1" ]] && return 0
        sleep 0.01
    done
    fail "$2: what is in front tells herdr ${(qqq)REPLY}, not ${(qqq)1}"
}

# With the shell in front inside, the shell that waits is in front outside
# too, with the proxy in its group, as herdr expects of a pane at its prompt.
wait_groups $waiting 'at the start'
print -r -- 'ok: with the shell in front, the proxy rests in the group of the shell that waits'

local -a reply
send_keys $'sleep 30\n'
wait_hinted 'HERDR_AGENT=sleep ' 'sleep in front'
groups_of $proxy
(( reply[1] == reply[2] && reply[2] != waiting )) || fail 'the proxy is not in the new group in front'
print -r -- 'ok: a stand-in in a new group in front tells herdr which program runs inside'

# Stopped, the job leaves the front, and so does its stand-in. Brought back,
# it is shown again.
send_keys $'\x1a'
wait_output 'the job stopped' suspended
wait_hinted '' 'with the job stopped'
wait_groups $waiting 'with the job stopped'
send_keys $'fg\n'
wait_hinted 'HERDR_AGENT=sleep ' 'the job brought back'
print -r -- 'ok: a job brought back with fg is shown again'

# The program ends: the group in front on the inner terminal goes.
pty_output=''
groups_of $inner
kill -TERM -- -$reply[1]
wait_output 'the prompt after sleep' $'\e[J> '
wait_hinted '' 'after the program'
wait_groups $waiting 'after the program'
pty_output=''
send_keys $'print still-here\n'
wait_output 'the shell still answering' still-here
print -r -- 'ok: the stand-in goes with the program and the proxy rests again'

send_keys $'exit 3\n'
wait_file "status.$waiting" 3
print -r -- 'ok: the exit status still comes through'
