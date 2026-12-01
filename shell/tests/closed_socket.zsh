#!/usr/bin/env zsh

set -eu

typeset test_dir="${0:A:h}"

# Stub shell integration so the test does not depend on a terminal or contact
# an already-running daemon.
zle() { :; }
bindkey() { :; }
zmodload() { return 0; }
autoload() { :; }
add-zle-hook-widget() { :; }
add-zsh-hook() { :; }
zsocket() { return 1; }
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

# A daemon that closes the connection after the first line of a request, as
# one does that does not know the verb. The rest of the request is larger than
# a socket buffer, so the adapter is still writing when the connection goes.
# An interactive shell is not ended by a write to a closed connection.
trap '' PIPE
unfunction zsocket zmodload
zmodload zsh/net/socket
typeset socket_dir="$(mktemp -d /tmp/zx.XXXXXX)"
_zacrs_socket_path="$socket_dir/s"
zsh -fc '
    zmodload zsh/net/socket
    zsocket -l "$1"; integer listener=$REPLY client
    : > "$2"
    while zsocket -a $listener; do
        client=$REPLY
        IFS= read -r -u $client line
        print -r -- "$line" >> "$2"
        exec {client}>&-
    done
' zsh "$_zacrs_socket_path" "$socket_dir/log" &!
typeset -i server=$!
# Not an always block, which an exit inside it would skip.
trap 'kill $server 2>/dev/null; rm -rf -- "$socket_dir"' EXIT
{
    typeset -i waited=0
    while [[ ! -e "$socket_dir/log" ]]; do
        (( ++waited <= 500 )) || { print -u2 -r -- 'not ok: the stand-in daemon did not start'; exit 1; }
        sleep 0.01
    done
    typeset large="${(l:900000::x:):-}"
    typeset -i request_status=0

    _zacrs_daemon_available=1
    _zacrs_daemon_send_render 1 1 x "$large" 2> "$socket_dir/render.err" || request_status=$?
    assert_equal 2 "$request_status" 'a popup request the daemon hangs up on is a transport failure'
    assert_equal '' "$(<"$socket_dir/render.err")" 'and writes nothing to the terminal'
    assert_equal 0 "$_zacrs_daemon_available" 'the daemon is asked again before it is used'

    _zacrs_daemon_available=1
    _zacrs_daemon_edit=1
    _zacrs_edit_transport_state=1
    typeset _zacrs_abbreviation_header='' _zacrs_abbreviation_apply=''
    request_status=0
    _zacrs_abbreviation_request accept "$large" 2> "$socket_dir/edit.err" || request_status=$?
    assert_equal 1 "$request_status" 'an abbreviation request the daemon hangs up on fails'
    assert_equal '' "$(<"$socket_dir/edit.err")" 'and writes nothing to the terminal'
}

(( failures == 0 ))
