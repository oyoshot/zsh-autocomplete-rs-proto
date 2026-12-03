#!/usr/bin/env zsh
# zsh-autocomplete-rs: Rust-powered autocomplete with popup UI
# Usage: source this file in your .zshrc

# === Initialization ===

# Reload changes our implementation, never another plugin's saved widget.
# Old adapters used mutable delegate storage and foreign-alias repair. Mixing
# the two lifecycles in a live shell is unsafe; start a new shell to upgrade.
if (( ! ${+_zacrs_integration_version} && ${+_zacrs_self_insert_wrapped} )); then
    print -u2 -- 'zacrs: restart the shell to load the new widget lifecycle'
    return 1
fi
typeset -g _zacrs_integration_version=1

typeset -g ZACRS_BIN="${ZACRS_BIN:-zsh-autocomplete-rs}"

# Packages keep the helpers beside this entry point, with optional adjacent .zwc
# files. Zsh selects compiled code when sourcing each file.
typeset -g _zacrs_dir="${0:A:h}"
source "${_zacrs_dir}/_zacrs_util.zsh"
source "${_zacrs_dir}/_zacrs_gather.zsh"
source "${_zacrs_dir}/_zacrs_compsys.zsh"
source "${_zacrs_dir}/_zacrs_protocol.zsh"

# Internal state
zmodload zsh/zleparameter 2>/dev/null

