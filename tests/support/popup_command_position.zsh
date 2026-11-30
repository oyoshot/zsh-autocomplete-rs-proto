cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
gizmo() { : }
alias gizal=true
source "$ZACRS_PLUGIN"
# Native completion finds nothing, so the shell's command tables are asked.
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
    setopt local_options
    (( ${4:-0} )) && setopt sh_word_split glob_subst
    _zacrs_collect_candidates
    unsetopt sh_word_split glob_subst
    # The source of the entry for the function defined above, if any.
    found=( ${${(M)${(f)candidates_str}:#gizmo$'\t'*}##*$'\t'} )
    print -r -- "$1:${(j:,:)found}" >> "$HOME/collected"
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
    # The user's options do not change what the tables give.
    _test_collect misspelt-with-options 'gizmx' '' 1
    _test_collect first-word-with-options 'giz' '' 1
    # Each table's rows, as the engine reads them: text, description, kind.
    local prefix='' prefix_len=0 candidates_str=''
    BUFFER='giza'; CURSOR=4; _test_native_word=''
    _zacrs_collect_candidates
    print -r -- "$candidates_str" > "$HOME/alias-rows"
    BUFFER='prin'; CURSOR=4
    _zacrs_collect_candidates
    print -r -- "$candidates_str" > "$HOME/builtin-rows"
    BUFFER='zs'; CURSOR=2
    _zacrs_collect_candidates
    print -r -- "$candidates_str" > "$HOME/command-rows"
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

# The command tables answer for a word that has been started in command
# position, and a misspelt one is rescued there. "Command position" is read as
# the engine is told it. The reading used here before did not know "&" or
# "|&", missed a first word after a space, and took the position after a
# finished command word for the command's own. It also rescued a word inside
# a closed quote, whose selection then replaced the wrong characters.
expected='first-word:function
after-pipe:function
after-semicolon:function
after-background:function
after-pipe-both:function
after-leading-space:function
argument:
argument-after-pipe:
next-argument:
nothing-started:
misspelt:function_rescue
misspelt-after-background:function_rescue
misspelt-argument:
after-operator:
after-or:
assigned-value:
misspelt-native-word:function_rescue
open-quote:
closed-quote:
closed-quote-after-and:
misspelt-with-options:function_rescue
first-word-with-options:function'
[[ "$(<"$HOME/collected")" == "$expected" ]] ||
    fail "command tables answered at other positions: ${(qqq)$(<"$HOME/collected")}"

typeset tab=$'\t'
[[ "$(<"$HOME/alias-rows")" == "gizal${tab}alias${tab}alias" ]] ||
    fail "alias rows: ${(qqq)$(<"$HOME/alias-rows")}"
[[ $'\n'"$(<"$HOME/builtin-rows")"$'\n' == *$'\n'"print${tab}builtin${tab}builtin"$'\n'* ]] ||
    fail "builtin rows: ${(qqq)$(<"$HOME/builtin-rows")}"
[[ $'\n'"$(<"$HOME/command-rows")"$'\n' == *$'\n'"zsh${tab}command${tab}command"$'\n'* ]] ||
    fail "command rows: ${(qqq)$(<"$HOME/command-rows")}"

print -r -- 'ok: the command tables answer where the engine is told the command position is'
