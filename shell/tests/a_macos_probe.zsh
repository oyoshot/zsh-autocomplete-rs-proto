#!/usr/bin/env zsh
# TEMPORARY: find which ZLE context blocks compinit on macOS. Reports only;
# never fails the run.

zmodload zsh/zpty zsh/datetime

typeset tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/zacrs-macos-probe.XXXXXX")"
trap 'zpty -d 2>/dev/null; rm -rf -- "$tmp_dir"' EXIT

export PROBE_MARKER="$tmp_dir/marker" PROBE_XTRACE="$tmp_dir/xtrace"
export PROBE_DUMP="$tmp_dir/compdump"
mkdir -p "$tmp_dir/zdotdir"

cat > "$tmp_dir/zdotdir/.zshrc" <<'EOF'
probe_log() { print -r -- "$*" >> "$PROBE_MARKER" }
pipeline_loop_step() {
    [[ -n $PROBE_NOMONITOR ]] && setopt localoptions nomonitor
    local -a opt
    local i
    for i in {1..50}; do
        bindkey '^X~' | IFS=$' \t' read -A opt
    done
    probe_log "pipelines ok: $opt monitor=$options[monitor]"
}
compinit_step() {
    [[ -n $PROBE_NOMONITOR ]] && setopt localoptions nomonitor
    autoload -Uz compinit
    setopt localoptions xtrace
    PS4='+%N:%i> '
    compinit -u -d "$PROBE_DUMP" 2>>"$PROBE_XTRACE"
    probe_log "compinit ok: $+functions[_main_complete] monitor=$options[monitor]"
}
_probe_complete() { $PROBE_STEP }
zle -C _probe_cw complete-word _probe_complete
_probe_widget() {
    probe_log started
    case $PROBE_CONTEXT in
        normal) $PROBE_STEP ;;
        completion) zle _probe_cw ;;
    esac
    probe_log finished
}
zle -N _probe_widget
bindkey -M emacs "^T" _probe_widget
bindkey -M viins "^T" _probe_widget
PROMPT="READY> "
RPROMPT=""
EOF

probe() {
    export PROBE_STEP=$1 PROBE_CONTEXT=$2 PROBE_NOMONITOR=${3-}
    rm -f -- "$PROBE_MARKER" "$PROBE_XTRACE" "$PROBE_DUMP"
    ZDOTDIR="$tmp_dir/zdotdir" zpty -b probe zsh -d
    local output="" chunk=""
    float start=$EPOCHREALTIME
    while (( EPOCHREALTIME - start < 10 )); do
        zpty -r -t probe chunk 2>/dev/null && output+="$chunk"
        [[ "$output" == *"READY> "* ]] && break
        sleep 0.05
    done
    start=$EPOCHREALTIME
    zpty -w -n probe $'\x14'
    local result=""
    while (( EPOCHREALTIME - start < 10 )); do
        [[ -f "$PROBE_MARKER" ]] && result="$(<"$PROBE_MARKER")"
        [[ "$result" == *finished ]] && break
        sleep 0.05
    done
    printf 'probe %s in %s widget%s: %.2fs\n' $1 $2 "${3:+ ($3)}" $(( EPOCHREALTIME - start ))
    print -r -- "${result:-<no marker>}" | sed 's/^/    /'
    if [[ "$result" != *finished ]]; then
        local pid=${${(M)"$(zpty)"#\(<->\)}//[()]/}
        ps -ax -o pid,ppid,stat,command | awk -v root="$pid" '
            NR > 1 { parent[$1] = $2; line[$1] = $0 }
            END {
                for (p in line) {
                    q = p
                    while (q != root && q in parent) q = parent[q]
                    if (q == root) print "    ps: " line[p]
                }
            }'
        [[ -f "$PROBE_XTRACE" ]] && tail -n 25 "$PROBE_XTRACE" | cut -c1-200 | sed 's/^/    xtrace: /'
        local child=$(ps -ax -o pid=,ppid= | awk -v p="$pid" '$2 == p {print $1}')
        [[ -n $child ]] && kill -KILL $child 2>/dev/null
    fi
    zpty -d probe 2>/dev/null
}

probe pipeline_loop_step normal
probe pipeline_loop_step normal nomonitor
probe compinit_step normal nomonitor
probe compinit_step completion nomonitor
exit 0