_zacrs_restore_self_insert() {
    (( ! ${_zacrs_space_enabled:-0} && ${_zacrs_self_insert_wrapped:-0} && ! ${_zacrs_insert_shared:-0} )) || return 0
    [[ ${widgets[self-insert]:-} == user:_zacrs_insert ]] || return 0
    # Only retire an attachment with no other registered references. A plugin
    # may save the entry using either zle -A or zle -N. Keep its delegate alive;
    # never rewrite the saved alias, even when our feature is now disabled.
    local -a references
    references=( ${(k)widgets[(R)user:_zacrs_insert]} )
    if (( ${#references} != 1 )); then
        _zacrs_insert_shared=1
        return 0
    fi
    zle -A ._zacrs_insert_delegate self-insert || return
    typeset -g _zacrs_insert_restored=${widgets[self-insert]}
    _zacrs_self_insert_wrapped=0
}

typeset -g _zacrs_prev_lbuffer="" _zacrs_prev_buffer=""
typeset -gi _zacrs_prev_cursor=0
typeset -g _zacrs_prev_home="${HOME:-}" _zacrs_prev_cwd="$PWD"
typeset -g _zacrs_prev_file_options=""
typeset -gi _zacrs_prev_primary_editor=0
typeset -g _zacrs_suppressed=0
typeset -g _zacrs_popup_visible=0
# Experimental (issue #246): under `zsh-autocomplete-rs proxy` the popup is
# shown by the proxy, which sees what the shell draws and when the terminal
# is resized. The adapter then reports to it through an escape sequence in the
# shell's own output and draws nothing itself. The daemon, given the proxy's
# key, puts a popup between such reports, and the adapter passes it on.
# ZACRS_PROXY names the terminal the proxy made. A shell that inherits it on
# another terminal has no proxy listening and works as usual. The reports
# carry ZACRS_PROXY_KEY, so that the proxy can tell them from what a program
# prints.
# The key is read once: the reports and the requests must carry the same one.
# The daemon takes only letters and digits.
typeset -gi _zacrs_proxy=0
typeset -g _zacrs_proxy_key="" _zacrs_proxy_mark=""
if [[ -n "${ZACRS_PROXY:-}" && -n "${ZACRS_PROXY_KEY:-}" && "$ZACRS_PROXY" == "${TTY:-}" &&
    "$ZACRS_PROXY_KEY" != *[^0-9A-Za-z]* ]]; then
    _zacrs_proxy=1
    _zacrs_proxy_key=$ZACRS_PROXY_KEY
    _zacrs_proxy_mark=$'\e]59269672;'"$_zacrs_proxy_key;"
fi
_zacrs_proxy_report() {
    printf '%s%s\a' "$_zacrs_proxy_mark" "$1" > /dev/tty
}
typeset -g _zacrs_popup_row=0
typeset -g _zacrs_popup_height=0
typeset -g _zacrs_popup_cursor_row=0
# The terminal size the popup on screen was drawn for.
typeset -gi _zacrs_popup_lines=0 _zacrs_popup_columns=0
typeset -gi _zacrs_last_render_cursor_col=0
typeset -gi _zacrs_chain_retry=0
typeset -g _zacrs_daemon_available=0
typeset -gi _zacrs_daemon_filesystem=0
typeset -gi _zacrs_daemon_snapshot=0
# The daemon last asked understands abbreviation requests (edit_context=2).
typeset -gi _zacrs_daemon_edit=0
# The daemon last asked hands a popup over to the proxy (proxy_frame=2), and
# when it said what it can do, in SECONDS.
typeset -gi _zacrs_daemon_proxy_frame=0 _zacrs_capabilities_read_at=0
# The fields _zacrs_current_context_key last recorded.
typeset -ga _zacrs_snapshot=()
typeset -g _zacrs_snapshot_frame=""
typeset -g _zacrs_daemon_started=0
typeset -g _zacrs_daemon_next_retry=0
typeset -g _zacrs_socket_path=""
typeset -g _zacrs_popup_snapshot_lbuffer="" _zacrs_popup_snapshot_buffer=""
typeset -g _zacrs_popup_snapshot_cwd="" _zacrs_popup_snapshot_home=""
typeset -g _zacrs_popup_snapshot_file_options=""
typeset -gi _zacrs_popup_snapshot_daemon=0
typeset -gi _zacrs_popup_snapshot_cursor=0
typeset -gi _zacrs_popup_snapshot_prefix_len=0
typeset -gi _zacrs_popup_snapshot_columns=0
typeset -gi _zacrs_popup_snapshot_lines=0
typeset -gi _zacrs_popup_session_active=0
typeset -gi _zacrs_redraw_deferred=0
typeset -gi _zacrs_self_insert_wrapped=${_zacrs_self_insert_wrapped:-0}
typeset -gi _zacrs_insert_shared=${_zacrs_insert_shared:-0}
# Preserve initialization across reloads so a selected command stays protected.
# Older adapters lack this flag but declare _zacrs_enter_enabled. Its presence
# identifies a reload with a potentially protected session, even when disabled
# or unavailable. Capture it before declaring the capability state below.
typeset -gi _zacrs_enter_session_initialized=${_zacrs_enter_session_initialized:-${+_zacrs_enter_enabled}}
# Shared Enter/Space transport: 0: disabled; 1: ready; -1: invalid response;
# -2: transport unavailable. Feature opt-ins are kept separately below.
# Only a fresh editing line may recover transport; invalid responses need reload.
typeset -gi _zacrs_edit_transport_state=0
typeset -gi _zacrs_enter_expansion=0
typeset -gi _zacrs_space_enabled=0
typeset -gi _zacrs_filesystem_requested=0 _zacrs_filesystem_valid=0
# Preserve the counter across plugin reloads so old daemon entries cannot
# collide with a newly sourced copy in the same shell process.
typeset -gi _zacrs_candidate_cache_generation=${_zacrs_candidate_cache_generation:-0}

_zacrs_invalidate_candidate_cache() {
    (( ++_zacrs_candidate_cache_generation ))
}

# Render header parse results (set by _zacrs_parse_render_header). The popup
# geometry is staged here until the frame is drawn, so that the _zacrs_popup_*
# globals keep describing the popup on screen if drawing fails.
typeset -gi _zacrs_parsed_tty_len=0
typeset -gi _zacrs_parsed_popup_row=0 _zacrs_parsed_popup_height=0 _zacrs_parsed_cursor_row=0
# Daemon send helper (set by _zacrs_daemon_send_render on OK)
typeset -gi _zacrs_send_render_fd=0

_zacrs_reset_popup_snapshot() {
    _zacrs_popup_snapshot_cwd=""
    _zacrs_popup_snapshot_home=""
    _zacrs_popup_snapshot_file_options=""
    _zacrs_popup_snapshot_daemon=0
    _zacrs_popup_snapshot_buffer=""
    _zacrs_popup_snapshot_cursor=0
    _zacrs_popup_snapshot_lbuffer=""
    _zacrs_popup_snapshot_prefix_len=0
    _zacrs_popup_snapshot_columns=0
    _zacrs_popup_snapshot_lines=0
}

_zacrs_reset_cache() {
    _zacrs_chain_retry=0
    _zacrs_redraw_deferred=0
    _zacrs_restore_self_insert
}

# Only enabled shells send observations; the daemon owns the editing session.
_zacrs_reset_enter_selection() {
    _zacrs_command_editor || return 0
    local _zacrs_abbreviation_header _zacrs_abbreviation_apply
    if (( _zacrs_edit_transport_state > 0 )) && _zacrs_abbreviation_request reset; then
        _zacrs_enter_session_initialized=1
    fi
    if (( _zacrs_edit_transport_state == -2 )); then
        # A new line has no selection to preserve. Reconnect here, never in the
        # middle of accepting or applying a user's existing input.
        _zacrs_edit_transport_state=0
        _zacrs_daemon_available=0
        if _zacrs_initialize_daemon && (( _zacrs_daemon_edit )); then
            if (( _zacrs_edit_transport_state > 0 )) && _zacrs_abbreviation_request reset; then
                _zacrs_enter_session_initialized=1
            fi
        else
            # No daemon, or one that does not know these requests: ask again
            # at the next new line.
            _zacrs_edit_transport_state=-2
        fi
    fi
    return 0
}

_zacrs_record_enter_selection() {
    _zacrs_command_editor || return 0
    local _zacrs_abbreviation_header _zacrs_abbreviation_apply
    (( _zacrs_edit_transport_state > 0 )) || return 0
    local -a reply _zacrs_abbr_words
    _zacrs_abbreviation_words
    _zacrs_abbreviation_request select "${1:-0}" "${2:-1}" "$reply[1]" "$reply[2]" "$reply[3]" || true
    return 0
}

# Both features borrow one insertion widget and one delegate. Clearing a
# deferred redraw must not remove the wrapper needed for Space expansion.
_zacrs_wrap_self_insert() {
    (( _zacrs_self_insert_wrapped )) && return 0
    # A changed public user widget is an explicit replacement, not a request
    # to repair its chain. Builtins can be captured exactly without interpreting
    # their identity; no live entry references remain after our own retirement.
    if (( ${+_zacrs_insert_restored} )) && \
        [[ ${widgets[self-insert]:-} != "$_zacrs_insert_restored" ]]; then
        return 1
    fi
    # Dot names are internal delegates, not new canonical builtin operations.
    # Preserve native aliases as well as user/completion widgets via ZLE.
    _zacrs_insert_shared=0
    zle -A self-insert ._zacrs_insert_delegate || return
    zle -N self-insert _zacrs_insert || return
    _zacrs_self_insert_wrapped=1
}
_zacrs_defer_redraw() {
    _zacrs_redraw_deferred=1
    _zacrs_wrap_self_insert
}

# Keys are typed ahead: put the pass off until the last of them. The popup
# goes, and with it the text the last pass was for: a later key may bring the
# line back to exactly that text, and the redraw after it must not take the
# line for unchanged.
_zacrs_put_off_pass() {
    _zacrs_clear_popup
    _zacrs_prev_lbuffer=""
    _zacrs_defer_redraw
}

_zacrs_end_popup_session() {
    _zacrs_popup_session_active=0
}

_zacrs_record_popup_snapshot() {
    local prefix_len="$1"
    if _zacrs_filesystem_editor; then
        _zacrs_popup_snapshot_daemon=${2:-1}
        _zacrs_popup_snapshot_cwd="$PWD"
        _zacrs_popup_snapshot_home="${HOME:-}"
        local _zacrs_file_option_key
        _zacrs_file_options
        _zacrs_popup_snapshot_file_options="$_zacrs_file_option_key"
        _zacrs_popup_snapshot_buffer="$BUFFER"
        _zacrs_popup_snapshot_cursor=$CURSOR
        _zacrs_popup_snapshot_prefix_len=$prefix_len
    else
        # No candidate reuse outside top-level command editing.
        _zacrs_reset_popup_snapshot
    fi
    # Which text and terminal size the popup on screen was drawn for, in any
    # editor: Tab redraws over it instead of clearing it first.
    _zacrs_popup_snapshot_lbuffer="$LBUFFER"
    _zacrs_popup_snapshot_columns=$COLUMNS
    _zacrs_popup_snapshot_lines=$LINES
}

_zacrs_popup_snapshot_matches_editor() {
    _zacrs_filesystem_editor &&
        [[ "$_zacrs_popup_snapshot_buffer" == "$BUFFER" && $_zacrs_popup_snapshot_cursor == $CURSOR ]] &&
        _zacrs_file_context_matches "$_zacrs_popup_snapshot_cwd" "$_zacrs_popup_snapshot_home" "$_zacrs_popup_snapshot_file_options" &&
        _zacrs_pwd_matches_cwd
}

# === Daemon lifecycle ===

# Try to load zsh/system for sysread (used by daemon complete)
zmodload zsh/system 2>/dev/null

# Try to load zsh/net/socket (preferred) or zsh/net/unix for zsocket support
if zmodload zsh/net/socket 2>/dev/null || zmodload zsh/net/unix 2>/dev/null; then
    _zacrs_socket_path="${XDG_RUNTIME_DIR:-/tmp}/zacrs.sock"
    [[ -z "$XDG_RUNTIME_DIR" ]] && _zacrs_socket_path="/tmp/zacrs-${USER:-unknown}.sock"

    _zacrs_mark_daemon_unavailable() {
        _zacrs_daemon_available=0
        _zacrs_daemon_filesystem=0
        _zacrs_daemon_snapshot=0
        _zacrs_daemon_edit=0
        _zacrs_daemon_proxy_frame=0
        _zacrs_daemon_next_retry=$(( SECONDS + 1 ))
    }

    # What the daemon that sent the handshake $1 understands. Every handshake
    # is read here, so nothing rests on what an earlier daemon said.
    _zacrs_read_capabilities() {
        _zacrs_daemon_filesystem=0
        _zacrs_daemon_snapshot=0
        _zacrs_daemon_edit=0
        _zacrs_daemon_proxy_frame=0
        _zacrs_capabilities_read_at=$SECONDS
        [[ " $1 " == *' filesystem=2 '* ]] && _zacrs_daemon_filesystem=1
        [[ " $1 " == *' snapshot=1 '* ]] && _zacrs_daemon_snapshot=1
        [[ " $1 " == *' proxy_frame=2 '* ]] && _zacrs_daemon_proxy_frame=1
        [[ "$1" == OK* && " $1 " == *' edit_context=2 '* ]] && _zacrs_daemon_edit=1
        return 0
    }

    # Asks with the requests $@, or with both pings.
    _zacrs_ping_daemon() {
        local fd resp request
        # Older daemons close the connection for an unknown request. Confirm
        # liveness with the original ping before trying to start another daemon.
        (( $# )) || set -- 'ping shell' ping
        for request in "$@"; do
            zsocket "$_zacrs_socket_path" 2>/dev/null || return 1
            fd=$REPLY
            print -r -u $fd -- "$request" 2>/dev/null
            resp=''
            IFS= read -r -t 1 -u $fd resp
            exec {fd}<&-
            if [[ "$resp" == OK* ]]; then
                REPLY="$resp"
                return 0
            fi
        done
        return 1
    }

    # Leaves the daemon's handshake in the caller's REPLY, so it must not
    # declare one of its own.
    _zacrs_ensure_daemon() {
        # Already confirmed available this session
        (( _zacrs_daemon_available )) && return 0
        if _zacrs_ping_daemon; then
            _zacrs_read_capabilities "$REPLY"
            _zacrs_daemon_available=1
            _zacrs_daemon_started=0
            _zacrs_daemon_next_retry=0
            return 0
        fi
        # Start daemon
        "$ZACRS_BIN" daemon start &!
        # Wait briefly for socket to appear
        local i
        for (( i = 0; i < 10; i++ )); do
            [[ -S "$_zacrs_socket_path" ]] && break
            sleep 0.02
        done
        if [[ -S "$_zacrs_socket_path" ]]; then
            _zacrs_daemon_available=1
            _zacrs_daemon_started=1
            _zacrs_ping_daemon && _zacrs_read_capabilities "$REPLY"
            _zacrs_daemon_next_retry=0
            return 0
        fi

        _zacrs_mark_daemon_unavailable
        return 1
    }

    _zacrs_maybe_retry_daemon() {
        (( _zacrs_daemon_available )) && return 0
        (( SECONDS < _zacrs_daemon_next_retry )) && return 1
        _zacrs_ensure_daemon
    }
    _zacrs_initialize_daemon() {
        local REPLY
        local handshake
        # Startup needs capabilities, not installation identity. Updates stop
        # running daemons explicitly; a compatible running daemon is reused.
        if _zacrs_ping_daemon; then
            handshake="$REPLY"
            _zacrs_daemon_available=1
            _zacrs_daemon_next_retry=0
        fi
        if (( ! _zacrs_daemon_available )); then
            local ensure_status
            # Locking and startup run only for a missing or
            # unavailable daemon. Updates use daemon stop outside shell startup.
            if handshake=$("$ZACRS_BIN" daemon ensure 2>/dev/null); then
                _zacrs_daemon_available=1
                _zacrs_daemon_started=0
                _zacrs_daemon_next_retry=0
            else
                ensure_status=$?
                # Directly sourcing a new plugin with an older CLI still works.
                if (( ensure_status == 2 )) && _zacrs_ensure_daemon; then
                    handshake="$REPLY"
                else
                    _zacrs_mark_daemon_unavailable
                    return 1
                fi
            fi
        fi
        _zacrs_read_capabilities "$handshake"
        if (( _zacrs_daemon_edit )); then
            _zacrs_enter_expansion=0
            _zacrs_space_enabled=0
            [[ " $handshake " == *' enter_expansion=1 '* ]] && _zacrs_enter_expansion=1
            [[ " $handshake " == *' space_expansion=1 '* ]] && _zacrs_space_enabled=1
            (( _zacrs_enter_expansion || _zacrs_space_enabled )) && _zacrs_edit_transport_state=1
        fi
        return 0
    }
    _zacrs_initialize_daemon || true
fi

# === Render header parsing (shared by daemon + subprocess paths) ===

# Parse an "OK key=val ... <tty_len>" header into globals.
# Sets: _zacrs_parsed_popup_row, _zacrs_parsed_popup_height,
#        _zacrs_parsed_cursor_row, _zacrs_parsed_tty_len
# Geometry the header leaves out is 0.
_zacrs_parse_render_header() {
    local header="$1"
    _zacrs_parsed_tty_len=0
    _zacrs_parsed_popup_row=0
    _zacrs_parsed_popup_height=0
    _zacrs_parsed_cursor_row=0
    local token
    for token in ${(s: :)header}; do
        local key="${token%%=*}" val="${token#*=}"
        case "$key" in
            OK)                     ;; # daemon header prefix — skip
            popup_row)              _zacrs_parsed_popup_row=$val ;;
            popup_height)           _zacrs_parsed_popup_height=$val ;;
            cursor_row)             _zacrs_parsed_cursor_row=$val ;;
            tty_len)                _zacrs_parsed_tty_len=$val ;;
        esac
    done
}

