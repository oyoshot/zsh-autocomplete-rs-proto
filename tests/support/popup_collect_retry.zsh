cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget compinit
compinit -D -u
# A completer that is still being loaded: nothing on its first run after a
# reset, candidates from the second on.
typeset -gi _test_runs=0
_lazy() { (( ++_test_runs > 1 )) && compadd alpha beta; }
lazy() { : }
compdef _lazy lazy
source "$ZACRS_PLUGIN"
# Only the collection routine is under test; keep the automatic popup out.
_zacrs_line_pre_redraw() { return 0; }
_test_collect() {
    local prefix='' prefix_len=0 candidates_str=''
    local -a found
    BUFFER="$1"; CURSOR=${#BUFFER}
    _zacrs_chain_retry=${2:-0}
    _test_runs=0
    _zacrs_collect_candidates ${4:-}
    found=( ${${(f)candidates_str}%%$'\t'*} )
    print -r -- "$3:$_test_runs:${(j:,:)found}:$_zacrs_chain_retry" >> "$HOME/collected"
}
_test_cases() {
    _test_collect 'lazy ' 0 empty-word
    _test_collect 'lazy a' 0 typed-word
    _test_collect 'lazy a' 1 after-chain
    _test_collect 'lazy ' 0 collected-before 0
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
wait_file ready ready
send_keys $'\x19'
wait_file done done

# label:native runs:candidates:retry flag afterwards
expected='empty-word:2:alpha,beta:0
typed-word:1::0
after-chain:2:alpha:0
collected-before:1::0'
[[ "$(<"$HOME/collected")" == "$expected" ]] ||
    fail "collection ran native completion differently: ${(qqq)$(<"$HOME/collected")}"

# Tab goes through the same routine: its popup holds what the second run
# returned. Before, Tab ran native completion once and showed no popup here.
send_keys 'lazy '
send_keys $'\t'
wait_output 'the popup Tab opens after the second native run' '┌' 'alpha' 'beta'

print -r -- 'ok: collection retries a lazy completer with nothing typed or after a chained selection'
