cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    zmodload() {
        [[ "$1" == (zsh/net/socket|zsh/net/unix) ]] && return 1
        builtin zmodload "$@"
    }
fi
# A completer that is still being loaded: nothing on its first run after a
# reset, candidates from the second on.
typeset -gi _test_runs=0
_lazy() { (( ++_test_runs > 1 )) && compadd alpha beta; }
lazy() { : }
compdef _lazy lazy
# A completer with nothing to offer, and a stand-in for native completion
# that reports how often the completer had run when Tab gave up.
typeset -gi _test_none_runs=0
_none() { (( ++_test_none_runs )); return 1; }
none() { : }
compdef _none none
_test_native() { print -r -- "$_test_none_runs" > "$HOME/gave-up"; }
zle -N expand-or-complete _test_native
source "$ZACRS_PLUGIN"
# Only the collection routine is under test; keep the automatic popup out.
_zacrs_line_pre_redraw() { return 0; }
_test_collect() {
    local prefix='' prefix_len=0 candidates_str=''
    local -a found
    BUFFER="$1"; CURSOR=${#BUFFER}
    _zacrs_chain_retry=${2:-0}
    _test_runs=0
    _zacrs_collect_candidates
    found=( ${${(f)candidates_str}%%$'\t'*} )
    print -r -- "$3:$_test_runs:${(j:,:)found}:$_zacrs_chain_retry" >> "$HOME/collected"
}
_test_cases() {
    _test_collect 'lazy ' 0 empty-word
    _test_collect 'lazy a' 0 typed-word
    _test_collect 'lazy a' 1 after-chain
    BUFFER=''
    _test_runs=0
    print -r -- done > "$HOME/done"
}
zle -N _test_cases
bindkey '^Y' _test_cases
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
PROMPT='> '
RPROMPT=''
ZSH

start_shell
send_keys $'\x19'
wait_file done done

# label:native runs:candidates:retry flag afterwards
expected='empty-word:2:alpha,beta:0
typed-word:1::0
after-chain:2:alpha:0'
[[ "$(<"$HOME/collected")" == "$expected" ]] ||
    fail "collection ran native completion differently: ${(qqq)$(<"$HOME/collected")}"

# A Tab that finds nothing collects once, with a daemon or without, and
# hands the key to native completion. Without a daemon it used to collect a
# second time before giving up.
# The open quote keeps the word from being a file query, which would end
# the collection another way.
send_keys "none 'zz"
send_keys $'\t'
wait_file gave-up 1
send_keys $'\x15'

# Tab goes through the same routine: its popup holds what the second run
# returned. Before, Tab ran native completion once and showed no popup here.
send_keys 'lazy '
send_keys $'\t'
wait_output 'the popup Tab opens after the second native run' '┌' 'alpha' 'beta'

print -r -- 'ok: collection retries a lazy completer with nothing typed or after a chained selection'
