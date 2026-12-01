# Experimental (issue #246): source this first in .zshrc to run the
# interactive shell under `zsh-autocomplete-rs proxy`, which then shows the
# automatic popup. See docs/proxy.md.
#
# The proxy is started as a child and waited for, not exec'ed: if it dies,
# this shell is still here and goes on through .zshrc as a shell without it.
() {
    emulate -L zsh
    [[ -o interactive && -t 0 && -t 1 ]] || return 0
    # This is the shell the proxy runs, or the user wants none.
    [[ -n "${ZACRS_PROXY:-}" && "$ZACRS_PROXY" == "${TTY:-}" ]] && return 0
    [[ -n "${ZACRS_NO_PROXY:-}" ]] && return 0
    local bin="${ZACRS_BIN:-zsh-autocomplete-rs}"
    (( ${+commands[$bin]} )) || [[ -x "$bin" ]] || return 0
    # The proxy writes the shell's exit status here when it ends in order. An
    # exit status alone does not tell a shell that exited from a proxy that
    # was killed.
    local done="${TMPPREFIX:-/tmp/zsh}-zacrs-proxy-$$" code=''
    : >| "$done" || return 0
    # The shell under the proxy is the one the user sees. It counts itself
    # as one level deeper than this one, so start it one level up: its
    # SHLVL is then what this shell's would have been.
    SHLVL=$(( SHLVL - 1 )) "$bin" proxy --done-file "$done" -- zsh -i
    code="$(<"$done")"
    command rm -f -- "$done"
    [[ "$code" == <-> ]] && exit "$code"
    print -u2 -r -- 'zsh-autocomplete-rs: the proxy ended early; going on without it'
}
