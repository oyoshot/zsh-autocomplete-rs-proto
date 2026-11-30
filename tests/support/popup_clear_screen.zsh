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
source "$ZACRS_PLUGIN"
# Keep candidate generation deterministic; rendering and ZLE are real.
_zacrs_compsys() {
    _zacrs_ctx_valid=0
    _zacrs_captured=($'ls\tcommand' $'lsblk\tcommand' $'lscpu\tcommand')
}
zle -N _zacrs_compsys
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$BUFFER|$_zacrs_popup_visible" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
bindkey '^O' .clear-screen
PROMPT='> '
RPROMPT=''
ZSH

probe() {
    : > "$HOME/probe"
    send_keys $'\x19'
    wait_file probe "$1"
}

start_shell
send_keys 'ls'
wait_output 'the popup before the screen is cleared' '┌' 'cpu' '└'
probe 'ls|1'

# Clearing the screen erases the popup and changes nothing the plugin
# compares. The popup comes back all the same, for the widget and for the
# builtin under its own name.
typeset key
for key in $'\x0c' $'\x0f'; do
    pty_output=''
    send_keys "$key"
    wait_output 'the screen to be cleared' $'\e[2J'
    wait_output 'the popup after the screen is cleared' '┌' 'cpu' '└'
    probe 'ls|1'
done

print -r -- 'ok: the popup is drawn again after the screen is cleared'
