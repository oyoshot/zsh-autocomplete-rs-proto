#!/usr/bin/env zsh

# What loading the adapter with the default configuration adds to the shell
# outside its own `_zacrs_*` and `ZACRS_*` names: functions, widgets, key
# bindings, styles, hooks, aliases, named directories, fpath, options, modules
# and traps. Values of other parameters are not compared. A change to this list is a change to what the
# adapter does to other people's shells; say why in the pull request.

set -eu
zmodload zsh/zle zsh/parameter
# The main keymap follows EDITOR and VISUAL otherwise.
bindkey -e

typeset test_dir="${0:A:h}"
# A configuration or a running daemon of the caller's would change what loads.
typeset tmp_dir="$(mktemp -d "${TMPDIR:-/tmp}/zacrs-footprint.XXXXXX")"
trap 'rm -rf -- "$tmp_dir"' EXIT
export XDG_CONFIG_HOME="$tmp_dir/config" XDG_RUNTIME_DIR="$tmp_dir/run"

_footprint() {
    local keymap name
    print -rl -- "function "${(ok)^functions}
    for name in ${(ok)widgets}; do
        print -r -- "widget $name=${widgets[$name]}"
    done
    for keymap in $(bindkey -l); do
        bindkey -L -M $keymap
    done | sed 's/^/bind /'
    zstyle -L | sed 's/^/style /'
    { alias -L; alias -sL; hash -dL } | sed 's/^/define /'
    print -rl -- "fpath "$^fpath
    print -rl -- "param "${(ok)^parameters}
    for name in ${(M)${(k)parameters}:#*_functions}; do
        print -r -- "hook $name=${(j: :)${(P)name}}"
    done
    for name in ${(ok)options}; do
        print -r -- "option $name=${options[$name]}"
    done
    zmodload | sed 's/^/module /'
    trap | sed -n 's/^trap /signal trap /p'
}

typeset -a before after
# Loaded as a user's shell would load it, without this script's error options.
set +eu
before=( ${(f)"$(_footprint)"} )
ZACRS_BIN=false source "${test_dir:h}/zsh-autocomplete-rs.plugin.zsh"
after=( ${(f)"$(_footprint)"} )
set -eu

typeset -a added removed
added=( ${(ou)after:|before} )
removed=( ${(ou)before:|after} )
added=( ${added:#(function|param|widget) (.|)_zacrs_*} )
added=( ${added:#param ZACRS_*} )
# The standard add-zle-hook-widget defines these, in a form that follows the
# Zsh version.
added=( ${added:#function azhw:zle-*} )
added=( ${added:#style zstyle zle-hook types *} )

typeset -a expected_added expected_removed
expected_added=( ${(f)"$(cat <<'EOF'
bind bindkey "^I" _zacrs_complete_popup
bind bindkey -M emacs "^I" _zacrs_complete_popup
function TRAPWINCH
function add-zle-hook-widget
function add-zsh-hook
hook preexec_functions=_zacrs_invalidate_candidate_cache
module zsh/complete
module zsh/net/socket
module zsh/system
module zsh/zutil
param errnos
param preexec_functions
param sysparams
style zstyle zle-line-init widgets 1:_zacrs_editor_line_init
style zstyle zle-line-pre-redraw widgets 1:_zacrs_line_pre_redraw
widget accept-line=user:_zacrs_accept_line
widget send-break=user:_zacrs_send_break
widget zle-line-init=user:azhw:zle-line-init
widget zle-line-pre-redraw=user:azhw:zle-line-pre-redraw
EOF
)"} )
# What the system's zshenv loaded before the adapter is not the adapter's.
expected_added=( ${expected_added:|before} )
expected_removed=( ${(f)"$(cat <<'EOF'
bind bindkey "^I" expand-or-complete
bind bindkey -M emacs "^I" expand-or-complete
widget accept-line=builtin
widget send-break=builtin
EOF
)"} )

typeset -i failures=0
check() {
    local label=$1 expected=$2 actual=$3
    if diff <(print -rl -- ${(P)expected}) <(print -rl -- ${(P)actual}) >&2; then
        print -r -- "ok: $label"
    else
        print -u2 -r -- "not ok: $label"
        (( ++failures ))
    fi
}
check 'loading adds exactly the listed names, bindings, hooks and modules' expected_added added
check 'loading replaces exactly the listed bindings and widgets, and no option' expected_removed removed

(( failures == 0 ))
