# zsh-autocomplete-rs: compadd capture via completion widget
#
# Uses zle -C to register a completion widget that invokes the full zsh
# completion system while capturing candidates via a compadd function
# override with builtin compadd -O.
# Format: text\tdescription\tkind\tgroup\torder
# group numbers compsys groups in order of creation; order is "keep" for
# groups listed in the order matches were added, or the group's "numeric"
# and "reverse" sort orders.

# Debug log file (only used when ZACRS_DEBUG=1)
typeset -g ZACRS_LOG="${TMPDIR:-/tmp}/zacrs-debug.log"

# Captured candidates. Declared here so a caller that resets the list before
# the completion widget has ever run does not create it from inside a function.
typeset -ga _zacrs_captured=()

_zacrs_dbg() {
    [[ -n "$ZACRS_DEBUG" ]] && print -r -- "$@" >> "$ZACRS_LOG"
}

_zacrs_ensure_compinit() {
    # Already available — nothing to do
    (( $+functions[_main_complete] )) && return 0

    # compinit was called but _main_complete not autoloaded yet — try loading
    if [[ -v _comp_setup ]]; then
        autoload -Uz _main_complete 2>/dev/null
        (( $+functions[_main_complete] )) && return 0
    fi

    # compinit hasn't run at all — initialize it. Without -C, compinit
    # regenerates the dump when the number of files in $fpath or the Zsh
    # version changes. -u turns off compaudit's checks, which would prompt or
    # remove insecure directories from the user's $fpath; users who want the
    # audit run compinit themselves.
    # compinit runs `bindkey ... | read` pipelines, many more when it
    # regenerates the dump. Inside ZLE with job control on, Zsh on macOS can
    # wait for them forever.
    setopt localoptions nomonitor
    _zacrs_dbg "compinit: initializing (was not called yet)"
    autoload -Uz compinit 2>/dev/null && compinit -u -d "${ZSH_COMPDUMP:-${XDG_CACHE_HOME:-$HOME/.cache}/zsh/compdump}" 2>/dev/null

    (( $+functions[_main_complete] ))
}

