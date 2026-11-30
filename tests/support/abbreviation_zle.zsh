set -eu
zmodload zsh/zpty

# Both modes use real ZLE, the actual CLI, and production Enter/selection hooks.
# The socket-free mode supplies a popup result through a test widget. The daemon
# mode exercises the real Rust popup via Tab and Space as well.
cat > "$HOME/.zshrc" <<'ZSH'
unsetopt MONITOR
stty rows 24 cols 100
autoload -Uz compinit add-zle-hook-widget
compinit -i -d "$HOME/.zcompdump"
_test_load_plugin() {
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    zmodload() {
        [[ "$1" == (zsh/net/socket|zsh/net/unix) ]] && return 1
        builtin zmodload "$@"
    }
fi
if [[ "${ZACRS_TEST_SPACE:-0}" == 1 && "${_test_insert_installed:-0}" == 0 ]]; then
    _test_insert_installed=1
    zle -A self-insert _test_saved_insert
    _test_competing_insert() {
        zle _test_saved_insert -w
        if (( ${_test_suggestions_enabled:-0} )); then
            if [[ "$_test_suggestion_history" == "$BUFFER"* ]]; then
                POSTDISPLAY="${_test_suggestion_history#$BUFFER}"
            else
                POSTDISPLAY=''
            fi
        fi
        print -r -- "$BUFFER" > "$HOME/inserted"
    }
    zle -N self-insert _test_competing_insert
    zle -A vi-history-search-backward _test_saved_search_backward
    zle -A vi-history-search-forward _test_saved_search_forward
    _test_search_backward() {
        zle _test_saved_search_backward
        print -r -- backward > "$HOME/search-before"
    }
    _test_search_forward() {
        zle _test_saved_search_forward
        print -r -- forward > "$HOME/search-before"
    }
    zle -N vi-history-search-backward _test_search_backward
    zle -N vi-history-search-forward _test_search_forward
fi
if [[ "${ZACRS_TEST_SEARCH_CUSTOM:-0}" == 1 && "${_test_search_installed:-0}" == 0 ]]; then
    _test_search_installed=1
    bindkey -M isearch ' ' backward-delete-char
    bindkey -M vicmd '/' _test_saved_search_backward
    bindkey -M vicmd '?' _test_saved_search_forward
fi
source "$ZACRS_PLUGIN"
functions[_test_native_render]=$functions[_zacrs_render]
functions[_test_native_redraw]=$functions[_zacrs_line_pre_redraw]
_zacrs_render() { :; }
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    unfunction zmodload
    _test_choose_command() {
        local cursor_offset=''
        _zacrs_apply ${#LBUFFER} 2 'gs ' 0 0 '' 1
    }
    zle -N _test_choose_command
    bindkey '^X' _test_choose_command
    _test_dismiss_unselected() {
        local cursor_offset=''
        _zacrs_apply ${#LBUFFER} 2 'gs ' 0 0 '' 0
    }
    zle -N _test_dismiss_unselected
    bindkey '^W' _test_dismiss_unselected
fi
functions[_test_original_apply]=$functions[_zacrs_apply]
_zacrs_apply() {
    _test_original_apply "$@"
    print -r -- "$BUFFER" > "$HOME/applied"
}
_zacrs_line_pre_redraw() {
    # Avoid unrelated auto popups while observing real ZLE readiness.
    print -r -- "$BUFFER" > "$HOME/redrawn"
    # What the plugin holds as already asked about. This stand-in never
    # remembers a line, so only other widgets write it.
    print -r -- "$_zacrs_prev_lbuffer" > "$HOME/remembered"
}
}
if [[ "${ZACRS_TEST_DEFERRED:-0}" == 1 ]]; then
    # A readable descriptor loads the plugin after the first line-init, as an
    # idle loader does. Waiting for the marker avoids timing-based assertions.
    _test_deferred_load() {
        zle -F "$1"
        exec {1}<&-
        _test_load_plugin
        print -r -- loaded > "$HOME/loaded"
    }
    zle -N _test_deferred_load
    exec {_test_load_fd}</dev/null
    zle -F $_test_load_fd _test_deferred_load
else
    _test_load_plugin
fi
_test_choose_and_reload() {
    local cursor_offset=''
    _zacrs_apply ${#LBUFFER} 2 'gs ' 0 0 '' 1
    if [[ "${ZACRS_TEST_LEGACY_RELOAD:-0}" == 1 ]]; then
        # Older adapters have a live, protected daemon session but no flag.
        unset _zacrs_enter_session_initialized _zacrs_edit_transport_state
        _zacrs_enter_enabled=${ZACRS_TEST_LEGACY_STATE:-1}
    fi
    _test_load_plugin
    _test_load_plugin
}
zle -N _test_choose_and_reload
bindkey '^V' _test_choose_and_reload
git() { print -r -- "git:$*" > "$HOME/executed"; }
gs() { print -r -- "gs:$*" > "$HOME/executed"; }
nvim() { print -r -- "nvim:$*" > "$HOME/executed"; }
clear() { print -r -- "clear:$*" > "$HOME/executed"; }
typeset -gi _test_ssh_count=0
ssh() {
    print -r -- "ssh:$*" > "$HOME/executed"
    print -r -- "$(( ++_test_ssh_count ))" > "$HOME/ssh-count"
}
zacrs_next() { print -r -- 'unexpected native selection' > "$HOME/executed"; }
_test_git_definition="$functions[git]"
preexec() { print -r -- "$1" > "$HOME/last-command"; }
typeset -gi _test_ready_count=0
_test_line_init() {
    (( ++_test_ready_count ))
    print -r -- "$_test_ready_count" > "$HOME/ready"
}
_test_observe_buffer() {
    print -r -- "$BUFFER" > "$HOME/editor"
    print -r -- "$CURSOR" > "$HOME/cursor"
    print -r -- "${POSTDISPLAY:-}" > "$HOME/postdisplay"
    print -r -- "$_zacrs_popup_visible:$_zacrs_popup_snapshot_lbuffer" > "$HOME/popup-state"
}
add-zle-hook-widget line-init _test_line_init
zle -N _test_observe_buffer
bindkey '^Y' _test_observe_buffer
PROMPT='TEST> '
RPROMPT=''
ZSH

cleanup() {
    if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
        "$ZACRS_BIN" daemon stop >/dev/null 2>&1 || true
    fi
    zpty -d zacrs_enter 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
typeset pty_output='' dsr_pending=''
drain_pty() {
    local chunk=''
    while zpty -r -t zacrs_enter chunk 2>/dev/null; do
        pty_output+="$chunk"
        dsr_pending+="$chunk"
        while [[ "$dsr_pending" == *$'\e[6n'* ]]; do
            zpty -w -n zacrs_enter $'\e[1;1R'
            dsr_pending="${dsr_pending#*$'\e[6n'}"
        done
        # A terminal query may be split across reads.
        dsr_pending="${dsr_pending[-3,-1]}"
    done
    return 0
}
fail() {
    print -u2 -r -- "not ok: $*"
    print -u2 -r -- "pty: ${(qqq)pty_output}"
    exit 1
}
wait_file() {
    local filename="$1" expected="$2" attempt
    for attempt in {1..500}; do
        drain_pty
        [[ -f "$filename" && "$(<"$filename")" == "$expected" ]] && return 0
        sleep 0.01
    done
    fail "waiting for ${filename:t} = ${(qqq)expected}"
}
wait_popup() {
    setopt localoptions extendedglob
    local title="$1" attempt
    for attempt in {1..500}; do
        drain_pty
        # The title uses theme colors; ignore SGR when checking visible text.
        local plain_output=${pty_output//$'\e'\[[0-9\;]#m/}
        [[ "$plain_output" == *"┌ $title "* ]] && return 0
        sleep 0.01
    done
    fail "waiting for popup title ${(qqq)title}"
}
enter_line() {
    local next_ready=$(( $(<"$HOME/ready") + 1 ))
    zpty -w -n zacrs_enter "$1"$'\r'
    wait_file "$HOME/ready" "$next_ready"
}
# abort_line <key>: abort the current line and wait for the next one.
# Zsh can take a terminal interrupt after its last check and before it blocks
# on the next key. It then acts on it only once more input arrives. A second
# interrupt reaches zsh while it is blocked and makes it act at once, also in
# a search minibuffer or a recursive edit, where an ordinary key would not.
# It is sent only after the normal wait has run out, because on a line that
# has already been aborted it would abort the next one too.
abort_line() {
    local next_ready=$(( $(<"$HOME/ready") + 1 )) attempt
    zpty -w -n zacrs_enter "$1"
    if [[ "$1" == $'\x03' ]]; then
        for attempt in {1..500}; do
            drain_pty
            [[ "$(<"$HOME/ready")" == "$next_ready" ]] && return 0
            sleep 0.01
        done
        print -u2 -r -- 'note: sent a second interrupt to release a pending one'
        zpty -w -n zacrs_enter $'\x03'
    fi
    wait_file "$HOME/ready" "$next_ready"
}

if [[ "${ZACRS_TEST_DEFERRED:-0}" == 1 ]]; then
    print -rl -- '[completion]' 'expand_abbreviation_on_enter = true' >> "$XDG_CONFIG_HOME/zacrs/config.toml"
fi
if [[ "${ZACRS_TEST_SPACE:-0}" == 1 ]]; then
    print -rl -- '[completion]' 'expand_abbreviation_on_space = true' >> "$XDG_CONFIG_HOME/zacrs/config.toml"
fi
zpty -b zacrs_enter zsh -di
wait_file "$HOME/ready" 1
if [[ "${ZACRS_TEST_DEFERRED:-0}" == 1 ]]; then
    wait_file "$HOME/loaded" loaded
    [[ "$(<"$HOME/ready")" == 1 ]] || fail 'deferred load started a new input line'
    enter_line gs
    wait_file "$HOME/executed" 'git:status'
    # Reloading in ZLE must preserve a command explicitly selected on this line.
    : > "$HOME/executed"
    zpty -w -n zacrs_enter $'gs\x16\x19'
    wait_file "$HOME/editor" 'gs '
    enter_line ''
    wait_file "$HOME/executed" 'gs:'
    : > "$HOME/executed"
    enter_line gs
    wait_file "$HOME/executed" 'git:status'
    print -r -- 'ok: deferred loading expands the first line and reload preserves selections'
    zpty -w -n zacrs_enter $'exit\r'
    exit 0
fi
if [[ "${ZACRS_TEST_SPACE:-0}" == 1 ]]; then
    source "$ZACRS_SPACE_TEST_FILE"
    exit 0
fi
enter_line gs
wait_file "$HOME/executed" 'gs:'
if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
    # Tab selects the first result. Colliding abbreviations should be offered
    # before native commands, independently of optional Enter expansion.
    for query expected in mkd 'mkdir -p ' mkdir 'mkdir -p ' rm 'trash-put '; do
        : > "$HOME/applied"
        : > "$HOME/redrawn"
        zpty -w -n zacrs_enter "$query"$'\x19'
        wait_file "$HOME/editor" "$query"
        pty_output=''
        zpty -w -n zacrs_enter $'\t'
        wait_popup "$query"
        zpty -w -n zacrs_enter ' '
        wait_file "$HOME/applied" "$expected"
        wait_file "$HOME/redrawn" "$expected"
        enter_line $'\x15'
    done

    # Argument abbreviations remain eligible, but must not displace paths when
    # opening completion after an editor/move command, or when scores tie.
    enter_line 'cd "$HOME/completion-paths"'
    for input expected in \
        'nvim ' 'nvim workspace/' \
        'mv ' 'mv workspace/' \
        'mv notes ' 'mv notes workspace/' \
        'nvim notes' 'nvim notes ' \
        'mv notes' 'mv notes ' \
        'mv notes notes' 'mv notes notes '; do
        : > "$HOME/applied"
        : > "$HOME/redrawn"
        zpty -w -n zacrs_enter "$input"$'\x19'
        wait_file "$HOME/editor" "$input"
        pty_output=''
        zpty -w -n zacrs_enter $'\t'
        wait_popup "${input##* }"
        zpty -w -n zacrs_enter ' '
        wait_file "$HOME/applied" "$expected"
        wait_file "$HOME/redrawn" "$expected"
        enter_line $'\x15'
    done
    # Live config changes affect the next completion even with cached native
    # candidates. Invalid lists keep the last valid ordering.
    original_config=$(<"$XDG_CONFIG_HOME/zacrs/config.toml")
    for order expected in \
        '["abbreviation"]' 'nvim argument only ' \
        '["file"]' 'nvim notes ' \
        '[]' 'nvim workspace/' \
        '["file", "file"]' 'nvim workspace/'; do
        print -r -- "$original_config"$'\n[completion]\n'"kind_order = $order" > "$XDG_CONFIG_HOME/zacrs/config.toml"
        : > "$HOME/applied"
        : > "$HOME/redrawn"
        zpty -w -n zacrs_enter $'nvim \x19'
        wait_file "$HOME/editor" 'nvim '
        pty_output=''
        zpty -w -n zacrs_enter $'\t'
        wait_popup ''
        zpty -w -n zacrs_enter ' '
        wait_file "$HOME/applied" "$expected"
        wait_file "$HOME/redrawn" "$expected"
        enter_line $'\x15'
    done
    print -r -- "$original_config" > "$XDG_CONFIG_HOME/zacrs/config.toml"
    enter_line 'cd "$HOME"'
fi
enter_line 'printf "\n[completion]\nexpand_abbreviation_on_enter = true\n" >> "$XDG_CONFIG_HOME/zacrs/config.toml"; _test_load_plugin'
if [[ "$ZACRS_TEST_DAEMON" == 0 ]]; then
    enter_line gs
    wait_file "$HOME/executed" 'gs:'
    [[ ! -S "$XDG_RUNTIME_DIR/zacrs.sock" ]] || fail 'offline shell started daemon'
    print -r -- 'ok: no daemon accepts the original input'
    exit 0
fi
enter_line 'gs -sb'
wait_file "$HOME/executed" 'git:status -sb'
enter_line 'fc -ln -1 > "$HOME/history"'
[[ "$(<"$HOME/history")" == *'git status -sb' ]] || fail 'expanded history'

for input in 'gs "$HOME"' 'gs "$HOME" ' 'gs $HOME' 'gs "${HOME}"'; do
    : > "$HOME/executed"
    enter_line "$input"
    wait_file "$HOME/executed" "git:status $HOME"
done

enter_line "alias gs='echo aliased'"
enter_line 'unsetopt completealiases'
for input in gs 'gs ' 'gs -sb'; do
    : > "$HOME/executed"
    enter_line "$input"
    if [[ "$input" == 'gs -sb' ]]; then
        wait_file "$HOME/executed" 'git:status -sb'
    else
        wait_file "$HOME/executed" 'git:status'
    fi
done
: > "$HOME/executed"
enter_line 'gs "$HOME"'
wait_file "$HOME/executed" "git:status $HOME"
enter_line 'unalias gs'

zpty -w -n zacrs_enter $'gcm\r\x19'
wait_file "$HOME/editor" "git commit -m ''"
wait_file "$HOME/cursor" 15
# The expanded line stays for editing and has not been asked about: Enter
# must not leave it marked as handled.
wait_file "$HOME/remembered" ''
enter_line EDITED
wait_file "$HOME/executed" 'git:commit -m EDITED'

typeset -i ssh_count=0
for trigger in ssh connect; do
    zpty -w -n zacrs_enter "$trigger"$'\r\x19'
    wait_file "$HOME/editor" 'ssh user@'
    wait_file "$HOME/cursor" 9
    enter_line host
    wait_file "$HOME/executed" 'ssh:user@host'
    wait_file "$HOME/ssh-count" "$(( ++ssh_count ))"
done

enter_line "cat <<'EOF' > \"\$HOME/heredoc\""
enter_line gs
enter_line EOF
wait_file "$HOME/heredoc" gs
enter_line 'print -r -- "'
enter_line gs
enter_line '" > "$HOME/quoted"'
wait_file "$HOME/quoted" $'\ngs'

# Typing in the Rust popup clears its selection. Space then returns the filter,
# which must still be eligible for expansion when Enter accepts it.
: > "$HOME/applied"
: > "$HOME/redrawn"
zpty -w -n zacrs_enter $'g\x19'
wait_file "$HOME/editor" g
if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
    pty_output=''
    zpty -w -n zacrs_enter $'\t'
    wait_popup g
    zpty -w -n zacrs_enter 's '
else
    zpty -w -n zacrs_enter $'\x17'
fi
wait_file "$HOME/applied" 'gs '
wait_file "$HOME/redrawn" 'gs '
enter_line ''
wait_file "$HOME/executed" 'git:status'

for trigger in gs zacrs_next; do
    : > "$HOME/applied"
    : > "$HOME/redrawn"
    zpty -w -n zacrs_enter "$trigger"$'\x19'
    wait_file "$HOME/editor" "$trigger"
    if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
        pty_output=''
        zpty -w -n zacrs_enter $'\t'
        wait_popup "$trigger"
        if [[ "$trigger" == gs ]]; then
            # The abbreviation is first; explicitly choose the native command.
            zpty -w -n zacrs_enter $'\e[B '
        else
            zpty -w -n zacrs_enter ' '
        fi
    else
        zpty -w -n zacrs_enter $'\x18'
    fi
    wait_file "$HOME/applied" 'gs '
    wait_file "$HOME/redrawn" 'gs '
    enter_line '-sb'
    wait_file "$HOME/executed" 'gs:-sb'
done
enter_line gs
wait_file "$HOME/executed" 'git:status'

# Both terminal interruption and the send-break widget begin a fresh ZLE line.
# The sole line-init notification must clear a previously selected native word.
for abort_key in $'\x03' $'\x07'; do
    : > "$HOME/editor"
    : > "$HOME/applied"
    : > "$HOME/redrawn"
    zpty -w -n zacrs_enter $'gs\x19'
    wait_file "$HOME/editor" gs
    pty_output=''
    zpty -w -n zacrs_enter $'\t'
    wait_popup gs
    zpty -w -n zacrs_enter $'\e[B '
    wait_file "$HOME/applied" 'gs '
    wait_file "$HOME/redrawn" 'gs '
    # The redraw marker is written inside the popup widget. Wait for another
    # widget to run before sending a terminal interrupt; otherwise the byte may
    # arrive while the popup still owns the terminal's raw input mode.
    : > "$HOME/editor"
    zpty -w -n zacrs_enter $'\x19'
    wait_file "$HOME/editor" 'gs '
    abort_line "$abort_key"
    enter_line gs
    wait_file "$HOME/executed" 'git:status'
done

enter_line 'gs() print hello'
wait_file "$HOME/last-command" 'gs() print hello'
enter_line '[[ "$functions[git]" == "$_test_git_definition" && ${+functions[status]} == 0 ]] && print -r -- ok > "$HOME/function-ok"'
wait_file "$HOME/function-ok" ok
if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
    [[ "$("$ZACRS_BIN" daemon status)" == running ]] || fail 'daemon is not running'
else
    [[ ! -S "$XDG_RUNTIME_DIR/zacrs.sock" ]] || fail 'socket-free test started a daemon'
fi
# Updating stops the backend while this shell remains open. The next real
# line-init must restore Enter expansion without sourcing the plugin again.
if [[ "$ZACRS_TEST_DAEMON" == 1 ]]; then
    enter_line '"$ZACRS_BIN" daemon stop'
    : > "$HOME/executed"
    enter_line gs
    [[ "$(<"$HOME/executed")" == 'git:status' ]] || fail 'Enter expansion did not recover after update'
fi
# Re-sourcing must preserve Enter expansion for both trigger lengths. Use the
# real exit builtin last so e is verified without replacing its implementation.
enter_line '_test_load_plugin; _test_load_plugin'
for trigger expected in gs 'git:status' v 'nvim:' c 'clear:'; do
    : > "$HOME/executed"
    enter_line "$trigger"
    wait_file "$HOME/executed" "$expected"
done
zpty -w -n zacrs_enter $'e\r'
wait_file "$HOME/last-command" exit
for attempt in {1..500}; do
    drain_pty
    if ! zpty -t zacrs_enter; then
        print -r -- "ok: real ZLE Enter, history, cursor, continuation, selection, declarations and single-character triggers (daemon=$ZACRS_TEST_DAEMON)"
        exit 0
    fi
    sleep .01
done
fail 'e did not exit the interactive shell'
