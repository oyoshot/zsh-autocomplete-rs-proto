#!/usr/bin/env zsh
# A configuration that never runs compinit leaves compsys to the adapter. Later
# shells must find completion functions added to $fpath after the first dump,
# and the adapter must leave the user's $fpath as it is.

set -eu

zmodload zsh/zpty

typeset test_dir="${0:A:h}"
typeset tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/zacrs-compinit-fallback.XXXXXX")"
trap 'zpty -d 2>/dev/null || true; rm -rf -- "$tmp_dir"' EXIT

export ZACRS_FALLBACK_UTIL="${test_dir:h}/_zacrs_util.zsh"
export ZACRS_FALLBACK_COMPSYS="${test_dir:h}/_zacrs_compsys.zsh"
export ZACRS_FALLBACK_MARKER="$tmp_dir/marker"
export ZACRS_FALLBACK_FUNCTIONS="$tmp_dir/functions"
export ZACRS_FALLBACK_UNSAFE="$tmp_dir/unsafe"
# The adapter's default dump path, not one the user chose.
export XDG_CACHE_HOME="$tmp_dir/cache"
unset ZSH_COMPDUMP
typeset dump="$XDG_CACHE_HOME/zsh/compdump"

mkdir -p "$tmp_dir/zdotdir" "$ZACRS_FALLBACK_FUNCTIONS" "$XDG_CACHE_HOME/zsh"

add_completion() {
    local dir=$1 command=$2
    print -rl -- "#compdef $command" "compadd -- $command-candidate" > "$dir/_$command"
}

cat > "$tmp_dir/zdotdir/.zshrc" <<'EOF'
fpath=("$ZACRS_FALLBACK_UNSAFE" "$ZACRS_FALLBACK_FUNCTIONS" $fpath)
typeset -g fallback_fpath="${(j.:.)fpath}"
source "$ZACRS_FALLBACK_UTIL"
source "$ZACRS_FALLBACK_COMPSYS"
# TEMPORARY: macOS CI diagnosis.
ZACRS_DEBUG=1 ZACRS_LOG="$ZACRS_FALLBACK_MARKER.debug"
TRAPUSR1() {
    print -rl -- "funcstack: ${funcstack[*]}" "functrace: ${functrace[*]}" \
        "funcfiletrace: ${funcfiletrace[*]}" >> "$ZACRS_FALLBACK_MARKER.trace"
}

# Collect the way the adapter does: from an ordinary widget, stderr discarded.
# A changed $fpath shows up in the result.
_zacrs_fallback_capture() {
    local fd tab=$'\t' zle_status=0
    print -r -- started > "$ZACRS_FALLBACK_MARKER"
    exec {fd}>&2
    zle _zacrs_compsys 2>"$ZACRS_FALLBACK_MARKER.err" || zle_status=$?
    exec 2>&$fd {fd}>&-
    print -rl -- "zle status: $zle_status" "zsh: $ZSH_VERSION ${ZSH_PATCHLEVEL-} $ZSH_ARGZERO" \
        "main_complete: $+functions[_main_complete] comp_setup: ${+_comp_setup}" \
        "comps: ${#_comps} zacrsold: ${_comps[zacrsold]-unset} dumpfile: ${_comp_dumpfile-unset}" \
        "fpath: $fpath" "keymap: $KEYMAP widget: $WIDGET" > "$ZACRS_FALLBACK_MARKER.diag"
    local -a result=("${_zacrs_captured[@]%%$tab*}")
    [[ "${(j.:.)fpath}" == "$fallback_fpath" ]] || result+=("fpath changed: ${(j.:.)fpath}")
    print -rl -- "${result[@]}" > "$ZACRS_FALLBACK_MARKER"
}
zle -N _zacrs_fallback_capture
bindkey -M emacs "^T" _zacrs_fallback_capture
bindkey -M viins "^T" _zacrs_fallback_capture
PROMPT="READY> "
RPROMPT=""
EOF

