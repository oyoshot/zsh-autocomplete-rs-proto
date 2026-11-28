mkdir -p "$HOME/project"
: > "$HOME/project/README.md"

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
cd "$HOME/project"
# A user with this option set sees a warning on the edit line for every
# parameter a function creates without declaring it.
setopt warn_create_global
source "$ZACRS_PLUGIN"
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$(( ++_test_probes )):$BUFFER" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
typeset -gi _test_probes=0
PROMPT='> '
RPROMPT=''
ZSH

start_shell
# The automatic popup: a gather, the cursor query and a render.
send_keys 'ls R'
wait_output 'the popup for the file' 'README.md'
# Tab: the session, an applied edit and the borrowed insertion widget.
send_keys $'\t'
send_keys $'\x19'
wait_file probe '1:ls README.md '
# A command position and a second word, so each context helper has run.
send_keys $'\x15'
send_keys 'echo a; l'
send_keys $'\x19'
wait_file probe '2:echo a; l'
drain_pty
[[ "$pty_output" != *'created globally in function _zacrs'* ]] \
    || fail "the adapter created an undeclared global: ${(M)${(f)pty_output}:#*created globally*}"
print -r -- 'ok: the adapter creates no undeclared globals under WARN_CREATE_GLOBAL'
