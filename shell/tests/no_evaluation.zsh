#!/usr/bin/env zsh

# Part of rule 7 of docs/adapter-contract.md (the adapter never evaluates text
# it is given): its sources use no `eval` and no `(e)` expansion flag outside
# comments.

set -eu
setopt extended_glob

typeset test_dir="${0:A:h}"
typeset matches
typeset -i grep_status=0
matches="$(grep -nE '(^|[^[:alnum:]_-])eval([^[:alnum:]_-]|$)|\$\{\([^)]*e[^)]*\)' "${test_dir:h}"/*.zsh)" || grep_status=$?
(( grep_status <= 1 )) || { print -u2 -r -- 'not ok: the adapter sources could not be read'; exit 1; }
typeset -a hits
hits=( ${${(f)matches}:#[^:]##:[0-9]##:[[:space:]]#\#*} )
if (( ${#hits} )); then
    print -u2 -r -- 'not ok: the adapter uses eval or an (e) flag'
    print -u2 -rl -- $hits
    exit 1
fi
print -r -- 'ok: the adapter uses no eval and no (e) flag'