# Complete `$command ` in a fresh shell and compare the captured candidates.
run_session() {
    local command=$1 expected=$2 description=$3
    : > "$ZACRS_FALLBACK_MARKER"
    ZDOTDIR="$tmp_dir/zdotdir" zpty -b zacrs_compinit_fallback zsh -d

    local output="" chunk="" i
    for (( i = 0; i < 500; i++ )); do
        zpty -r -t zacrs_compinit_fallback chunk 2>/dev/null && output+="$chunk"
        [[ "$output" == *"READY> "* ]] && break
        sleep 0.01
    done
    if [[ "$output" != *"READY> "* ]]; then
        print -u2 -r -- "not ok: child zsh did not become ready for $description"
        print -u2 -r -- "pty: ${(qqq)output}"
        return 1
    fi

    zpty -w -n zacrs_compinit_fallback "$command "$'\x14'
    for (( i = 0; i < 500; i++ )); do
        [[ "$(<"$ZACRS_FALLBACK_MARKER")" == "$expected" ]] && break
        sleep 0.01
    done

    local actual="$(<"$ZACRS_FALLBACK_MARKER")"
    while zpty -r -t zacrs_compinit_fallback chunk 2>/dev/null; do
        output+="$chunk"
    done
    if [[ "$actual" != "$expected" ]]; then
        # zpty lists its forked helper; the child zsh runs under it.
        local pid=${${(M)"$(zpty)"#\(<->\)}//[()]/} child
        if [[ -n $pid ]]; then
            print -u2 -r -- "--- processes under $pid:"
            ps -ax -o pid,ppid,stat,command 2>/dev/null | awk -v root="$pid" '
                NR > 1 { parent[$1] = $2; line[$1] = $0 }
                END {
                    for (p in line) {
                        q = p
                        while (q != root && q in parent) q = parent[q]
                        if (q == root) print line[p]
                    }
                }' >&2
            child=$(ps -ax -o pid=,ppid= | awk -v p="$pid" '$2 == p {print $1}')
            if [[ -n $child ]]; then
                kill -USR1 $child 2>/dev/null || true
                sleep 1
                # A trap waits for a blocked command; end it so the trap runs.
                pkill -TERM -P $child 2>/dev/null || true
                sleep 1
            fi
        fi
    fi
    zpty -d zacrs_compinit_fallback 2>/dev/null || true
    if [[ "$actual" != "$expected" ]]; then
        print -u2 -r -- "not ok: $description (expected=${(qqq)expected}, actual=${(qqq)actual})"
        print -u2 -r -- "pty: ${(qqq)output}"
        local f
        for f in "$ZACRS_FALLBACK_MARKER".{diag,err,debug,trace}; do
            print -u2 -r -- "--- ${f:e}:"
            [[ -f $f ]] && head -c 4000 "$f" >&2
        done
        print -u2 -r -- "--- dump dir:"
        ls -la "$XDG_CACHE_HOME/zsh" >&2 2>/dev/null || true
        return 1
    fi
    print -r -- "ok: $description"
}

add_completion "$ZACRS_FALLBACK_FUNCTIONS" zacrsold
run_session zacrsold zacrsold-candidate 'adapter initializes compsys when compinit never ran'
[[ -f "$dump" ]] || { print -u2 -r -- 'not ok: first shell writes the dump'; exit 1 }

add_completion "$ZACRS_FALLBACK_FUNCTIONS" zacrsnew
run_session zacrsnew zacrsnew-candidate 'a later shell finds a function added after the dump'

# compaudit would prompt about a world-writable directory or remove it.
mkdir -m 777 "$ZACRS_FALLBACK_UNSAFE"
add_completion "$ZACRS_FALLBACK_UNSAFE" zacrsunsafe
run_session zacrsunsafe zacrsunsafe-candidate 'a world-writable directory stays in $fpath without a prompt'

touch -t 200001010000 "$dump"
run_session zacrsold zacrsold-candidate 'a later shell loads an up-to-date dump'
old_dump=($dump(Nmd+1))
(( $#old_dump )) || { print -u2 -r -- 'not ok: an up-to-date dump was rewritten'; exit 1 }

rm -rf -- "$XDG_CACHE_HOME/zsh"
run_session zacrsold zacrsold-candidate 'completion works without a dump directory'
[[ ! -e "$XDG_CACHE_HOME/zsh" ]] || { print -u2 -r -- 'not ok: the adapter created the dump directory'; exit 1 }
