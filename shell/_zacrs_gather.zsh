# zsh-autocomplete-rs: what the adapter gathers besides native completion
#
# The shell's command tables, sent when native completion returns nothing for
# a command word (format: text\tdescription\tkind), and the facts of a file
# query, which the engine answers.

# Set the caller's candidates_str to every command, alias, builtin and
# function whose name starts with the character $1. The names are not matched
# against the word: their kinds end in "_rescue", by which the engine knows
# them, and it offers those the word begins or, failing that, near ones.
_zacrs_command_names() {
    local first="${(b)1}"
    local -a names lines
    names=( ${(k)commands[(I)$first*]} )
    lines+=( ${^names}$'\tcommand\tcommand_rescue' )
    names=( ${(k)aliases[(I)$first*]} )
    lines+=( ${^names}$'\talias\talias_rescue' )
    names=( ${(k)builtins[(I)$first*]} )
    lines+=( ${^names}$'\tbuiltin\tbuiltin_rescue' )
    # Functions that start with an underscore are internal.
    names=( ${${(k)functions[(I)$first*]}:#_*} )
    lines+=( ${^names}$'\tfunction\tfunction_rescue' )
    candidates_str="${(pj:\n:)lines}"
}

# Verify the native word-end facts captured before providers could call compset.
# No shell expression is evaluated. Unknown contexts do not request files.
_zacrs_filesystem_context() {
    local -i current=$1
    local literal="$2"
    shift 2
    local -a lexical=( "${(@z)BUFFER}" )
    # Require the native command words to cover the complete lexical input.
    local -a native=( "$@" )
    (( current <= ${#native} )) || return
    [[ "${native[current]}" == "$literal" ]] || return
    if (( ${#native} == ${#lexical} + 1 )) && [[ -z "$literal" ]]; then
        native[current]=()
    fi
    (( ${#native} == ${#lexical} )) || return
    # Quote each element before joining so spaces within words cannot hide a
    # different token boundary.
    [[ "${(j: :)${(@qq)native}}" == "${(j: :)${(@qq)lexical}}" ]] || return
    # Native words can also cover a reserved construct such as `for name`.
    # Only accept an unambiguous, literal command head.
    local head="${lexical[1]:-}" literal_head="${lexical[1]:-}"
    [[ "$literal_head" == '~/'* ]] && literal_head="${literal_head[3,-1]}"
    [[ -n "$head" && "$head" != *=* && ( -z "$literal_head" || "${(q)literal_head}" == "$literal_head" ) ]] || return
    (( ${reswords[(Ie)$head]} == 0 )) || return
    # The native word array can include a precommand modifier before the
    # command being completed. Leave those lines to native completion.
    [[ "$head" != (-|builtin|command|exec|nocorrect|noglob) ]] || return
    # COMPLETE_ALIASES can leave an aliased command head in both word arrays.
    if (( current > 1 )) && [[ -o aliases ]] && _zacrs_literal_alias_token "$head"; then
        return 1
    fi
    [[ -z "$literal" || "${LBUFFER[-${#literal},-1]}" == "$literal" ]] || return
    local check="$literal"
    [[ "$check" == '~/'* ]] && check="${check[3,-1]}"
    [[ -z "$check" || "${(q)check}" == "$check" ]] || return
    # Bare command words retain the shell command-table path. Explicit paths
    # and argument positions may also offer filesystem candidates.
    (( current > 1 )) || [[ "$literal" == */* ]] || return
    typeset -g _zacrs_filesystem_prefix="$literal" _zacrs_filesystem_lookup="$literal" _zacrs_filesystem_base="$_zacrs_filesystem_cwd"
    if [[ "$literal" == '~/'* ]]; then
        [[ "$_zacrs_filesystem_home" == /* ]] || return
        _zacrs_filesystem_base="$_zacrs_filesystem_home"
        _zacrs_filesystem_lookup="${literal[3,-1]}"
        # Repeated separators after ~/ are still relative to the home anchor.
        _zacrs_filesystem_lookup="${_zacrs_filesystem_lookup#"${_zacrs_filesystem_lookup%%[^/]*}"}"
    fi
    _zacrs_filesystem_valid=1
}

_zacrs_filesystem_query_current() {
    (( ${_zacrs_filesystem_valid:-0} )) || return 1
    _zacrs_file_context_matches "$_zacrs_filesystem_cwd" "$_zacrs_filesystem_home" "$_zacrs_filesystem_file_options" &&
        _zacrs_pwd_matches_cwd
}

# Name the lookup flags of the captured query in reply. This is the only
# reader of the option key's field layout; each transport formats the names.
_zacrs_filesystem_flags() {
    reply=()
    [[ "$_zacrs_filesystem_file_options" == off:* ]] && reply+=(ignore_case)
    [[ "$_zacrs_filesystem_file_options" == off:off:* ]] && reply+=(ignore_parent_case)
    [[ "$_zacrs_filesystem_file_options" == *:on ]] && reply+=(include_hidden)
    [[ "$_zacrs_filesystem_prefix" == '~/'* ]] && reply+=(absolute_insertion)
    return 0
}

# Add the same structured query to daemon and subprocess requests.
_zacrs_filesystem_args() {
    reply=()
    (( ${_zacrs_filesystem_requested:-0} )) || return 0
    local flag
    local -a args=(--filesystem-cwd "$_zacrs_filesystem_base" --filesystem-prefix "$_zacrs_filesystem_lookup"
        --filesystem-insertion-prefix "$_zacrs_filesystem_prefix")
    _zacrs_filesystem_flags
    for flag in "${reply[@]}"; do
        args+=("--filesystem-${flag//_/-}")
    done
    reply=("${args[@]}")
}