# The daemon reads the filter as one line. Preview and Tab both send any other
# filter to the subprocess, which receives it as an argument. Tab uses this
# check; the render path below tests the same pattern inline.
_zacrs_daemon_filter() {
    [[ "$1" != *[$'\r\n']* ]]
}

# Record the parsed geometry as the popup on screen, once it is drawn.
_zacrs_commit_render_header() {
    _zacrs_popup_row=$_zacrs_parsed_popup_row
    _zacrs_popup_height=$_zacrs_parsed_popup_height
    _zacrs_popup_cursor_row=$_zacrs_parsed_cursor_row
    _zacrs_popup_lines=$LINES
    _zacrs_popup_columns=$COLUMNS
}

# Write a render header to fd $1. With a snapshot ($3 not empty) the verb says
# so and the recorded fields follow it, before any other body. The daemon may
# have been replaced since the snapshot was recorded: a failed request forgets
# what it understands, and the next one asks again. So look once more here.
_zacrs_send_render_header() {
    if [[ -n "$3" ]] && (( _zacrs_daemon_snapshot )); then
        print -rn -u $1 -- "${2%% *}+snapshot ${2#* }"$'\n'"$_zacrs_snapshot_frame"
    else
        print -r -u $1 -- "$2"
    fi
}

# Connect to daemon, send a render request, and parse the response header.
# Args: $1=cursor_row $2=cursor_col $3=prefix $4=candidates $5=selected (optional) $6=1 to send the recorded snapshot (optional) $7=command-position (0|1) $8=candidates-present (0|1) $9=command-context (optional)
# When candidates are empty, $8 distinguishes an explicit empty candidate set
# from a cache-only request, for which cache-first passes 0.
# On OK        (return 0): _zacrs_send_render_fd holds open fd; caller must sysread + close.
# On EMPTY or a candidate set over the limit (return 1): fd already closed; no popup.
# Also 1 under the proxy with a daemon that cannot hand a popup over to it.
# On CACHE_MISS (return 3): fd already closed; caller should collect candidates and retry.
# On transport failure or an unsupported filter (return 2): caller can use the subprocess.
_zacrs_daemon_send_render() {
    local REPLY
    local _cr="$1" _cc="$2" _pfx="$3" _cands="$4" _sel="${5:-}" _ctx_key="${6:-}" _cmd_pos="${7:-0}" _cands_present="${8:-0}" _command_context="${9:-}"
    [[ "$_pfx" != *[$'\r\n']* ]] || return 2
    (( _zacrs_proxy && ! _zacrs_daemon_proxy_frame )) && return 1
    local fd
    if ! zsocket "$_zacrs_socket_path" 2>/dev/null; then
        (( ${+functions[_zacrs_mark_daemon_unavailable]} )) && _zacrs_mark_daemon_unavailable
        return 2
    fi
    fd=$REPLY
    local render_cmd="render $_cr $_cc $COLUMNS $LINES"
    (( _cmd_pos )) && render_cmd+=" command_position=1"
    if [[ -n "$_command_context" ]]; then
        _zacrs_encode_hex_to_REPLY "$_command_context"
        render_cmd+=" command_context_hex=$REPLY"
    fi
    (( _cands_present )) && render_cmd+=" candidates_present=1"
    render_cmd+=" popup_key=$$"
    [[ -n "$_sel" ]] && render_cmd+=" selected=$_sel"
    (( _zacrs_proxy )) && render_cmd+=" proxy_key=$_zacrs_proxy_key"
    local flag
    local -a reply
    if (( _cands_present && _zacrs_filesystem_requested )); then
        _zacrs_filesystem_flags
        render_cmd="render-files ${render_cmd#render }"
        for flag in "${reply[@]}"; do
            render_cmd+=" filesystem_$flag=1"
        done
    fi
    # A daemon that does not know the verb hangs up after the first line. The
    # missing reply says so; the failed writes must not reach the edit line.
    # Any other failure to write is hidden with them and shows the same way.
    {
        _zacrs_send_render_header $fd "$render_cmd" "$_ctx_key"
        [[ "$render_cmd" != render-files* ]] ||
            _zacrs_write_framed_fields $fd "$_zacrs_filesystem_base" "$_zacrs_filesystem_lookup" "$_zacrs_filesystem_prefix"
        printf '%s\n' "$_pfx" >&$fd
        if [[ -n "$_cands" ]]; then
            printf '%s\n' "$_cands" >&$fd
        fi
        print -u $fd "END"
    } 2>/dev/null
    local header
    IFS= read -r -u $fd header
    if [[ "$header" == OK* ]]; then
        _zacrs_parse_render_header "$header"
        # A daemon that took the socket over since the handshake may not know
        # the proxy's key. It sends the frame as it is, which must not reach
        # the terminal; the next handshake says what it can do.
        if (( _zacrs_proxy )) && [[ " $header " != *' handed_over=1 '* ]]; then
            exec {fd}<&-
            _zacrs_mark_daemon_unavailable
            return 2
        fi
        _zacrs_send_render_fd=$fd
        return 0
    elif [[ "$header" == EMPTY ]]; then
        exec {fd}<&-
        return 1
    elif [[ "$header" == CACHE_MISS ]]; then
        exec {fd}<&-
        return 3
    elif [[ "$header" == 'ERROR payload too large' ]]; then
        # The daemon refused this candidate set, not the session. No path
        # selects from a set this large, so there is no popup to draw.
        exec {fd}<&-
        return 1
    else
        exec {fd}<&-
        (( ${+functions[_zacrs_mark_daemon_unavailable]} )) && _zacrs_mark_daemon_unavailable
        return 2
    fi
}

# Atomic clear+draw: hide cursor, clear the visible popup's rows, pipe tty
# bytes, restore the cursor and show it, then record the parsed geometry as
# the popup on screen.
# Args: $1=fd $2=tty_len $3=cursor row the frame was rendered for
# Returns 0 on success, 1 on sysread failure. On failure nothing is drawn and
# the _zacrs_popup_* geometry still describes the popup on screen.
_zacrs_daemon_draw_atomic() {
    local _da_fd=$1 _da_tty_len=$2 _da_cursor_row=$3
    # Build the entire clear+draw sequence into a single buffer so that
    # it reaches the terminal as one write() — no intermediate frames.
    # Synchronized Output markers (\e[?2026h/l) are embedded inside the
    # same write to avoid nesting conflicts with ZSH's own sync regions.
    # Save the cursor here and restore it after the frame rather than use
    # the frame's final move, which leaves the cursor where Zsh put it
    # whatever column the frame was rendered for. Clearing and the frame
    # move absolutely, and the frame must not save the cursor itself.
    local REPLY _da_buf=''
    # The proxy removes the old popup itself and wants the frame alone.
    if (( ! _zacrs_proxy )); then
        _zacrs_popup_clear_rows
        _da_buf=$'\e[?2026h\e[?25l\e7'"$REPLY"
    fi
    # One sysread performs a single read(2) of at most its buffer size
    # (8 KiB by default), so a large frame arrives in several reads. Read
    # exactly tty_len bytes, and never draw a partial frame: it would leave
    # the cursor inside the popup instead of on the edit line. A daemon that
    # stalls mid-frame fails the read after 1 s rather than blocking ZLE;
    # callers then clear the popup and mark the daemon unavailable.
    local _da_chunk _da_count _da_left=$_da_tty_len
    while (( _da_left > 0 )); do
        sysread -i $_da_fd -s $_da_left -t 1 -c _da_count _da_chunk || return 1
        _da_buf+=$_da_chunk
        (( _da_left -= _da_count ))
    done
    if (( _zacrs_proxy )); then
        # The daemon put the frame between the reports the proxy takes it by.
        printf '%s' "$_da_buf" > /dev/tty
        _zacrs_commit_render_header
        return 0
    fi
    local _da_scrolled=$(( _da_cursor_row - _zacrs_parsed_cursor_row ))
    # The cursor moves up with the rows the frame scrolls.
    _da_buf+=$'\e8'
    (( _da_scrolled > 0 )) && _da_buf+=$'\e['"$_da_scrolled"'A'
    printf '%s' "$_da_buf"$'\e[?25h\e[?2026l' > /dev/tty
    _zacrs_commit_render_header
    return 0
}

