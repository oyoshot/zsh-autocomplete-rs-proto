#!/usr/bin/env zsh

# Under the proxy (issue #246) the daemon hands a popup over to it, which a
# daemon names in its handshake as proxy_frame=1. One that does not would
# send a frame the adapter could only write as it is, and the proxy would take
# it for the shell's own output.

set -eu

typeset test_dir="${0:A:h}"

# Stub shell integration so the test does not depend on a terminal or contact
# an already-running daemon. Every connection is recorded and opens a file
# that keeps what is written to it and answers nothing.
zle() { :; }
bindkey() { :; }
zmodload() { return 0; }
autoload() { :; }
add-zle-hook-widget() { :; }
add-zsh-hook() { :; }
typeset -gi connections=0
typeset sent="${TMPDIR:-/tmp}/zacrs-proxy-capability.$$"
zsocket() {
    (( ++connections ))
    : > "$sent"
    exec {REPLY}<>"$sent"
}
ZACRS_BIN=false
source "${test_dir:h}/zsh-autocomplete-rs.plugin.zsh" || true

typeset -i failures=0
assert_equal() {
    local expected="$1" actual="$2" description="$3"
    if [[ "$actual" != "$expected" ]]; then
        print -u2 -r -- "not ok: ${description} (expected=${(qqq)expected}, actual=${(qqq)actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

typeset new='OK enter_expansion=1 edit_context=2 filesystem=2 proxy_frame=1 snapshot=1 space_expansion=0'
typeset old='OK enter_expansion=1 edit_context=2 filesystem=2 snapshot=1 space_expansion=0'

render_status() {
    local -i rc=0
    _zacrs_daemon_send_render 3 5 gi $'git\tcommand\tcommand' '' '' 1 1 '' || rc=$?
    REPLY=$rc
}

{
    _zacrs_read_capabilities "$new"
    assert_equal 1 "$_zacrs_daemon_proxy_frame" 'a handshake that names handing a popup over is read'
    _zacrs_read_capabilities "$old"
    assert_equal 0 "$_zacrs_daemon_proxy_frame" 'a later handshake without it replaces it'
    _zacrs_read_capabilities "$new"
    _zacrs_mark_daemon_unavailable
    assert_equal 0 "$_zacrs_daemon_proxy_frame" 'a failed request forgets it with the other capabilities'

    _zacrs_proxy=1
    ZACRS_PROXY_KEY=k3y
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$old"
    connections=0
    render_status
    assert_equal 1 "$REPLY" 'under the proxy, a daemon that cannot hand the popup over shows none'
    assert_equal 0 "$connections" 'and is not asked'

    _zacrs_read_capabilities "$new"
    render_status
    assert_equal 1 "$connections" 'one that can is asked'
    assert_equal 'render 3 5 '"$COLUMNS $LINES"' command_position=1 candidates_present=1 popup_key='"$$"' proxy_key=k3y' \
        "${${(f)"$(<"$sent")"}[1]}" 'with the key of the proxy to hand it to'

    # The automatic popup stops before it asks where the cursor is or
    # gathers, with a daemon that cannot hand the popup over and with none.
    typeset -a called
    _zacrs_get_cursor_pos() { called+=(cursor); }
    _zacrs_collect_candidates() { called+=(gather); return 1; }
    _zacrs_clear_popup() { called+=(clear); }
    auto_popup() {
        # The adapter is not written for ERR_EXIT.
        setopt localoptions noerrexit
        called=()
        LBUFFER=gi BUFFER=gi RBUFFER='' CURSOR=2 PENDING=0 LASTWIDGET=self-insert LINES=24 COLUMNS=80
        _zacrs_prev_lbuffer=''
        _zacrs_auto_popup
    }
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$old"
    auto_popup
    assert_equal clear "${called[*]}" 'under the proxy, a daemon that cannot hand the popup over is not worth gathering for'
    _zacrs_mark_daemon_unavailable
    _zacrs_daemon_next_retry=$(( SECONDS + 60 ))
    auto_popup
    assert_equal clear "${called[*]}" 'nor is no daemon'
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$new"
    auto_popup
    # The first word has no stored set to look in, so it gathers first.
    assert_equal gather "${called[1]:-}" 'a daemon that can is worth gathering for'
    unfunction _zacrs_get_cursor_pos _zacrs_collect_candidates _zacrs_clear_popup

    _zacrs_proxy=0
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$new"
    render_status
    assert_equal 'render 3 5 '"$COLUMNS $LINES"' command_position=1 candidates_present=1 popup_key='"$$" \
        "${${(f)"$(<"$sent")"}[1]}" 'without the proxy, the request names none'
} always {
    rm -f -- "$sent"
}

(( failures == 0 ))
