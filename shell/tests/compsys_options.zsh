#!/usr/bin/env zsh

setopt errexit nounset pipefail

typeset -r test_dir=${0:A:h}
source "${test_dir:h}/_zacrs_util.zsh"
source "${test_dir:h}/_zacrs_compsys.zsh"

typeset -i failures=0

assert_file_flag() {
    local expected=$1 description=$2
    shift 2

    local actual=0
    _zacrs_compadd_has_file_flag "$@" && actual=1
    if (( actual != expected )); then
        print -u2 -r -- "not ok: ${description} (expected=${expected}, actual=${actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

assert_file_flag 1 'standalone file flag' -f candidate
assert_file_flag 1 'combined file flag' -Qf candidate
assert_file_flag 1 'multiple combined file flags' -QUf candidate
assert_file_flag 1 'file flag before attached option value' -fP/foo candidate
assert_file_flag 1 'file flag after array mode' -a -Qf array_name
assert_file_flag 1 'file flag after associative-array mode' -k -Qf array_name
assert_file_flag 1 'file flag after a separate option value' -i -foo -Qf candidate

assert_file_flag 0 'attached prefix value containing f' -P/foo candidate
assert_file_flag 0 'attached suffix value containing f' -Sfoo candidate
assert_file_flag 0 'separate ignored prefix containing f' -i -foo candidate
assert_file_flag 0 'separate ignored suffix containing f' -I -foo candidate
assert_file_flag 0 'value after combined suffix option containing f' -Qs -foo candidate
assert_file_flag 0 'candidate after option terminator' - -foo
assert_file_flag 0 'candidate after double option terminator' -- -foo

assert_array_output_flag() {
    local expected=$1 description=$2
    shift 2

    local actual=0
    _zacrs_compadd_has_array_output_flag "$@" && actual=1
    if (( actual != expected )); then
        print -u2 -r -- "not ok: ${description} (expected=${expected}, actual=${actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

assert_array_output_flag 1 'standalone capture output flag' -O matches candidate
assert_array_output_flag 1 'combined capture output flag' -QO matches candidate
assert_array_output_flag 1 'standalone display output flag' -D displays candidate
assert_array_output_flag 1 'combined display output flag' -QD displays candidate
assert_array_output_flag 1 'standalone transformed output flag' -A matches candidate
assert_array_output_flag 1 'combined transformed output flag' -QA matches candidate
assert_array_output_flag 0 'output flag after option terminator is a candidate' - -O
assert_array_output_flag 0 'option value containing O is not an output flag' -P -Output candidate
assert_array_output_flag 0 'option value containing A is not an output flag' -P -Array candidate

assert_group() {
    local expected=$1 description=$2
    shift 2

    local REPLY
    local -a reply
    _zacrs_compadd_group "$@"
    # The group key, then the order column.
    local actual="$REPLY|${reply[1]}"
    if [[ "$actual" != "$expected" ]]; then
        print -u2 -r -- "not ok: ${description} (expected=${(qqq)expected}, actual=${(qqq)actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

assert_group 'J::|' 'no group is the default sorted group' - b a
assert_group 'J:commands:|' 'sorted group' -J commands - b a
assert_group 'V:commands:keep|keep' 'unsorted group' -V commands - b a
assert_group 'V:commands:keep|keep' 'unsorted group in a flag cluster' -QV commands - b a
assert_group 'J:files:|' 'attached group name' -Jfiles - b a
assert_group 'J:commands:keep|keep' 'nosort order is a distinct group' -J commands -o nosort - b a
assert_group 'J::keep|keep' 'nosort among several orders' -o match,nosort - b a
assert_group 'J::keep|keep' 'attached nosort order' -onosort - b a
assert_group 'J::numeric|numeric' 'numeric order' -o numeric - 10 9
assert_group 'J::reverse|reverse' 'reverse order' -o reverse - a b
assert_group 'J::numeric,reverse|numeric,reverse' 'numeric reverse order' -o reverse,numeric - 9 10
assert_group 'V:recent:keep|keep' 'unsorted group wins over numeric order' -o numeric -V recent - 2 1
assert_group 'J::numeric|numeric' 'only the first order applies' -o numeric -o nosort - 10 9
assert_group 'V:recent:keep|keep' 'a later order word is consumed' -o numeric -o nosort -V recent - 2 1
assert_group 'J::|' 'a word that is not an order list is a match' -o nosorted b a
assert_group 'J::|' 'option value containing V is not a group flag' -P -V - b a
assert_group 'J::|' 'options end at the first match' foo -V bar
assert_group 'J::|' 'candidate after option terminator is not a flag' - -V b a

assert_render_gate() {
    local expected=$1 candidates=$2 buffer=$3 prefix=$4 description=$5
    local actual=0
    _zacrs_should_render_candidates "$candidates" "$buffer" "$prefix" && actual=1
    if (( actual != expected )); then
        print -u2 -r -- "not ok: ${description} (expected=${expected}, actual=${actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

assert_render_gate 1 '' gpo gpo 'command position reaches configured abbreviations without shell candidates'
assert_render_gate 1 '' 'git gpo' gpo 'argument position reaches configured abbreviations without shell candidates'
assert_render_gate 1 $'git\tcommand\tcommand' 'git gpo' gpo 'shell candidates render in argument position'

assert_command_context() {
    local expected=$1 buffer=$2 description=$3 HOME=/test/home
    local actual=""
    if _zacrs_command_context "$buffer"; then
        actual="$REPLY"
    fi
    if [[ "$actual" != "$expected" ]]; then
        print -u2 -r -- "not ok: ${description} (expected=${expected}, actual=${actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

assert_command_context 'cargo test nu' 'cargo    test  nu' 'command context normalizes spaces'
assert_command_context 'cargo test nu' 'echo ok | cargo test nu' 'command context starts after pipe'
assert_command_context 'cargo null' 'sleep 1 & cargo null' 'command context starts after background separator'
assert_command_context 'cargo null' 'echo ok |& cargo null' 'command context starts after stderr pipe'
assert_command_context 'git add ' 'cd repo && git add ' 'command context preserves a new argument slot'
assert_command_context 'printf %s | nu' "printf '%s' '|' nu" 'quoted separator stays in command context'

_zacrs_command_context 'sleep 1 & cargo'
(( _zacrs_command_context_is_command == 1 )) || {
    print -u2 -r -- 'not ok: first word after background separator is command position'
    (( ++failures ))
}
_zacrs_command_context 'echo ok |& cargo'
(( _zacrs_command_context_is_command == 1 )) || {
    print -u2 -r -- 'not ok: first word after stderr pipe is command position'
    (( ++failures ))
}

typeset -gi _zacrs_daemon_snapshot=1
typeset -ga _zacrs_snapshot=()
typeset -g _zacrs_snapshot_frame=""
assert_snapshot() {
    local expected=$1 buffer=$2 description=$3 HOME=/test/home RBUFFER=''
    LBUFFER="$buffer"
    _zacrs_current_context_key
    local actual="$REPLY"
    [[ -z "$REPLY" ]] || actual="${(j:|:)_zacrs_snapshot}"
    if [[ "$actual" != "$expected" ]]; then
        print -u2 -r -- "not ok: ${description} (expected=${(qqq)expected}, actual=${(qqq)actual})"
        (( ++failures ))
    else
        print -r -- "ok: ${description}"
    fi
}

typeset -gi _zacrs_candidate_cache_generation=42
_zacrs_file_options
assert_snapshot '' 'git' 'the first word has no snapshot to probe the cache with'
# The values go out as they are: nothing is escaped.
assert_snapshot \
    "${$}|42|${PWD}|/test/home|$_zacrs_file_option_key|git add:foo%bar baz|" \
    'git add:foo%bar baz' \
    'the snapshot carries the session and the raw values, unescaped'
# Tab passes the fields as arguments, which cannot carry these.
assert_snapshot '' "git add ${(l:20000::x:):-}" 'a line too long for an argument sends no snapshot'
assert_snapshot '' $'git add a\0b' 'a line with a NUL sends no snapshot'
(
    HOME=$'/test/ho\0me' LBUFFER='git add '
    _zacrs_current_context_key
    [[ -z "$REPLY" ]] || { print -u2 -r -- 'not ok: a home with a NUL sent a snapshot'; exit 1; }
    print -r -- 'ok: a home with a NUL sends no snapshot'
) || (( ++failures ))
_zacrs_daemon_snapshot=0
assert_snapshot '' 'git add ' 'a daemon that does not read snapshots gets none'

(( failures == 0 ))