# === Non-blocking render (auto-trigger) ===

# Args: $1=prefix $2=prefix length $3=candidates
# $4=selected (optional) $5=1 to send the recorded snapshot (optional)
# $6 $7=cursor row and column, when the caller has already asked the terminal
_zacrs_render() {
    local REPLY
    local prefix="$1" prefix_len="$2" candidates_str="$3" selected="${4:-}" context_key="${5:-}"
    local cursor_row="${6:-}" cursor_col="${7:-}"
    local is_cmd_pos=0
    local command_context=""
    if _zacrs_command_context "$LBUFFER"; then
        command_context="$REPLY"
        is_cmd_pos=$_zacrs_command_context_is_command
    fi
    if [[ -z "$cursor_row" ]]; then
        cursor_row=0 cursor_col=0
        _zacrs_get_cursor_pos
        if _zacrs_requeue_stale; then
            # Like type-ahead: the next redraw retries with the new buffer.
            _zacrs_clear_popup
            _zacrs_prev_lbuffer=""
            return
        fi
    fi

    if (( !_zacrs_daemon_available )) && (( ${+functions[_zacrs_maybe_retry_daemon]} )); then
        _zacrs_maybe_retry_daemon
    fi

    # Try zsocket daemon path (no subprocess spawn)
    if (( _zacrs_daemon_available && (!_zacrs_filesystem_requested || _zacrs_daemon_filesystem) )); then
        _zacrs_daemon_send_render "$cursor_row" "$cursor_col" "$prefix" "$candidates_str" "$selected" "$context_key" "$is_cmd_pos" 1 "$command_context"
        local _send_rc=$?
        if (( _send_rc == 0 )); then
            local fd=$_zacrs_send_render_fd
            local tty_len=$_zacrs_parsed_tty_len
            local tty_ok=1
            _zacrs_daemon_draw_atomic $fd $tty_len $cursor_row || tty_ok=0
            if (( tty_ok )); then
                _zacrs_popup_visible=1
                _zacrs_last_render_cursor_col=$cursor_col
                _zacrs_record_popup_snapshot "$prefix_len"
            else
                _zacrs_clear_popup
                _zacrs_mark_daemon_unavailable
            fi
            exec {fd}<&-
            return
        elif (( _send_rc == 1 )); then
            _zacrs_clear_popup
            return
        fi
        # _send_rc == 2: daemon unavailable, fall through to subprocess
        # _send_rc == 3: CACHE_MISS — should not happen here (candidates were provided),
        #                fall through to subprocess as a safety measure
    fi

    # Fallback: subprocess (clear stale popup before spawning)
    _zacrs_clear_popup
    # The subprocess draws on the terminal itself, which the proxy would take
    # for the shell's own output. Not supported under the proxy yet.
    (( _zacrs_proxy )) && return
    local -a render_args
    render_args=(render --prefix "$prefix" --cursor-row "$cursor_row" --cursor-col "$cursor_col")
    (( is_cmd_pos )) && render_args+=(--command-position)
    [[ -n "$command_context" ]] && render_args+=(--command-context "$command_context")
    [[ -n "$selected" ]] && render_args+=(--selected "$selected")
    local -a reply
    _zacrs_filesystem_args
    render_args+=("${reply[@]}")
    local output
    # An older binary rejects arguments it does not know; keep its usage
    # error off the edit line.
    output=$(printf '%s' "$candidates_str" | "$ZACRS_BIN" "${render_args[@]}" 2>/dev/null)
    local exit_code=$?

    if [[ $exit_code -eq 0 && -n "$output" ]]; then
        _zacrs_popup_visible=1
        _zacrs_last_render_cursor_col=$cursor_col
        _zacrs_parse_render_header "$output"
        _zacrs_commit_render_header
        _zacrs_record_popup_snapshot "$prefix_len" 0
    else
        _zacrs_reset_popup_snapshot
    fi
}

# === Clear popup (zsh-native, no process spawn) ===

# Sets REPLY to the sequences that erase the rows of the popup on screen, if
# any. Rows past a shrunk terminal are gone, and a terminal would apply their
# clears to its last row instead; a terminal resized during a popup session
# leaves such rows.
_zacrs_popup_clear_rows() {
    REPLY=''
    (( _zacrs_popup_visible )) || return 0
    local i
    for (( i = 0; i < _zacrs_popup_height && _zacrs_popup_row + i < LINES; i++ )); do
        REPLY+=$'\e['"$(( _zacrs_popup_row + i + 1 ))"$';1H\e[2K'
    done
}

_zacrs_clear_popup() {
    if (( ! _zacrs_popup_visible )); then
        _zacrs_reset_popup_snapshot
        return 0
    fi
    if (( _zacrs_proxy )); then
        _zacrs_proxy_report clear
    else
        local REPLY
        _zacrs_popup_clear_rows
        printf '%s' $'\e[?2026h\e[?25l\e7'"$REPLY"$'\e8\e[?25h\e[?2026l' > /dev/tty
    fi
    _zacrs_popup_visible=0
    _zacrs_last_render_cursor_col=0
    _zacrs_reset_popup_snapshot
}

# === Apply completion result to LBUFFER ===

# Decode a DONE/APPLY pair into the caller's result variables. A non-zero
# status means the reply must not be applied.
_zacrs_parse_selection_reply() {
    if ! _zacrs_parse_done_line "$1" || ! _zacrs_parse_apply_line "$2"; then
        _zacrs_clear_popup
        return 5
    fi
    (( result_code != 5 ))
}

_zacrs_finish_popup_session() {
    (( _zacrs_proxy && _zacrs_popup_visible )) && _zacrs_proxy_report clear
    _zacrs_popup_visible=0
    _zacrs_popup_row=0
    _zacrs_popup_height=0
    _zacrs_popup_cursor_row=0
    _zacrs_last_render_cursor_col=0
    _zacrs_reset_popup_snapshot
}

# Record the lookup context that the next redraw compares against.
_zacrs_record_prev_editor_state() {
    local _zacrs_file_option_key
    _zacrs_file_options
    _zacrs_prev_buffer="$1"
    _zacrs_prev_cursor=$2
    _zacrs_prev_home="${HOME:-}"
    _zacrs_prev_cwd="$PWD"
    _zacrs_prev_file_options="$_zacrs_file_option_key"
}

_zacrs_line_init() {
    # Terminal interrupts bypass send-break (and line-finish). Zsh has already
    # displayed the next prompt, so forget old coordinates without erasing them.
    _zacrs_finish_popup_session
    _zacrs_end_popup_session
    _zacrs_prev_lbuffer=""
    _zacrs_record_prev_editor_state "" 0
    _zacrs_suppressed=0
    _zacrs_reset_cache
}

_zacrs_literal_alias_token() {
    local token="$1" suffix="${1##*.}"
    [[ -n "$token" ]] || return 1
    (( ${+galiases[$token]} || ${+aliases[$token]} )) && return 0
    # Zsh checks suffix aliases against the spelling after the last dot.
    [[ "$token" == ?*.* && -n "$suffix" ]] && (( ${+saliases[$suffix]} ))
}

