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

typeset real_ping="$functions[_zacrs_ping_daemon]"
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
    _zacrs_proxy_key=k3y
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
    # A second word, so that a stored set would be looked for first.
    typeset -a called
    typeset -i pings=0
    typeset daemon_says
    _zacrs_get_cursor_pos() { called+=(cursor); }
    _zacrs_collect_candidates() { called+=(gather); return 1; }
    _zacrs_clear_popup() { called+=(clear); }
    _zacrs_ping_daemon() { (( ++pings )); REPLY=$daemon_says; }
    auto_popup() {
        # The adapter is not written for ERR_EXIT.
        setopt localoptions noerrexit
        called=()
        LBUFFER='git a' BUFFER='git a' RBUFFER='' CURSOR=5 PENDING=0 LASTWIDGET=self-insert LINES=24 COLUMNS=80
        _zacrs_prev_lbuffer=''
        _zacrs_auto_popup
    }
    daemon_says=$old
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$old"
    _zacrs_daemon_next_retry=0
    auto_popup
    assert_equal clear "${called[*]}" 'under the proxy, a daemon that cannot hand the popup over is not worth asking or gathering for'
    assert_equal 1 "$pings" 'it is asked again what it can do'
    auto_popup
    assert_equal 1 "$pings" 'but not again within the second'
    # A second later, one that can has taken its place.
    daemon_says=$new
    _zacrs_daemon_next_retry=$(( SECONDS ))
    auto_popup
    assert_equal 2 "$pings" 'a second later it is asked again'
    assert_equal cursor "${called[1]:-}" 'and one that can now is worth asking where the cursor is for'
    _zacrs_mark_daemon_unavailable
    _zacrs_daemon_next_retry=$(( SECONDS + 60 ))
    auto_popup
    assert_equal clear "${called[*]}" 'no daemon is not worth it either'
    unfunction _zacrs_get_cursor_pos _zacrs_collect_candidates _zacrs_clear_popup
    functions[_zacrs_ping_daemon]=$real_ping

    _zacrs_proxy=0
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$new"
    render_status
    assert_equal 'render 3 5 '"$COLUMNS $LINES"' command_position=1 candidates_present=1 popup_key='"$$" \
        "${${(f)"$(<"$sent")"}[1]}" 'without the proxy, the request names none'
} always {
    rm -f -- "$sent"
}

# A daemon that does not know the proxy's key took the socket over after a
# handshake with one that did. It answers with the frame as it is, which the
# adapter must not write. A real socket, and a stand-in that answers every
# render with the header in the file $3 and a frame.
unfunction zsocket zmodload
zmodload zsh/net/socket
# A short path: a socket's must fit in 108 bytes.
typeset socket_dir="$(mktemp -d /tmp/zx.XXXXXX)"
_zacrs_socket_path="$socket_dir/s"
print -r -- 'OK popup_row=2 popup_height=1 cursor_row=1 tty_len=5' > "$socket_dir/header"
zsh -fc '
    zmodload zsh/net/socket
    zsocket -l "$1"; integer listener=$REPLY client
    : > "$2"
    while zsocket -a $listener; do
        client=$REPLY
        IFS= read -r -u $client line
        print -r -- "${line%% *}" >> "$2"
        while [[ "$line" != END ]] && IFS= read -r -u $client line; do :; done
        print -r -u $client -- "$(<"$3")"
        print -rn -u $client -- hello
        exec {client}>&-
    done
' zsh "$_zacrs_socket_path" "$socket_dir/started" "$socket_dir/header" &!
typeset -i server=$!
{
    typeset -i waited=0
    while [[ ! -e "$socket_dir/started" ]]; do
        (( ++waited <= 500 )) || { print -u2 -r -- 'not ok: the stand-in daemon did not start'; exit 1; }
        sleep 0.01
    done
    _zacrs_proxy=1
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$new"
    render_status
    assert_equal 2 "$REPLY" 'a frame the daemon did not say it handed over is not drawn'
    assert_equal render "$(<"$socket_dir/started")" 'though the daemon answered'
    assert_equal 0 "$_zacrs_daemon_available" 'and the daemon is asked again what it can do'
    print -r -- 'OK popup_row=2 popup_height=1 cursor_row=1 proxy_frame=1 tty_len=5' > "$socket_dir/header"
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$new"
    render_status
    assert_equal 0 "$REPLY" 'one it says it handed over is'
    exec {_zacrs_send_render_fd}<&-
} always {
    kill $server 2>/dev/null || :
    rm -rf -- "$socket_dir"
}

(( failures == 0 ))
