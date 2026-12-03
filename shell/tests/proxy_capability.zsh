#!/usr/bin/env zsh

# Under the proxy (issue #246) the daemon hands a popup over to it, which a
# daemon names in its handshake as proxy_frame=2 and in its reply as
# handed_over=1. One that does not would send a frame the adapter could only
# write as it is, and the proxy would take it for the shell's own output.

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
typeset new='OK enter_expansion=1 edit_context=2 filesystem=2 proxy_frame=2 snapshot=1 space_expansion=0'
typeset old='OK enter_expansion=1 edit_context=2 filesystem=2 snapshot=1 space_expansion=0'
# A daemon of a revision that framed without saying so in its reply.
typeset interim='OK enter_expansion=1 edit_context=2 filesystem=2 proxy_frame=1 snapshot=1 space_expansion=0'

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
    _zacrs_read_capabilities "$interim"
    assert_equal 0 "$_zacrs_daemon_proxy_frame" 'as does one of the revision that did not say so in its reply'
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
    typeset -a called asked
    typeset daemon_says
    _zacrs_get_cursor_pos() { called+=(cursor); }
    _zacrs_collect_candidates() { called+=(gather); return 1; }
    _zacrs_clear_popup() { called+=(clear); }
    _zacrs_ping_daemon() { asked+=("${*:-both}"); REPLY=$daemon_says; }
    auto_popup() {
        # The adapter is not written for ERR_EXIT.
        setopt localoptions noerrexit
        called=() asked=()
        LBUFFER='git a' BUFFER='git a' RBUFFER='' CURSOR=5 PENDING=0 LASTWIDGET=self-insert LINES=24 COLUMNS=80
        _zacrs_prev_lbuffer=''
        _zacrs_auto_popup
    }
    daemon_says=$old
    _zacrs_daemon_available=1
    _zacrs_read_capabilities "$old"
    auto_popup
    assert_equal clear "${called[*]}" 'under the proxy, a daemon that cannot hand the popup over is not worth asking or gathering for'
    assert_equal '' "${asked[*]}" 'nor asked again what it can do right after it said'
    _zacrs_capabilities_read_at=$(( SECONDS - 2 ))
    auto_popup
    assert_equal 'ping shell' "${(j:,:)asked}" 'two seconds of the clock later, it is asked once'
    auto_popup
    assert_equal '' "${asked[*]}" 'and not again straight after'
    # One that can has taken its place.
    daemon_says=$new
    _zacrs_capabilities_read_at=$(( SECONDS - 2 ))
    auto_popup
    assert_equal 'ping shell' "${(j:,:)asked}" 'the next time it is asked'
    assert_equal cursor "${called[1]:-}" 'one that can now is worth asking where the cursor is for'
    # The daemon went and came back as one that cannot: the handshake that
    # finds it is the only question in that pass.
    daemon_says=$old
    _zacrs_mark_daemon_unavailable
    _zacrs_daemon_next_retry=0
    auto_popup
    assert_equal both "${(j:,:)asked}" 'a daemon found again is asked once'
    assert_equal clear "${called[*]}" 'and shows no popup if it cannot hand it over'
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
# render with the header in the file $3 and a frame. The socket's path is
# relative, as one must fit in 108 bytes.
unfunction zsocket zmodload
zmodload zsh/net/socket
typeset socket_dir="$(mktemp -d "${TMPDIR:-/tmp}/zx.XXXXXX")"
cd -- "$socket_dir"
_zacrs_socket_path=s
print -r -- 'OK popup_row=2 popup_height=1 cursor_row=1 tty_len=5' > header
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
' zsh s started header &!
typeset -i server=$!
{
    typeset -i waited=0
    while [[ ! -e started ]] && (( ++waited <= 500 )); do
        sleep 0.01
    done
    if [[ ! -e started ]]; then
        print -u2 -r -- 'not ok: the stand-in daemon did not start'
        (( ++failures ))
    else
        _zacrs_proxy=1
        _zacrs_daemon_available=1
        _zacrs_read_capabilities "$new"
        render_status
        assert_equal 2 "$REPLY" 'a frame the daemon did not say it handed over is not drawn'
        assert_equal render "$(<started)" 'though the daemon answered'
        assert_equal 0 "$_zacrs_daemon_available" 'and the daemon is asked again what it can do'
        for said in proxy_frame=1 handed_over=2 handed_over=10; do
            print -r -- "OK popup_row=2 popup_height=1 cursor_row=1 $said tty_len=5" > header
            _zacrs_daemon_available=1
            _zacrs_read_capabilities "$new"
            render_status
            assert_equal 2 "$REPLY" "nor one that says only $said"
        done
        print -r -- 'OK popup_row=2 popup_height=1 cursor_row=1 handed_over=1 tty_len=5' > header
        _zacrs_daemon_available=1
        _zacrs_read_capabilities "$new"
        render_status
        assert_equal 0 "$REPLY" 'one it says it handed over is'
        exec {_zacrs_send_render_fd}<&-
    fi
} always {
    kill $server 2>/dev/null || :
    cd /
    rm -rf -- "$socket_dir"
}

(( failures == 0 ))