# Pin the lookup directory in the invoking widget's scope before it blocks.
_zacrs_pin_picker_cwd() {
    local lookup_cwd="$1"
    [[ "$lookup_cwd" == /* && . -ef "$lookup_cwd" ]] || return 0
    local physical_cwd="${lookup_cwd:P}"
    [[ . -ef "$physical_cwd" ]] && _zacrs_picker_cwd="$physical_cwd"
    return 0
}

_zacrs_apply() {
    local REPLY
    local prefix_len="$1" result_code="$2" result_text="$3" chain="${4:-0}" execute="${5:-0}" restore_text="${6:-}"
    local selection_applied="${7:-0}"
    if [[ "${literal_path_known:-0}" == 1 && "$result_code" == (0|2) ]]; then
        # The logical pathname may have changed while the picker was open.
        if [[ "$literal_path" != /* ]]; then
            [[ -n "${_zacrs_picker_cwd:-}" && . -ef "$_zacrs_picker_cwd" ]] || return 0
            _zacrs_pwd_matches_cwd || return 0
        fi
        result_text="${(q)literal_path}${literal_suffix}"
        if (( ${#galiases} || ${#aliases} || ${#saliases} )); then
            # A directory suffix can be part of the alias token.
            local -a literal_words=( "${(@z)result_text}" )
            if _zacrs_literal_alias_token "${literal_words[1]:-}"; then
                result_text="${(qq)literal_path}${literal_suffix}"
                literal_words=( "${(@z)result_text}" )
                # Zsh also allows aliases explicitly named with quote characters.
                if _zacrs_literal_alias_token "${literal_words[1]:-}"; then
                    return 0
                fi
            fi
        fi
    fi
    local base
    local new_lbuffer="$LBUFFER"
    if (( prefix_len > 0 )); then
        base="${LBUFFER[1,-(prefix_len+1)]}"
    else
        base="$LBUFFER"
    fi

    # Passthrough keeps POSTDISPLAY so zsh-autosuggestions can still accept
    # the suggestion when the re-injected key fires.
    [[ $result_code -ne 3 ]] && unset POSTDISPLAY

    case "$result_code" in
        0|1|2)
            if [[ -n "$result_text" ]]; then
                new_lbuffer="${base}${result_text}"
            fi
            _zacrs_suppressed=0
            ;;
        3)
            if [[ -n "$restore_text" ]]; then
                new_lbuffer="${base}${restore_text}"
            fi
            _zacrs_suppressed=0
            # The key that ended the session was typed before any unread
            # keys. zle -U is a stack, so queue them as one string.
            _zacrs_decode_hex_to_REPLY "$result_text"
            _zacrs_cursor_stale="$REPLY${_zacrs_cursor_stale:-}"
            ;;
    esac

    BUFFER="${new_lbuffer}${RBUFFER}"
    _zacrs_record_prev_editor_state "$BUFFER" ${#new_lbuffer}
    if (( _zacrs_edit_transport_state > 0 )) && [[ "$result_code" == (0|2) && -n "$result_text" ]]; then
        _zacrs_record_enter_selection ${#base} "$selection_applied"
    fi
    if [[ -n "$cursor_offset" && "$cursor_offset" == <-> ]]; then
        CURSOR=$((${#base} + cursor_offset))
    else
        CURSOR=${#new_lbuffer}
    fi

    if (( execute )) && [[ $result_code -eq 0 ]]; then
        _zacrs_prev_lbuffer="$new_lbuffer"
        _zacrs_chain_retry=0
        zle reset-prompt
        zle accept-line
        return
    fi

    if (( chain )); then
        _zacrs_prev_lbuffer="$base"
        _zacrs_chain_retry=1
    else
        _zacrs_prev_lbuffer="$new_lbuffer"
        _zacrs_chain_retry=0
    fi
}

_zacrs_invoke_daemon() {
    local REPLY
    # The picker draws on the terminal itself; the proxy must not draw the
    # automatic popup over it.
    (( _zacrs_proxy )) && _zacrs_proxy_report clear
    local prefix="$1" prefix_len="$2" candidates_str="$3"
    local cursor_row="$4" cursor_col="$5" reuse_visible="${6:-0}" context_key="${7:-}" accept_single="${8:-0}" candidates_present="${9:-0}"
    local shift_tab_hex=""
    local is_cmd_pos=0
    local command_context=""
    if _zacrs_command_context "$LBUFFER"; then
        command_context="$REPLY"
        is_cmd_pos=$_zacrs_command_context_is_command
    fi

    local stale_hex=""
    _zacrs_encode_hex_to_REPLY "$_zacrs_cursor_stale"
    stale_hex="$REPLY"
    _zacrs_encode_hex_to_REPLY "${terminfo[kcbt]:-}"
    shift_tab_hex="$REPLY"
    local -a complete_args
    complete_args=(
        complete
        --daemon
        --prefix "$prefix"
        --cursor-row "$cursor_row"
        --cursor-col "$cursor_col"
        --cols "$COLUMNS"
        --rows "$LINES"
        --popup-key "$$"
    )
    (( is_cmd_pos )) && complete_args+=(--command-position)
    [[ -n "$command_context" ]] && complete_args+=(--command-context "$command_context")
    (( accept_single )) && complete_args+=(--accept-single)
    (( candidates_present )) && complete_args+=(--candidates-present)
    [[ -n "$shift_tab_hex" ]] && complete_args+=(--shift-tab-hex "$shift_tab_hex")
    [[ -n "$stale_hex" ]] && complete_args+=(--stale-hex "$stale_hex")
    # Under the proxy the popup is gone already, and may not have been on the
    # rows recorded here: the proxy moves it without a call into the shell.
    (( _zacrs_popup_visible && ! _zacrs_proxy )) && complete_args+=(--prev-popup-row "$_zacrs_popup_row" --prev-popup-height "$_zacrs_popup_height")
    (( reuse_visible )) && complete_args+=(--reuse-token 1)
    # As in _zacrs_send_render_header: only to a daemon that still reads one.
    [[ -n "$context_key" ]] && (( _zacrs_daemon_snapshot )) &&
        complete_args+=(--snapshot "${_zacrs_snapshot[@]}")

    local -a reply
    reply=()
    (( candidates_present )) && _zacrs_filesystem_args
    complete_args+=("${reply[@]}")
    local _zacrs_picker_cwd=""
    if (( reuse_visible )); then
        _zacrs_pin_picker_cwd "${_zacrs_popup_snapshot_cwd:-}"
    elif (( candidates_present && _zacrs_filesystem_requested )); then
        _zacrs_pin_picker_cwd "$_zacrs_filesystem_cwd"
    elif (( ! candidates_present )); then
        _zacrs_pin_picker_cwd "$PWD"
    fi
    local output
    _zacrs_popup_session_active=1
    output=$(printf '%s\nEND\n' "$candidates_str" | "$ZACRS_BIN" "${complete_args[@]}" 2>/dev/null) || {
        _zacrs_end_popup_session
        (( ${+functions[_zacrs_mark_daemon_unavailable]} )) && _zacrs_mark_daemon_unavailable
        return 1
    }
    _zacrs_end_popup_session

    local -a lines
    lines=("${(@f)output}")
    if [[ "${lines[1]:-}" == "CACHE_MISS" ]]; then
        return 2
    fi
    if [[ "${lines[1]:-}" != DONE* || "${lines[2]:-}" != APPLY* ]]; then
        (( ${+functions[_zacrs_mark_daemon_unavailable]} )) && _zacrs_mark_daemon_unavailable
        return 5
    fi
    _zacrs_keep_unread_stale "${lines[3]:-}"

    local literal_path_known=0 literal_path="" literal_suffix=""
    local result_code result_text chain=0 execute=0 restore_text="" cursor_offset="" selection_applied=0 insert_trigger=0
    _zacrs_parse_selection_reply "${lines[1]:-}" "${lines[2]:-}" || return 5
    (( result_code == 4 )) && return 4
    _zacrs_finish_popup_session
    _zacrs_apply "$prefix_len" "$result_code" "$result_text" "$chain" "$execute" "$restore_text" "$selection_applied"
    (( accept_single || result_code != 0 )) && zle reset-prompt
    return 0
}

# === Core: invoke Rust binary via coproc (blocking, for Tab) ===

_zacrs_invoke() {
    local REPLY
    # The picker draws on the terminal itself; the proxy must not draw the
    # automatic popup over it.
    (( _zacrs_proxy )) && _zacrs_proxy_report clear
    local prefix="$1" prefix_len="$2" candidates_str="$3"
    local cursor_row="$4" cursor_col="$5" accept_single="${6:-0}"
    local shift_tab_hex=""
    local is_cmd_pos=0
    local command_context=""
    if _zacrs_command_context "$LBUFFER"; then
        command_context="$REPLY"
        is_cmd_pos=$_zacrs_command_context_is_command
    fi
    local stale_hex=""
    _zacrs_encode_hex_to_REPLY "$_zacrs_cursor_stale"
    stale_hex="$REPLY"
    _zacrs_encode_hex_to_REPLY "${terminfo[kcbt]:-}"
    shift_tab_hex="$REPLY"

    local -a complete_args
    complete_args=(
        complete
        --prefix "$prefix"
        --cursor-row "$cursor_row"
        --cursor-col "$cursor_col"
        --cols "$COLUMNS"
        --rows "$LINES"
    )
    (( is_cmd_pos )) && complete_args+=(--command-position)
    [[ -n "$command_context" ]] && complete_args+=(--command-context "$command_context")
    (( accept_single )) && complete_args+=(--accept-single)
    [[ -n "$shift_tab_hex" ]] && complete_args+=(--shift-tab-hex "$shift_tab_hex")
    [[ -n "$stale_hex" ]] && complete_args+=(--stale-hex "$stale_hex")
    # As in _zacrs_invoke_daemon: not under the proxy.
    if (( _zacrs_popup_visible && ! _zacrs_proxy )); then
        complete_args+=(--prev-popup-row "$_zacrs_popup_row" --prev-popup-height "$_zacrs_popup_height")
    fi

    local -a reply
    _zacrs_filesystem_args
    complete_args+=("${reply[@]}")
    local _zacrs_picker_cwd=""
    (( _zacrs_filesystem_requested )) && _zacrs_pin_picker_cwd "$_zacrs_filesystem_cwd"
    local output
    _zacrs_popup_session_active=1
    output=$(printf '%s\nEND\n' "$candidates_str" | "$ZACRS_BIN" "${complete_args[@]}" 2>/dev/null) || {
        _zacrs_end_popup_session
        return 1
    }
    _zacrs_end_popup_session

    local -a lines
    lines=("${(@f)output}")
    if [[ "${lines[1]:-}" != DONE* || "${lines[2]:-}" != APPLY* ]]; then
        return 5
    fi
    _zacrs_keep_unread_stale "${lines[3]:-}"

    local literal_path_known=0 literal_path="" literal_suffix=""
    local result_code result_text chain=0 execute=0 restore_text="" cursor_offset="" selection_applied=0 insert_trigger=0
    _zacrs_parse_selection_reply "${lines[1]:-}" "${lines[2]:-}" || return 5
    (( result_code == 4 )) && return 1
    _zacrs_finish_popup_session
    _zacrs_apply "$prefix_len" "$result_code" "$result_text" "$chain" "$execute" "$restore_text" "$selection_applied"
    (( accept_single || result_code != 0 )) && zle reset-prompt
}

# Keys typed between a cursor position query and the terminal's reply are
# read along with the reply and kept in _zacrs_cursor_stale. A popup session
# takes them as its first input. Whatever is left when the widget is done
# goes back to ZLE. Succeeds if there were keys to queue. PENDING does not
# count queued keys, so callers that care must use this status.
_zacrs_requeue_stale() {
    [[ -n "${_zacrs_cursor_stale:-}" ]] || return 1
    zle -U "$_zacrs_cursor_stale"
    _zacrs_cursor_stale=""
}

# A second attempt in the same widget keeps the keys of the first in front.
_zacrs_query_cursor_keeping_stale() {
    local earlier="${_zacrs_cursor_stale:-}" found=0
    _zacrs_get_cursor_pos && found=1
    _zacrs_cursor_stale="$earlier$_zacrs_cursor_stale"
    (( found ))
}

# The client reports the keys its session did not consume as "UNREAD <hex>".
_zacrs_keep_unread_stale() {
    _zacrs_cursor_stale=""
    if [[ "$1" == "UNREAD "* ]]; then
        local REPLY
        _zacrs_decode_hex_to_REPLY "${1#UNREAD }"
        _zacrs_cursor_stale="$REPLY"
    fi
}

# === Shared completion helpers ===

# Choose the fallback source once native completion has produced nothing.
# Writes the caller's prefix, prefix_len and candidates_str, and expects the
# caller to have reset _zacrs_filesystem_requested. Returns 0 when the shell
# command tables supplied the candidates.
_zacrs_fallback_candidates() {
    if _zacrs_filesystem_query_current; then
        _zacrs_filesystem_requested=1
        prefix="$_zacrs_filesystem_prefix"
        prefix_len=${#_zacrs_filesystem_prefix}
        return 1
    fi
    # The tables are searched for a word that has been started, in command
    # position. The word is a pattern here, as it is to the shell.
    local word="${LBUFFER##* }"
    [[ -n "$word" ]] && _zacrs_is_cmd_pos "$LBUFFER" "$word" || return 1
    _zacrs_command_names "${word}*" ""
    [[ -n "$candidates_str" ]] || return 1
    prefix="$word"
    prefix_len=${#word}
}

# Collect candidates for the word at the cursor, for the automatic popup and
# for Tab alike: native completion, then the fallback sources.
# Caller must declare: local prefix prefix_len candidates_str
# (zsh dynamic scoping lets us write to these from here, and lets a completer
# see this function's locals, hence their names)
_zacrs_collect_candidates() {
    candidates_str=""
    _zacrs_filesystem_requested=0
    _zacrs_filesystem_valid=0
    prefix="${LBUFFER##* }"
    prefix_len=${#prefix}
    # A completer that is still being loaded returns nothing the first time.
    # When the first run returns nothing, run native completion once more
    # where that is likely: right after a chained selection, and where
    # nothing follows the last space.
    local -i _zacrs_runs=1
    { (( _zacrs_chain_retry )) || [[ -z "$prefix" ]]; } && _zacrs_runs=2
    _zacrs_chain_retry=0
    local _zacrs_fd2
    repeat $_zacrs_runs; do
        _zacrs_captured=()
        exec {_zacrs_fd2}>&2
        zle _zacrs_compsys 2>/dev/null
        exec 2>&$_zacrs_fd2 {_zacrs_fd2}>&-
        if (( _zacrs_ctx_valid )); then
            prefix="$_zacrs_ctx_prefix"
            prefix_len=$_zacrs_ctx_prefix_len
        fi
        if (( ${#_zacrs_captured} > 0 )); then
            candidates_str="${(pj:\n:)_zacrs_captured}"
            break
        fi
    done
    [[ -n "$candidates_str" ]] || _zacrs_fallback_candidates || :
    if [[ -z "$candidates_str" && ${#prefix} -ge 3 && "$prefix" != */* ]] \
        && _zacrs_is_cmd_pos "$LBUFFER" "$prefix"; then
        # Names that share the word's first character, marked for the engine
        # to match by typo.
        _zacrs_command_names "${(b)prefix[1]}*" _rescue
    fi
}

