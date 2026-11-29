#!/usr/bin/env zsh

set -eu

typeset test_dir="${0:A:h}"

# Stub shell integration so the test does not depend on a terminal or contact
# an already-running daemon.
zle() { :; }
bindkey() { :; }
zmodload() { return 1; }
autoload() { :; }
add-zle-hook-widget() { :; }
typeset -gi preexec_registered=0
add-zsh-hook() {
    [[ "$1:$2" == 'preexec:_zacrs_invalidate_candidate_cache' ]] \
        && preexec_registered=1
}
ZACRS_BIN=false
source "${test_dir:h}/zsh-autocomplete-rs.plugin.zsh" || true
# The identity of the snapshot the adapter would send to a daemon that reads
# snapshots: empty when it would send none, and different whenever any
# recorded fact differs.
_test_snapshot_key() {
    local _zacrs_daemon_snapshot=1
    _zacrs_current_context_key
    [[ -z "$REPLY" ]] || REPLY="${(j:|:)${(@qqq)_zacrs_snapshot}}"
}

if (( ! preexec_registered )); then
    print -u2 -r -- 'not ok: candidate cache invalidation is not registered for preexec'
    return 1
fi

LBUFFER='git add '
_test_snapshot_key
typeset first_key="$REPLY"

_zacrs_invalidate_candidate_cache

LBUFFER='git add '
_test_snapshot_key
typeset second_key="$REPLY"

if [[ "$first_key" == "$second_key" ]]; then
    print -u2 -r -- "not ok: preexec reused candidate cache key ($first_key)"
    return 1
fi

# Only the editing session differs between the two.
if [[ "${first_key#*|*|}" != "${second_key#*|*|}" ]]; then
    print -u2 -r -- "not ok: stable PWD/lbase context changed"
    return 1
fi

print -r -- 'ok: preexec changes candidate cache key'

# Exercise the production render writer with a regular-file transport. EOF is
# the deliberate response. The fields must arrive as the bytes they are: the
# header stays one line whatever they hold, and nothing is escaped.
typeset capture="$(mktemp "${TMPDIR:-/tmp}/zacrs-header.XXXXXX")"
trap 'rm -f -- "$capture"' EXIT
zsocket() { exec {REPLY}<> "$capture"; }
COLUMNS=80 LINES=24
check_snapshot_request() {
    local HOME=$'/home/with\vvertical\xc2\xa0space' LBUFFER='probe x'
    local RBUFFER=$'literal\\n\\c\t\n\v\f\r \xc2\x85\xc2\xa0\xe3\x80\x80 % : END'
    local CURSOR=7 code=0 field expected
    local _zacrs_daemon_snapshot=1
    _zacrs_current_context_key
    [[ "$REPLY" == 1 ]] || return 1
    : > "$capture"
    _zacrs_daemon_send_render 2 1 x '' '' "$REPLY" 0 0 || code=$?
    [[ $code == 2 ]] || return 1
    local _zacrs_file_option_key
    _zacrs_file_options
    expected="render+snapshot 2 1 80 24 popup_key=$$"$'\n'
    for field in "$$" "${_zacrs_candidate_cache_generation:-0}" "$PWD" "$HOME" \
        "$_zacrs_file_option_key" "$LBUFFER" "$RBUFFER"; do
        () { local LC_ALL=C; expected+="${#field}"$'\n'"$field"$'\n'; }
    done
    expected+=$'x\nEND\n'
    [[ "$(<"$capture")"$'\n' == "$expected" ]] || return 1
    # The daemon was replaced by one that does not read snapshots after this
    # one was recorded: the request already decided on goes out without it.
    _zacrs_daemon_snapshot=0
    : > "$capture"
    _zacrs_daemon_send_render 2 1 x '' '' 1 0 0 || code=$?
    [[ "$(<"$capture")" == "render 2 1 80 24 popup_key=$$"$'\nx\nEND' ]] || return 1
    # And none is recorded for such a daemon, nor a key in its place.
    _zacrs_current_context_key
    [[ -z "$REPLY" ]] || return 1
}
for context_locale in C C.UTF-8; do
    if ! LC_ALL="$context_locale" check_snapshot_request; then
        print -u2 -r -- "not ok: snapshot request LC_ALL=$context_locale"
        return 1
    fi
    print -r -- "ok: snapshot fields are sent as raw bytes LC_ALL=$context_locale"
done
