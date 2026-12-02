# Experimental (issue #246): source this first in .zshrc to run the
# interactive shell under `zsh-autocomplete-rs proxy`, which then shows the
# automatic popup. See docs/proxy.md.
#
# The proxy is started as a child and waited for, not exec'ed: if it dies,
# this shell is still here and goes on through .zshrc as a shell without it.
() {
    emulate -L zsh
    # Only a shell that reads its commands from the terminal: `zsh -ic cmd`
    # runs its command and nothing else, and so does a script.
    [[ -o interactive && -t 0 && -t 1 ]] || return 0
    (( ${+ZSH_EXECUTION_STRING} || ${+ZSH_SCRIPT} )) && return 0
    # This is the shell the proxy runs, or the user wants none.
    [[ -n "${ZACRS_PROXY:-}" && "$ZACRS_PROXY" == "${TTY:-}" ]] && return 0
    [[ -n "${ZACRS_NO_PROXY:-}" ]] && return 0
    local bin="${ZACRS_BIN:-zsh-autocomplete-rs}"
    # Not `$commands`: looking a name up there fills the whole table first.
    whence -p -- "$bin" > /dev/null || [[ -x "$bin" ]] || return 0
    # The shell under the proxy is this zsh, where the system says which file
    # that is, and a login shell if this one is one.
    local zsh="${${:-/proc/$$/exe}:A}"
    [[ -x "$zsh" ]] || zsh="${ZSH_ARGZERO#-}"
    local -a args=(-i)
    [[ -o login ]] && args+=(-l)
    # A proxy that dies leaves the terminal in its own modes. Frozen, they
    # are put back as this shell has them once the proxy has gone.
    ttyctl -f
    # The shell under the proxy is the one the user sees. It counts itself
    # as one level deeper than this one, so start it one level up: its
    # SHLVL is then what this shell's would have been. The proxy writes the
    # shell's exit status to a pipe this shell reads, once the shell has
    # ended: an exit status alone does not tell a shell that exited from a
    # proxy that was killed, and a pipe closed with nothing in it does.
    # Without MULTIOS, the proxy's output goes to the terminal only, not to
    # the pipe too.
    setopt no_multios
    local code='' out
    exec {out}>&1
    SHLVL=$(( SHLVL - 1 )) "$bin" proxy --done-file /dev/fd/3 -- "$zsh" "${args[@]}" \
        3>&1 >&$out {out}>&- | IFS= read -r code
    exec {out}>&-
    if [[ "$code" == <-> ]]; then
        # The shell under the proxy has read the logout files, if any. The
        # exit waits for this function to return, so the option has to
        # outlast it.
        unsetopt local_options rcs
        exit "$code"
    fi
    ttyctl -u
    print -u2 -r -- 'zsh-autocomplete-rs: the proxy ended early; going on without it'
}