# === Popup completion widget ===

_zacrs_complete_popup() {
    {
        _zacrs_complete_with_popup
    } always {
        # Also on interrupt, so keys never leak into a later widget.
        _zacrs_requeue_stale
    }
}

_zacrs_complete_with_popup() {
    local REPLY
    local prefix="" prefix_len=0 candidates_str=""
    local reuse_visible=0 context_key=""
    local naive_prefix="${LBUFFER##* }"

    _zacrs_filesystem_requested=0
    prefix="$naive_prefix"
    prefix_len=${#naive_prefix}

    # The popup on screen belongs to this line, whoever drew it. The session
    # then replaces it in place; reusing its candidates is a separate matter.
    local -i popup_in_place=0
    if (( _zacrs_popup_visible )) && [[ "$_zacrs_popup_snapshot_lbuffer" == "$LBUFFER" ]] \
        && (( _zacrs_popup_snapshot_columns == COLUMNS && _zacrs_popup_snapshot_lines == LINES )); then
        popup_in_place=1
    fi

    # A reuse request carries the naive prefix as its filter.
    if (( _zacrs_daemon_available && _zacrs_popup_visible && _zacrs_popup_snapshot_daemon )) && _zacrs_popup_snapshot_matches_editor \
        && (( _zacrs_popup_snapshot_columns == COLUMNS )) \
        && (( _zacrs_popup_snapshot_lines == LINES )) && _zacrs_daemon_filter "$naive_prefix"; then
        reuse_visible=1
        prefix_len=$_zacrs_popup_snapshot_prefix_len
    fi

    # A Tab collects once. While it is still reusing the visible popup it has
    # not collected, and does so only when the reuse fails.
    (( reuse_visible )) || _zacrs_collect_candidates

    # Ask once per Tab, also over a visible popup: the automatic popup
    # recorded its position before Zsh drew the last key, and the session
    # redraws the word from the cursor. Without a reply, keep the visible
    # popup where it is.
    local cursor_row=0 cursor_col=0
    if ! _zacrs_query_cursor_keeping_stale && (( popup_in_place )); then
        cursor_row=$_zacrs_popup_cursor_row
        cursor_col=$_zacrs_last_render_cursor_col
    fi

    _zacrs_suppressed=0

    # Use the subprocess for file requests when the daemon serves only older
    # protocols, and for filters the daemon cannot carry.
    if (( _zacrs_daemon_available && (!_zacrs_filesystem_requested || _zacrs_daemon_filesystem) )) && _zacrs_daemon_filter "$prefix"; then
        _zacrs_current_context_key
        context_key="$REPLY"
        _zacrs_invoke_daemon "$prefix" "$prefix_len" "$candidates_str" \
            "$cursor_row" "$cursor_col" "$reuse_visible" "$context_key" 1 "$(( ! reuse_visible ))"
        local daemon_rc=$?
        if (( daemon_rc == 0 )); then
            return
        elif (( daemon_rc == 5 )); then
            _zacrs_clear_popup
            return
        elif (( daemon_rc == 4 )); then
            _zacrs_clear_popup
            zle expand-or-complete
            return
        elif (( daemon_rc == 2 )); then
            (( reuse_visible )) && _zacrs_collect_candidates
            reuse_visible=0
            if (( !_zacrs_filesystem_requested || _zacrs_daemon_filesystem )) && _zacrs_daemon_filter "$prefix"; then
                _zacrs_current_context_key
                context_key="$REPLY"
                _zacrs_invoke_daemon "$prefix" "$prefix_len" "$candidates_str" \
                    "$cursor_row" "$cursor_col" "$reuse_visible" "$context_key" 1 1
                local retry_rc=$?
                (( retry_rc == 0 )) && return
                if (( retry_rc == 5 )); then
                    _zacrs_clear_popup
                    return
                fi
            fi
        fi
    fi
    if (( reuse_visible )) && [[ -z "$candidates_str" ]] && (( ! _zacrs_filesystem_requested )); then
        _zacrs_collect_candidates
    fi
    if (( ! popup_in_place )); then
        _zacrs_clear_popup
    fi
    _zacrs_invoke "$prefix" "$prefix_len" "$candidates_str" "$cursor_row" "$cursor_col" 1 || {
        local _invoke_rc=$?
        _zacrs_clear_popup
        (( _invoke_rc == 5 )) || zle expand-or-complete
    }
}

# === Auto-trigger via line-pre-redraw hook ===

# Record everything _zacrs_auto_popup compares to decide whether a redraw
# needs work. Reads the caller's primary_editor and _zacrs_file_option_key.
_zacrs_remember_redraw_state() {
    _zacrs_prev_lbuffer="$LBUFFER"
    _zacrs_prev_buffer="$BUFFER"
    _zacrs_prev_cursor=$CURSOR
    _zacrs_prev_primary_editor=$primary_editor
    _zacrs_prev_home="${HOME:-}"
    _zacrs_prev_cwd="$PWD"
    _zacrs_prev_file_options="$_zacrs_file_option_key"
}

_zacrs_auto_popup() {
    local REPLY
    # A non-insert widget may drain the type-ahead batch. Restore the original
    # self-insert before any unchanged-buffer early return.
    (( _zacrs_self_insert_wrapped && ! _zacrs_space_enabled && PENDING == 0 )) && _zacrs_restore_self_insert

    # Context depends on both sides of the cursor and the current editor.
    local -i primary_editor=0
    local _zacrs_file_option_key
    _zacrs_file_options
    _zacrs_filesystem_editor && primary_editor=1
    if [[ "$LBUFFER" != "$_zacrs_prev_lbuffer" || "$BUFFER" != "$_zacrs_prev_buffer" ||
        $CURSOR != $_zacrs_prev_cursor || "${HOME:-}" != "$_zacrs_prev_home" ||
        "$PWD" != "$_zacrs_prev_cwd" || "$_zacrs_file_option_key" != "$_zacrs_prev_file_options" ||
        $primary_editor != $_zacrs_prev_primary_editor ]]; then
        # Defer popup clear — _zacrs_render clears it in the same write as the
        # next frame to avoid flicker.
        # Just invalidate the snapshot so Tab reuse check uses fresh data.
        _zacrs_reset_popup_snapshot
    elif (( _zacrs_popup_visible )) && [[ "$LASTWIDGET" == (.|)clear-screen ]]; then
        # The screen is being cleared, and the popup with it, though nothing
        # compared above changed: draw it again.
        :
    else
        return
    fi
    # Zsh writes a clear only in the refresh that follows this hook. Have it
    # written first: a popup drawn before it would go with the rest, and the
    # cursor would be asked for where it no longer is. The popup's old rows
    # mean nothing on the new screen; they are erased before they are
    # forgotten, for a widget of that name that clears nothing.
    if [[ "$LASTWIDGET" == (.|)clear-screen ]]; then
        _zacrs_clear_popup
        _zacrs_finish_popup_session
        zle -R
    fi
    # No popup fits in a terminal this small, so skip the cursor query,
    # candidate gathering, IPC and the type-ahead deferral. The engine makes
    # the same check (Popup::fits_terminal) and stays authoritative if the
    # limits diverge.
    if (( LINES < 4 || COLUMNS < 8 )); then
        _zacrs_remember_redraw_state
        _zacrs_clear_popup
        return
    fi
    # Type-ahead detected: skip heavy work. ZLE may consume the rest of a
    # type-ahead batch without invoking the redraw hook again; the
    # self-insert wrapper resumes on its final key.
    if (( PENDING > 0 )); then
        _zacrs_put_off_pass
        return
    fi

    _zacrs_redraw_deferred=0

    _zacrs_remember_redraw_state

    # Nothing but spaces before the cursor: no command has been started.
    [[ "$LBUFFER" != *[^[:space:]]* ]] && { _zacrs_reset_cache; _zacrs_clear_popup; return }

    # After a popup is dismissed with a space, wait for the next word to be
    # started. Nothing sets _zacrs_suppressed at present.
    local naive_prefix="${LBUFFER##* }"
    if (( _zacrs_suppressed )); then
        if [[ -n "$naive_prefix" ]]; then
            _zacrs_suppressed=0
        else
            _zacrs_clear_popup; return
        fi
    fi

    # context_key is set below when a snapshot goes with the request, which is
    # what lets the daemon store and reuse the candidates.
    local context_key="" context_home="${HOME:-}" context_cwd="$PWD"
    local context_file_options="$_zacrs_file_option_key"

    local candidates_str=""
    local prefix prefix_len
    prefix="$naive_prefix"
    prefix_len=${#naive_prefix}
    local command_context="" is_cmd_pos=0
    if _zacrs_command_context "$LBUFFER"; then
        command_context="$REPLY"
        is_cmd_pos=$_zacrs_command_context_is_command
    fi

    if (( !_zacrs_daemon_available )) && (( ${+functions[_zacrs_maybe_retry_daemon]} )); then
        _zacrs_maybe_retry_daemon
    fi
    # Under the proxy only a daemon that hands the popup over to it shows one.
    # Without such a daemon, asking where the cursor is and gathering would
    # be for nothing. One that cannot is asked again now and then: after an
    # update, one that can may have taken its place. SECONDS counts whole
    # seconds, so two of them apart is at least one second.
    if (( _zacrs_proxy && _zacrs_daemon_available && ! _zacrs_daemon_proxy_frame &&
        SECONDS >= _zacrs_capabilities_read_at + 2 )); then
        if _zacrs_ping_daemon 'ping shell'; then
            _zacrs_read_capabilities "$REPLY"
        else
            _zacrs_mark_daemon_unavailable
        fi
    fi
    if (( _zacrs_proxy && ! (_zacrs_daemon_available && _zacrs_daemon_proxy_frame) )); then
        _zacrs_clear_popup
        return
    fi
    if (( _zacrs_daemon_available )); then
        _zacrs_current_context_key
        context_key="$REPLY"
    fi

    # First ask the daemon to render from what it has stored. Whether a stored
    # set serves this prefix is its decision.
    # The position the cache probe asked for also serves the render after a
    # gather: nothing in between moves the cursor, and keys typed meanwhile
    # show up in PENDING. A resize Zsh has noticed by then asks again. It
    # notices only when the gather forks or blocks; otherwise it handles the
    # resize after this widget, erasing below the prompt, and TRAPWINCH
    # forgets the popup.
    local known_row="" known_col="" known_lines=$LINES known_columns=$COLUMNS
    if (( _zacrs_daemon_available )) && [[ -n "$context_key" ]]; then
        local cursor_row=0 cursor_col=0
        _zacrs_get_cursor_pos
        known_row=$cursor_row known_col=$cursor_col
        if _zacrs_requeue_stale; then
            # Like type-ahead: the next redraw retries with the new buffer.
            _zacrs_clear_popup
            _zacrs_prev_lbuffer=""
            return
        fi
        # No candidates are sent, so the daemon looks in its cache.
        _zacrs_daemon_send_render "$cursor_row" "$cursor_col" "$naive_prefix" "" "" "$context_key" "$is_cmd_pos" 0 "$command_context"
        local _cache_rc=$?
        if (( _cache_rc == 0 )); then
            # Served from the cache.
            local fd=$_zacrs_send_render_fd
            local tty_len=$_zacrs_parsed_tty_len
            local tty_ok=1
            _zacrs_daemon_draw_atomic $fd $tty_len $cursor_row || tty_ok=0
            if (( tty_ok )); then
                _zacrs_popup_visible=1
                _zacrs_last_render_cursor_col=$cursor_col
                _zacrs_record_popup_snapshot "$prefix_len"
            else
                _zacrs_clear_popup
                _zacrs_mark_daemon_unavailable
            fi
            exec {fd}<&-
            return
        elif (( _cache_rc == 1 )); then
            # EMPTY: the stored set has nothing for this prefix. It may be out
            # of date, so gather again below.
            :
        fi
        # 1 (EMPTY), 3 (CACHE_MISS) and 2 (daemon unavailable) all go on to
        # gather below.
    fi

    # Heavy path: compsys + gather (no cache available). The PENDING guards
    # above and below are the debounce: unlike a timestamp-only delay, they
    # guarantee that the final keypress still gets a render pass.
    _zacrs_collect_candidates

    _zacrs_should_render_candidates "$candidates_str" "$LBUFFER" "$prefix" \
        || { _zacrs_clear_popup; return }

    local -a cands
    cands=( ${(f)candidates_str} )
    cands=( ${cands:#} )
    if [[ -n "$candidates_str" && ${#cands[@]} -eq 0 ]]; then
        _zacrs_clear_popup
        return
    fi

    # Type-ahead arrived during candidate gathering: skip render.
    if (( PENDING > 0 )); then
        _zacrs_put_off_pass
        return
    fi

    # A native retry can establish a valid query under changed lookup settings.
    # Keep the snapshot under the settings actually used.
    if ! _zacrs_file_context_matches "$context_cwd" "$context_home" "$context_file_options"; then
        if (( _zacrs_daemon_available )); then
            _zacrs_current_context_key
            context_key="$REPLY"
        fi
        context_home="${HOME:-}"
        context_cwd="$PWD"
        _zacrs_file_options
        context_file_options="$_zacrs_file_option_key"
        if (( _zacrs_filesystem_requested )); then
            _zacrs_prev_home="$context_home"
            _zacrs_prev_cwd="$context_cwd"
            _zacrs_prev_file_options="$context_file_options"
        fi
    fi
    # Render, and let the daemon store the candidates.
    (( LINES == known_lines && COLUMNS == known_columns )) || known_row="" known_col=""
    _zacrs_render "$prefix" "$prefix_len" "$candidates_str" "" "$context_key" "$known_row" "$known_col"
}

# The hook dispatcher stops at the first callback that fails, so a non-zero
# status here would keep other plugins' redraw hooks from running.
_zacrs_line_pre_redraw() {
    _zacrs_auto_popup
    return 0
}

# === Widget wrappers: Enter and Ctrl-C clear the popup ===

_zacrs_accept_line() {
    local REPLY
    _zacrs_clear_popup
    local _keep_editing=0
    if (( _zacrs_edit_transport_state > 0 && _zacrs_enter_expansion )) && _zacrs_expand_command_abbreviation; then
        if [[ "$REPLY" == 0 ]]; then
            _keep_editing=1
            _zacrs_record_enter_selection
        fi
    fi
    if (( _keep_editing )); then
        # The line stays, and it is not the one that was asked about: forget
        # it, so that the redraw that follows takes it for changed.
        _zacrs_prev_lbuffer=""
    else
        _zacrs_prev_lbuffer="$LBUFFER"
    fi
    _zacrs_record_prev_editor_state "$BUFFER" $CURSOR
    _zacrs_chain_retry=0
    _zacrs_reset_cache
    zle reset-prompt
    if (( _keep_editing )); then
        zle -R
        return
    fi
    zle .accept-line
}
(( ${_zacrs_widgets_initialized:-0} )) || zle -N accept-line _zacrs_accept_line

_zacrs_send_break() {
    _zacrs_clear_popup
    _zacrs_prev_lbuffer=""
    _zacrs_reset_cache
    zle .send-break
}
(( ${_zacrs_widgets_initialized:-0} )) || zle -N send-break _zacrs_send_break

# === Terminal resize ===

TRAPWINCH() {
    # The proxy hears of the resize itself and shows the popup again.
    (( _zacrs_proxy )) && return 0
    # A popup session resizes its own popup.
    (( _zacrs_popup_session_active || ! _zacrs_popup_visible )) && return 0
    # A SIGWINCH without a new size (a multiplexer attaching, for one) makes
    # Zsh redraw nothing, and the popup is still where it was recorded.
    (( LINES == _zacrs_popup_lines && COLUMNS == _zacrs_popup_columns )) && return 0
    # Before this trap runs, Zsh redraws the line and erases everything from
    # its prompt to the bottom of the screen, the popup with it. The popup's
    # old rows may now show other lines: a terminal can move its content on
    # resize. So erase nothing and draw nothing here; forget the popup, and
    # let the next key draw it again where the terminal reports the cursor.
    _zacrs_finish_popup_session
    _zacrs_prev_lbuffer=""
}

# === Register widgets and keybindings ===

# Keep native self-insert bindings so Zsh search readers retain native input.
# Space expansion and deferred rendering share this wrapper and its lifecycle.
_zacrs_self_insert() {
    local REPLY
    if [[ "$KEYS" == ' ' ]] && \
        (( ${NUMERIC:-1} == 1 && ! ${SUFFIX_ACTIVE:-0} && _zacrs_space_enabled && _zacrs_edit_transport_state > 0 )) && \
        _zacrs_expand_command_abbreviation space; then
        # A leading cursor marker leaves LBUFFER equal to the empty redraw
        # sentinel. Clear old UI now, even if the next redraw skips work.
        _zacrs_clear_popup
        local insert_status=0
        (( REPLY )) && { zle ._zacrs_insert_delegate -w || insert_status=$?; }
        _zacrs_record_enter_selection
        _zacrs_prev_lbuffer=""
        _zacrs_reset_cache
        zle -R
        return $insert_status
    fi
    _zacrs_deferred_self_insert
}

# Disabled Space expansion keeps the original typeahead path free of Space checks.
_zacrs_deferred_self_insert() {
    local insert_status=0
    zle ._zacrs_insert_delegate -w || insert_status=$?
    if (( _zacrs_redraw_deferred && PENDING == 0 )); then
        _zacrs_redraw_deferred=0
        _zacrs_restore_self_insert
        _zacrs_prev_lbuffer=""
        _zacrs_line_pre_redraw
    fi
    return $insert_status
}
# Saved user widgets retain this function name across reloads and toggles.
# Disabled shells use the batching body without Space checks.
if (( _zacrs_space_enabled )); then
    functions[_zacrs_insert]=${functions[_zacrs_self_insert]}
    _zacrs_wrap_self_insert
else
    functions[_zacrs_insert]=${functions[_zacrs_deferred_self_insert]}
    _zacrs_restore_self_insert
fi

# Popup widget
zle -N _zacrs_complete_popup

# Default: Tab enters the Rust-owned popup session.
(( ${_zacrs_widgets_initialized:-0} )) || bindkey '^I' _zacrs_complete_popup
typeset -gi _zacrs_widgets_initialized=1

# Register fixed callbacks once. Re-registering a wrapped standard dispatcher
# can capture that same dispatcher into its own callback list and create a cycle.
# Reload only updates our functions, never dispatcher bodies or foreign aliases.
# Callbacks must return 0: the dispatcher stops at the first one that fails.
autoload -Uz add-zle-hook-widget
_zacrs_add_zle_hook() {
    local hook="zle-$1" fn="$2"
    [[ ${_zacrs_registered_hooks[$hook]:-} == 1 ]] && return 0
    if [[ ${widgets[$hook]:-} != user:azhw:$hook &&
          -n ${(k)widgets[(R)user:azhw:$hook]} ]]; then
        # Append our callback to the existing standard registry without asking
        # the helper to recapture the outer widget. The helper checks public
        # identity before duplicate membership and could create a cycle here.
        # Preserve every existing entry and the public widget verbatim.
        local -a entries
        local entry
        local -i index=0
        zstyle -a "$hook" widgets entries || entries=()
        if [[ -z ${(M)entries:#(<->:|)$fn} ]]; then
            for entry in "${entries[@]}"; do
                if [[ $entry == <->:* ]] && (( ${entry%%:*} > index )); then
                    index=${entry%%:*}
                fi
            done
            zle -N "$fn" || return
            zstyle "$hook" widgets "${entries[@]}" "$(( index + 1 )):$fn"
        fi
    else
        add-zle-hook-widget "$1" "$fn" || return
    fi
    _zacrs_registered_hooks[$hook]=1
}
typeset -gA _zacrs_registered_hooks
_zacrs_editor_line_init() {
    _zacrs_line_init
    (( _zacrs_edit_transport_state != 0 )) && _zacrs_reset_enter_selection
    return 0
}
zle -D _zacrs_abbreviation_context 2>/dev/null || true
_zacrs_add_zle_hook line-init _zacrs_editor_line_init
_zacrs_add_zle_hook line-pre-redraw _zacrs_line_pre_redraw
# A loader may run after line-init. Preserve any existing selected command.
if (( _zacrs_edit_transport_state > 0 && ! _zacrs_enter_session_initialized )) && zle; then
    _zacrs_reset_enter_selection
fi

# Invalidate daemon candidates before commands accepted by any ZLE widget.
autoload -Uz add-zsh-hook
add-zsh-hook preexec _zacrs_invalidate_candidate_cache
