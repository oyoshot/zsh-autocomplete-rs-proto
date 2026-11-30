#!/usr/bin/env zsh

set -eu

typeset test_dir="${0:A:h}"

# Stub shell integration so the test does not depend on a terminal or contact
# an already-running daemon. The socket module "loads", and every connection
# is recorded and refused.
zle() { :; }
bindkey() { :; }
zmodload() { return 0; }
autoload() { :; }
add-zle-hook-widget() { :; }
add-zsh-hook() { :; }
typeset -gi connections=0
zsocket() { (( ++connections )); return 1; }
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

typeset new='OK enter_expansion=1 edit_context=2 filesystem=2 snapshot=1 space_expansion=0 100'
typeset old='OK filesystem=2 100'

_zacrs_read_capabilities "$new"
assert_equal 1 "$_zacrs_daemon_edit" 'a handshake that names abbreviation requests is read'
_zacrs_read_capabilities "$old"
assert_equal 0 "$_zacrs_daemon_edit" 'a later handshake without them replaces it'
_zacrs_read_capabilities "$new"
_zacrs_mark_daemon_unavailable
assert_equal 0 "$_zacrs_daemon_edit" 'a failed request forgets it with the other capabilities'

# A daemon that knew abbreviation requests was replaced by one that does not:
# a popup request failed, and the handshake that followed named none.
_zacrs_edit_transport_state=1
_zacrs_daemon_available=1
_zacrs_read_capabilities "$old"
connections=0
typeset _zacrs_abbreviation_header='' _zacrs_abbreviation_apply=''
typeset -i request_status=0
_zacrs_abbreviation_request reset || request_status=$?
assert_equal 1 "$request_status" 'no abbreviation request is made of a daemon that did not name them'
assert_equal 0 "$connections" 'and the daemon is not contacted'
assert_equal -2 "$_zacrs_edit_transport_state" 'the next new line asks the daemon again'
assert_equal 1 "$_zacrs_daemon_available" 'the daemon stays in use for popups'

# At the next new line the daemon is asked again. While it still names no
# abbreviation requests, expansion stays off and the question stays open; once
# it does, expansion is back.
_zacrs_command_editor() { return 0; }
# Not "handshake": the function under test has a local of that name.
typeset daemon_says="$old"
_zacrs_ping_daemon() { REPLY="$daemon_says"; }
connections=0
_zacrs_reset_enter_selection
assert_equal -2 "$_zacrs_edit_transport_state" 'a daemon that still does not know them leaves the question open'
assert_equal 0 "$connections" 'and is sent no abbreviation request'
daemon_says="$new"
_zacrs_reset_enter_selection
# The stand-in socket refuses the request, so only the attempt shows.
assert_equal 1 "$connections" 'a daemon that knows them again is sent the request that starts a session'

# With the capability, the request goes out.
_zacrs_edit_transport_state=1
_zacrs_daemon_available=1
_zacrs_read_capabilities "$new"
connections=0
_zacrs_abbreviation_request reset || :
assert_equal 1 "$connections" 'a daemon that named them is contacted'

(( failures == 0 ))