_zacrs_compadd_has_file_flag() {
    local _arg _chars _char
    local -i _idx _expect_value=0

    for _arg in "$@"; do
        if (( _expect_value )); then
            _expect_value=0
            continue
        fi
        [[ "$_arg" == "-" || "$_arg" == "--" ]] && break
        [[ "$_arg" == -?* ]] || continue

        _chars="${_arg[2,-1]}"
        for (( _idx = 1; _idx <= ${#_chars}; _idx++ )); do
            _char="${_chars[_idx]}"
            case "$_char" in
                f) return 0 ;;
                [akqQenUl12C]) ;;
                [diIOADVJXxPSpsWFMrRE])
                    (( _idx == ${#_chars} )) && _expect_value=1
                    break
                    ;;
                o) break ;;
                *) break ;;
            esac
        done
    done

    return 1
}

_zacrs_compadd_has_array_output_flag() {
    local _arg _chars _char
    local -i _idx _expect_value=0

    for _arg in "$@"; do
        if (( _expect_value )); then
            _expect_value=0
            continue
        fi
        [[ "$_arg" == "-" || "$_arg" == "--" ]] && break
        [[ "$_arg" == -?* ]] || continue

        _chars="${_arg[2,-1]}"
        for (( _idx = 1; _idx <= ${#_chars}; _idx++ )); do
            _char="${_chars[_idx]}"
            case "$_char" in
                [OAD]) return 0 ;;
                [akqQenUfl12C]) ;;
                [diIVJXxPSpsWFMrRE])
                    (( _idx == ${#_chars} )) && _expect_value=1
                    break
                    ;;
                o) break ;;
                *) break ;;
            esac
        done
    done

    return 1
}

# Identify the compsys group a compadd call adds to, for ordering empty
# queries. Sets reply[1] to the order column: "keep" for a group that lists
# matches in the order they were added (-V or -o nosort), otherwise the
# "numeric" and "reverse" orders, comma-separated. Sets REPLY to the group's
# key; like compsys, groups with the same name but other orders are distinct.
# Sorting itself is left to the engine.
_zacrs_compadd_group() {
    setopt local_options extended_glob
    local _arg _chars _char _group="J:" _order="" _value_flag=""
    local -i _idx _expect_order=0 _order_seen=0

    for _arg in "$@"; do
        if (( _expect_order )); then
            # A separate word is an order only if it is a valid order list.
            # Only the first order applies, but later ones are still consumed.
            if [[ "$_arg" == (match|nosort|numeric|reverse)(,(match|nosort|numeric|reverse))# ]]; then
                (( _expect_order == 1 )) && _order="$_arg"
                _expect_order=0
                continue
            fi
            _expect_order=0
        fi
        if [[ -n "$_value_flag" ]]; then
            [[ "$_value_flag" == [JV] ]] && _group="$_value_flag:$_arg"
            _value_flag=""
            continue
        fi
        # Options end at the first word that is not one.
        [[ "$_arg" == -?* && "$_arg" != "--" ]] || break

        _chars="${_arg[2,-1]}"
        for (( _idx = 1; _idx <= ${#_chars}; _idx++ )); do
            _char="${_chars[_idx]}"
            case "$_char" in
                [diIOADVJXxPSpsWFMrRE])
                    if (( _idx == ${#_chars} )); then
                        _value_flag="$_char"
                    elif [[ "$_char" == [JV] ]]; then
                        _group="$_char:${_chars[_idx+1,-1]}"
                    fi
                    break
                    ;;
                o)
                    if (( _idx == ${#_chars} )); then
                        # 1 records the order; 2 only consumes it.
                        _expect_order=$(( _order_seen ? 2 : 1 ))
                    elif (( ! _order_seen )); then
                        _order="${_chars[_idx+1,-1]}"
                    fi
                    _order_seen=1
                    break
                    ;;
                [akqQenUfl12C]) ;;
                *) break ;;
            esac
        done
    done

    local -a _orders=( ${(s:,:)_order} ) _column=()
    if [[ "$_group" == V:* ]] || (( ${_orders[(I)nosort]} )); then
        _column=(keep)
    else
        (( ${_orders[(I)numeric]} )) && _column+=(numeric)
        (( ${_orders[(I)reverse]} )) && _column+=(reverse)
    fi
    reply=( "${(j:,:)_column}" )
    REPLY="$_group:${reply[1]}"
    return 0
}

# Append many command names in _zacrs_cap to _zacrs_captured, each with the
# kind _zacrs_command_kind gives it. One set operation per kind, in the same
# precedence, replaces a function call per name, which dominated capture
# time for the thousands of names after a pipe; the name lists are built on
# first use, so a few names are cheaper looked up one by one. Kinds are
# ranked before source order, so splitting by kind keeps the result.
# Each name takes the call's group description (_xdesc), as in the per-name
# loop. Uses _zacrs_cap, _xdesc and _group_columns of the compadd override,
# and _zacrs_kind_lists_ready and the _zacrs_*_names lists of
# _zacrs_compsys_func.
_zacrs_capture_command_names() {
    local _kind _metadata _description=$'\t'"$_xdesc"$'\t'
    if (( ! _zacrs_kind_lists_ready )); then
        _zacrs_command_kind_lists
        _zacrs_kind_lists_ready=1
    fi
    local -a _rest=( "${_zacrs_cap[@]}" ) _part
    for _kind in alias function builtin command; do
        # The set operators take an array name, not an expansion, so name
        # each list rather than copying thousands of names per call.
        case $_kind in
            alias) _part=( "${(@)_rest:*_zacrs_alias_names}" ) ;;
            function) _part=( "${(@)_rest:*_zacrs_function_names}" ) ;;
            builtin) _part=( "${(@)_rest:*_zacrs_builtin_names}" ) ;;
            command) _part=( "${(@)_rest:*_zacrs_command_names}" ) ;;
        esac
        (( ${#_part} )) || continue
        _rest=( "${(@)_rest:|_part}" )
        _metadata="$_description$_kind$_group_columns"
        _zacrs_captured+=( "${(@)_part/%/$_metadata}" )
    done
    _metadata="$_description$_group_columns"
    _zacrs_captured+=( "${(@)_rest/%/$_metadata}" )
}

_zacrs_compsys_func() {
    # Reuse the native completion widget without running candidate providers,
    # initializing compsys, or mutating its captured-candidate state.
    if (( ${_zacrs_abbr_context_only:-0} )); then
        _zacrs_abbreviation_context_func
        return 0
    fi
    # Save native facts before compset can change them. The lexer check only
    # runs if the native providers leave us without candidates.
    local -i _zacrs_file_current=0
    local -a _zacrs_file_words
    local _zacrs_file_literal _zacrs_file_buffer _zacrs_file_cursor
    _zacrs_filesystem_valid=0
    if [[ ${compstate[context]} == command && -z "$SUFFIX$QIPREFIX$QISUFFIX" ]] && _zacrs_filesystem_editor; then
        _zacrs_file_current=$CURRENT
        _zacrs_file_words=( "${words[@]}" )
        _zacrs_file_literal="$IPREFIX$PREFIX"
        _zacrs_file_buffer="$BUFFER"
        _zacrs_file_cursor=$CURSOR
        typeset -g _zacrs_filesystem_home="${HOME:-}" _zacrs_filesystem_cwd="$PWD"
        local _zacrs_file_option_key
        _zacrs_file_options
        typeset -g _zacrs_filesystem_file_options="$_zacrs_file_option_key"
    fi
    # Source groups for captured matches, numbered in order of creation.
    local -A _zacrs_group_index=()
    typeset -ga _zacrs_captured=()
    typeset -gi _zacrs_compadd_calls=0
    typeset -gi _zacrs_ctx_valid=0
    typeset -g  _zacrs_ctx_prefix=""
    typeset -gi _zacrs_ctx_prefix_len=0
    # Names by what they run as, for _zacrs_capture_command_names.
    local -a _zacrs_alias_names _zacrs_function_names _zacrs_builtin_names _zacrs_command_names
    local -i _zacrs_kind_lists_ready=0
    # Whether the engine is told the cursor is in command position.
    local -i _zacrs_line_cmd_pos=0
    () {
        local REPLY _zacrs_command_context_is_command=0
        _zacrs_command_context "$LBUFFER" && _zacrs_line_cmd_pos=$_zacrs_command_context_is_command
    }

    [[ -n "$ZACRS_DEBUG" ]] && print -r -- "=== compsys $(date '+%H:%M:%S') BUFFER='$BUFFER' LBUFFER='$LBUFFER' ===" >> "$ZACRS_LOG"

    # Ensure completion system is ready
    _zacrs_ensure_compinit
    _zacrs_dbg "funcs: _main_complete=$+functions[_main_complete] _normal=$+functions[_normal] _comp_setup=${${+_comp_setup}:-unset}"

    # Override compadd to capture candidates
    compadd() {
        (( _zacrs_compadd_calls++ ))

        # Skip probe calls that use -O or -D (internal completion system tests)
        local _a _skip=0 _xdesc="" _vis_prefix="" _vis_suffix="" _hidden_prefix="" _is_file=0 _disp_array_name=""
        local _prev="" _is_option_value=0 _prev_flags=""
        _zacrs_compadd_has_file_flag "$@" && _is_file=1
        _zacrs_compadd_has_array_output_flag "$@" && _skip=1
        for _a in "$@"; do
            _is_option_value=0
            if (( ${#_prev} >= 2 )); then
                _prev_flags="${_prev[2,-2]}"
                if [[ "${_prev[-1]}" == [diIOADVJXxPSpsWFMrRE] && "${_prev_flags//[akqQfenUl12C]/}" == "" ]]; then
                    _is_option_value=1
                fi
            fi
            if (( _is_option_value )); then
                : # This "-" or "--" is the value of a flag: keep reading.
            else
                [[ "$_a" == "-" || "$_a" == "--" ]] && break
            fi
            [[ "$_prev" == "-P" ]] && _vis_prefix="$_a"
            [[ "$_prev" == "-p" ]] && _hidden_prefix="$_a"
            [[ "$_prev" == "-S" ]] && _vis_suffix="$_a"
            [[ "$_prev" == "-X" ]] && _xdesc="$_a"
            [[ "$_prev" == "-d" ]] && _disp_array_name="$_a"
            _prev="$_a"
        done

        if (( ! _skip )); then
            local -A _desc_map=()
            if [[ -n "$_disp_array_name" ]]; then
                local _sep="${LIST_SEPARATOR:- -- }"
                local _disp_elem _key
                for _disp_elem in "${(@P)_disp_array_name}"; do
                    if [[ "$_disp_elem" == *"$_sep"* ]]; then
                        _key="${_disp_elem%%"$_sep"*}"
                        _key="${_key%"${_key##*[! ]}"}"  # trim trailing spaces (_describe pads for alignment)
                        _desc_map[$_key]="${_disp_elem#*"$_sep"}"
                    fi
                done
                _zacrs_dbg "  compadd[$_zacrs_compadd_calls]: disp=$_disp_array_name desc_map_size=${#_desc_map}"
            fi

            local -a _zacrs_cap=()
            builtin compadd -O _zacrs_cap "$@" 2>/dev/null
            # Names take their kind where compsys completes command names (the
            # -command- context, which _main_complete and the _normal entry
            # both set) and the line is in command position, as the engine is
            # told. Precommands such as sudo, command or nohup also reach
            # -command-, but run external programs, so names after them take
            # no kind from what they are in this shell.
            local -i _zacrs_cmd_pos=0
            [[ "$curcontext" == *:-command-:* ]] && (( _zacrs_line_cmd_pos )) && _zacrs_cmd_pos=1

            [[ -n "$ZACRS_DEBUG" ]] && _zacrs_dbg "  compadd[$_zacrs_compadd_calls]: captured=${#_zacrs_cap} skip=0 context=$curcontext current=$CURRENT args: ${(j: :)${(@q)@}}"

            # Every match of this call shares its source group columns.
            local _group_columns=""
            if (( ${#_zacrs_cap} > 0 )); then
                local REPLY
                local -a reply
                _zacrs_compadd_group "$@"
                if (( ! ${+_zacrs_group_index[$REPLY]} )); then
                    _zacrs_group_index[$REPLY]=$(( ${#_zacrs_group_index} + 1 ))
                fi
                _group_columns=$'\t'"${_zacrs_group_index[$REPLY]}"$'\t'"${reply[1]}"
            fi

            local _full_prefix="${IPREFIX}${_hidden_prefix}${_vis_prefix}"
            # Plain argument matches share their metadata: the call's group
            # description (-X, which the format style adds) and no kind.
            # Format them in one expansion rather than looping over large
            # package lists in the interactive shell. Many command names in
            # command position get their kind from name lists the same way,
            # as long as none of them is a path; a few are looked up one by
            # one below.
            if (( ! _is_file && ${#_desc_map} == 0 )) \
                && [[ -z "${_full_prefix}${_vis_suffix}" ]] \
                && (( ${_zacrs_cap[(I)*/]} == 0 )) \
                && (( ! _zacrs_cmd_pos \
                    || ( ${#_zacrs_cap} >= 32 && ${_zacrs_cap[(I)*/*]} == 0 ) )); then
                if (( _zacrs_cmd_pos )); then
                    _zacrs_capture_command_names
                else
                    local _zacrs_plain_metadata=$'\t'"$_xdesc"$'\t'"$_group_columns"
                    _zacrs_captured+=( "${(@)_zacrs_cap/%/$_zacrs_plain_metadata}" )
                fi
            else
                local _m _path
                for _m in "${_zacrs_cap[@]}"; do
                    local _text="${_full_prefix}${_m}${_vis_suffix}"
                    local _kind=""
                    if (( _is_file )); then
                        # Keep this check inline: a function call per filesystem
                        # candidate dominates capture time for large match sets.
                        _path="${_full_prefix}${_m}"
                        case "$_path" in
                            '~') _path="$HOME" ;;
                            '~/'*) _path="${HOME}${_path[2,-1]}" ;;
                        esac
                        if [[ -d "$_path" ]]; then
                            _kind="directory"
                        else
                            _kind="file"
                        fi
                    elif [[ "$_text" == */ ]]; then
                        _kind="directory"
                    elif (( _zacrs_cmd_pos )) && [[ "$_text" != */* ]] && _zacrs_command_kind "$_m"; then
                        _kind="$REPLY"
                    fi
                    _zacrs_captured+=( "${_text}"$'\t'"${_desc_map[$_m]:-$_xdesc}"$'\t'"${_kind}${_group_columns}" )
                done
            fi

            # Completion helpers use compstate[nmatches] to decide whether a
            # source succeeded and whether to try alternatives. Preserve zero,
            # single, and many-match behavior without re-adding a pathological
            # candidate set in full. Native insertion/list output is suppressed
            # after _main_complete returns.
            if (( ${#_zacrs_cap} > 0 )); then
                local -a _zacrs_state_matches=( "${(@)_zacrs_cap[1,101]}" )
                builtin compadd -QU - "${_zacrs_state_matches[@]}"
                return 0
            fi
            return 1
        else
            [[ -n "$ZACRS_DEBUG" ]] && _zacrs_dbg "  compadd[$_zacrs_compadd_calls]: SKIPPED (-O/-D) args: ${(j: :)${(@q)@}}"
            # Probe calls explicitly request their own output arrays and must
            # retain the original compadd behavior. Regular calls are captured
            # above only: zacrs renders its own popup and suppresses compsys'
            # insertion and list output after completion returns.
            builtin compadd "$@"
        fi
    }

    # Call the completion system entry point
    local _zacrs_entry_found=0
    if (( $+functions[_main_complete] )); then
        _zacrs_dbg "entry: _main_complete"
        _main_complete
        _zacrs_entry_found=1
    elif (( $+functions[_normal] )); then
        _zacrs_dbg "entry: _normal (fallback)"
        _normal
        _zacrs_entry_found=1
    else
        _zacrs_dbg "entry: NONE FOUND (even after compinit attempt)"
    fi

    # ---- Capture completion context ----
    if (( _zacrs_entry_found )); then
        _zacrs_ctx_valid=1
        _zacrs_ctx_prefix="${IPREFIX}${PREFIX}"

        # Prefix length on LBUFFER: use the length of IPREFIX+PREFIX directly.
        # Using ${(z)LBUFFER} to get the last token length is fragile when
        # LBUFFER contains an open (unclosed) quote character such as `"s` —
        # zsh's (z) flag fails to parse the unmatched quote and may return an
        # empty array, leaving prefix_len=0.  With prefix_len=0 the apply step
        # treats the whole LBUFFER as the base and prepends it to the candidate
        # text, producing doubled output like `"ssrc`.
        # _zacrs_ctx_prefix (IPREFIX+PREFIX) is exactly what this implementation
        # uses for candidate reconstruction and LBUFFER trimming, so its length
        # is the correct character count to strip.
        # Caveat: when compset -q further splits the prefix, zsh stores the
        # additional dequoted text in QIPREFIX; this implementation does not
        # model QIPREFIX, so deeply-nested quoting paths are untested.
        _zacrs_ctx_prefix_len=${#_zacrs_ctx_prefix}

        _zacrs_dbg "context: PREFIX='$PREFIX' IPREFIX='$IPREFIX' ctx_prefix='$_zacrs_ctx_prefix' raw_len=$_zacrs_ctx_prefix_len"
    fi
    _zacrs_dbg "result: compadd_calls=$_zacrs_compadd_calls captured=${#_zacrs_captured}"

    unfunction compadd 2>/dev/null
    if (( _zacrs_file_current && ! ${#_zacrs_captured} )) &&
        [[ "$BUFFER" == "$_zacrs_file_buffer" && "$CURSOR" == "$_zacrs_file_cursor" ]]; then
        _zacrs_filesystem_context "$_zacrs_file_current" "$_zacrs_file_literal" "${_zacrs_file_words[@]}" || :
    fi

    # Suppress actual insertion and menu display
    compstate[insert]=
    compstate[list]=
}

# Register as a completion widget
zle -C _zacrs_compsys complete-word _zacrs_compsys_func
