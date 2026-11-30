set -eu
zmodload zsh/zpty

cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
gizmo() { : }
source "$ZACRS_PLUGIN"
# Native completion finds nothing, so the shell's command tables are asked.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=()
}
zle -N _zacrs_compsys
# Only the collection routine is under test; keep the automatic popup out.
_zacrs_line_pre_redraw() { return 0; }
_test_collect() {
    local prefix='' prefix_len=0 candidates_str=''
    local -a found
    BUFFER="$2"; CURSOR=${#BUFFER}
    _zacrs_collect_candidates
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
# finished command word for the command's own.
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
misspelt-argument:'
[[ "$(<"$HOME/collected")" == "$expected" ]] ||
    fail "command tables answered at other positions: ${(qqq)$(<"$HOME/collected")}"

print -r -- 'ok: the command tables answer where the engine is told the command position is'
