# A CLI from before `daemon ensure`: it rejects the subcommand the way clap
# does, with status 2, and the adapter then looks for a daemon itself. One is
# already running by then, so the test does not depend on how long the
# adapter waits for a daemon it starts.
cat > "$HOME/old-cli" <<'SH'
#!/bin/sh
if [ "$1" = daemon ] && [ "$2" = ensure ]; then
    "$ZACRS_REAL_BIN" daemon ensure >/dev/null 2>&1
    echo "error: unrecognized subcommand 'ensure'" >&2
    exit 2
fi
exec "$ZACRS_REAL_BIN" "$@"
SH
chmod +x "$HOME/old-cli"

cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
zmodload zsh/zle
autoload -Uz add-zle-hook-widget
export ZACRS_REAL_BIN="$ZACRS_BIN"
ZACRS_BIN="$HOME/old-cli"
source "$ZACRS_PLUGIN"
_test_ready() { print -r -- ready > "$HOME/ready"; }
add-zle-hook-widget line-init _test_ready
_test_probe() { print -r -- "$_zacrs_daemon_available:$_zacrs_daemon_filesystem" > "$HOME/probe"; }
zle -N _test_probe
bindkey '^Y' _test_probe
PROMPT='> '
RPROMPT=''
ZSH

start_shell
send_keys $'\x19'
# The daemon says it provides files. The adapter has to read that from the
# handshake it got on the way.
wait_file probe '1:1'
print -r -- 'ok: a daemon found for an older CLI keeps the capabilities it reported'
