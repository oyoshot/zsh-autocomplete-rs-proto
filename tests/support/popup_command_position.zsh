cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
gizmo() { : }
source "$ZACRS_PLUGIN"
# Native completion finds nothing, so the shell's command tables are sent.
# It may still say which word it was completing.
typeset -g _test_native_word=''
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=()
    if [[ -n "$_test_native_word" ]]; then
        _zacrs_ctx_valid=1
        _zacrs_ctx_prefix="$_test_native_word"
        _zacrs_ctx_prefix_len=${#_test_native_word}
    fi
}
zle -N _zacrs_compsys
# Only the collection routine is under test; keep the automatic popup out.
_zacrs_line_pre_redraw() { return 0; }
_test_collect() {
    local prefix='' prefix_len=0 candidates_str=''
    local -a found
    BUFFER="$2"; CURSOR=${#BUFFER}
    _test_native_word="${3:-}"
    _zacrs_collect_candidates
    # The source of the entry for the function defined above, if any.
    found=( ${${(M)${(f)candidates_str}:#gizmo$'\t'*}##*$'\t'} )
    print -r -- "$1:${found:+sent}" >> "$HOME/collected"
}
_test_cases() {
    _test_collect first-word 'giz'
    _test_collect after-pipe 'ls | giz'
    _test_collect after-semicolon 'ls; giz'
    _test_collect after-background 'ls & giz'
    _test_collect after-pipe-both 'ls |& giz'
    _test_collect after-leading-space ' giz'
    _test_collect argument 'ls giz'
    _test_collect argument-after-pipe 'ls | cat giz'
    _test_collect next-argument 'ls | giz '
    _test_collect nothing-started 'ls; '
    _test_collect misspelt 'gizmx'
    _test_collect misspelt-after-background 'ls & gizmx'
    _test_collect misspelt-argument 'ls gizmx'
    _test_collect after-operator 'ls |'
    _test_collect after-or 'ls ||'
    _test_collect assigned-value 'FOO=gizmx' gizmx
    _test_collect misspelt-native-word 'ls & gizmx' gizmx
    _test_collect open-quote '"gizmx' gizmx
    _test_collect closed-quote '"gizmx"' gizmx
    _test_collect closed-quote-after-and 'ls && "gizmx"' gizmx
    _test_collect two-characters 'gx'
    _test_collect path './giz'
    # A daemon that does not choose among the names gets none.
    local _zacrs_daemon_available=1 _zacrs_daemon_names=0
    _test_collect older-daemon 'giz'
    BUFFER=''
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

# The names in the command tables are sent for a word that has been started
# in command position, whatever its length or spelling: which of them are
# offered is the engine's choice. "Command position" is read as the engine is
# told it. The reading used here before did not know "&" or
# "|&", missed a first word after a space, and took the position after a
# finished command word for the command's own. It also rescued a word inside
# a closed quote, whose selection then replaced the wrong characters.
expected='first-word:sent
after-pipe:sent
after-semicolon:sent
after-background:sent
after-pipe-both:sent
after-leading-space:sent
argument:
argument-after-pipe:
next-argument:
nothing-started:
misspelt:sent
misspelt-after-background:sent
misspelt-argument:
after-operator:
after-or:
assigned-value:
misspelt-native-word:sent
open-quote:
closed-quote:
closed-quote-after-and:
two-characters:sent
path:
older-daemon:'
[[ "$(<"$HOME/collected")" == "$expected" ]] ||
    fail "command names were sent at other positions: ${(qqq)$(<"$HOME/collected")}"

print -r -- 'ok: command names are sent where the engine is told the command position is'
