cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    zmodload() {
        [[ "$1" == (zsh/net/socket|zsh/net/unix) ]] && return 1
        builtin zmodload "$@"
    }
fi
# No command on any machine starts with "@", so these are all the names there
# are for such a word.
@gizmo() { : }
@gizmo-two() { : }
@gizzard() { : }
_test_native() { print -r -- "$BUFFER" > "$HOME/native"; }
zle -N expand-or-complete _test_native
source "$ZACRS_PLUGIN"
# Native completion finds nothing, so the shell's command tables are read.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=()
}
zle -N _zacrs_compsys
_test_ready() {
    print -r -- "$_zacrs_daemon_available" > "$HOME/daemon"
    print -r -- ready > "$HOME/ready"
}
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$BUFFER" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
PROMPT='> '
RPROMPT=''
ZSH

# Probes are sent only once the redraw they follow is complete: a key that
# arrives while the plugin waits for the cursor position defers that redraw.
probe() {
    : > "$HOME/probe"
    send_keys $'\x19'
    wait_file probe "$1"
}
# The last popup drawn, without escape sequences.
last_popup() {
    setopt local_options extended_glob
    REPLY="${pty_output//$'\e'(\[[0-9;?]#[[:alpha:]]|[78])/}"
    REPLY="${REPLY##*┌}"
}
next_line() {
    send_keys $'\x15'
    probe ''
    pty_output=''
}

start_shell
[[ "$(<"$HOME/daemon")" == "$ZACRS_TEST_DAEMON" ]] \
    || fail "daemon availability was $(<"$HOME/daemon") at the first prompt"

# Names the word begins. The popup's title is what the two have in common.
send_keys '@gizm'
wait_output 'the popup for a word that begins two names' ' @gizmo ' '└'
probe '@gizm'
last_popup
[[ "$REPLY" == *'@gizmo '* && "$REPLY" == *'@gizmo-two '* ]] ||
    fail "missing a name the word begins: ${(qqq)REPLY}"
[[ "$REPLY" != *gizzard* ]] || fail "offered a name the word does not begin: ${(qqq)REPLY}"

# A word of three characters or more that begins none is matched against near
# names: one is a typo away, and one is too much longer to be near.
next_line
send_keys '@gizmx'
wait_output 'the popup for a misspelt word' ' @gizmx ' '└'
probe '@gizmx'
last_popup
[[ "$REPLY" == *'@gizmo '* ]] || fail "missing the near name: ${(qqq)REPLY}"
[[ "$REPLY" != *gizmo-two* ]] || fail "offered a name that is not near: ${(qqq)REPLY}"

# Two characters that begin no name get no popup, and Tab is Zsh's.
next_line
send_keys '@d'
probe '@d'
settle
assert_no_popup 'for two characters that begin no name'
send_keys $'\t'
wait_file native '@d'

# Tab on a word that begins one name applies it.
next_line
send_keys '@gizmo-'
probe '@gizmo-'
send_keys $'\t'
probe '@gizmo-two '

print -r -- 'ok: the command tables offer names begun or near, and leave Tab to Zsh otherwise'
