# zsh-autocomplete-rs: fish adapter (Engine-led staged dialogue)

set -q ZACRS_BIN; or set -gx ZACRS_BIN zsh-autocomplete-rs
set -q _zacrs_fish_session; or set -g _zacrs_fish_session "fish-$fish_pid-"(random)
set -q _zacrs_fish_seq; or set -g _zacrs_fish_seq 0
set -q _zacrs_fish_epoch; or set -g _zacrs_fish_epoch 1

function _zacrs_fish_bump_epoch --on-event fish_preexec
    set -g _zacrs_fish_epoch (math $_zacrs_fish_epoch + 1)
end

function _zacrs_fish_close_session --on-event fish_exit
    $ZACRS_BIN dialogue close --session-id "$_zacrs_fish_session" >/dev/null 2>&1
end

function _zacrs_fish_chomp
    read -z -l raw
    set -l parts (string split \n -- "$raw")
    set -l n (count $parts)
    if test "$n" -gt 1 -a -z "$parts[-1]"
        printf '%s' "$parts[1]"
        if test "$n" -gt 2
            printf '\n%s' $parts[2..-2]
        end
    else
        printf '%s' "$raw"
    end
end

function _zacrs_fish_decode_hex --argument-names hex
    if test -z "$hex"
        return 0
    end
    # Inside fish single quotes `\\` is a single backslash; `\\\\x$1` passes
    # `\\x$1` to PCRE2 replacement so it emits `\xHH` for `printf '%b'`.
    set -l escaped (string replace -ra '([0-9a-fA-F]{2})' '\\\\x$1' -- "$hex")
    printf '%b' "$escaped"
end

function _zacrs_fish_collect_symbols --argument-names prefix
    set -l plen (string length -- "$prefix")
    for fn in (functions -n)
        set -l head (string sub -l "$plen" -- "$fn" | string collect)
        if test "$plen" -eq 0; or test "$head" = "$prefix"
            printf '%s\tfunction\n' "$fn"
        end
    end
    for bi in (builtin -n)
        set -l head (string sub -l "$plen" -- "$bi" | string collect)
        if test "$plen" -eq 0; or test "$head" = "$prefix"
            printf '%s\tbuiltin\n' "$bi"
        end
    end
    for dir in $PATH
        if test -d "$dir"
            for entry in "$dir"/*
                set -l base (string replace -r '^.*/' '' -- "$entry")
                set -l head (string sub -l "$plen" -- "$base" | string collect)
                if test "$plen" -eq 0; or test "$head" = "$prefix"
                    if test -x "$entry" -a ! -d "$entry"
                        printf '%s\tcommand\n' "$base"
                    end
                end
            end
        end
    end
end

function _zacrs_fish_escape_unquoted --argument-names raw_text quote_state
    if test "$quote_state" != "unquoted"
        printf '%s' "$raw_text"
        return 0
    end
    if string match -qr '^~/' -- "$raw_text"
        set -l rest (string sub -s 3 -- "$raw_text" | _zacrs_fish_chomp | string collect -N)
        set -l esc_rest (string escape --no-quoted -- "$rest" | _zacrs_fish_chomp | string collect -N)
        printf '~/%s' "$esc_rest"
        return 0
    end
    string escape --no-quoted -- "$raw_text" | _zacrs_fish_chomp
end

function _zacrs_fish_apply_edit --argument-names reply expected_buf expected_cursor expected_cwd quote_state
    # Rule 8.3: apply edit only if the live buffer, cursor, and cwd still match the snapshot.
    set -l cur_buf (commandline -b | _zacrs_fish_chomp | string collect -N)
    set -l cur_cursor (commandline -C)
    if test "$cur_buf" != "$expected_buf"; or test "$cur_cursor" != "$expected_cursor"; or test "$PWD" != "$expected_cwd"
        return 1
    end

    set -l edit_start 0
    set -l edit_end 0
    set -l payload_kind "prequoted"
    set -l text_hex ""
    set -l suffix_hex ""
    set -l cursor_offset ""
    set -l execute 0

    for tok in (string split ' ' -- "$reply")
        if string match -q 'start=*' -- "$tok"
            set edit_start (string replace 'start=' '' -- "$tok")
        else if string match -q 'end=*' -- "$tok"
            set edit_end (string replace 'end=' '' -- "$tok")
        else if string match -q 'payload=*' -- "$tok"
            set payload_kind (string replace 'payload=' '' -- "$tok")
        else if string match -q 'text_hex=*' -- "$tok"
            set text_hex (string replace 'text_hex=' '' -- "$tok")
        else if string match -q 'suffix_hex=*' -- "$tok"
            set suffix_hex (string replace 'suffix_hex=' '' -- "$tok")
        else if string match -q 'cursor_offset=*' -- "$tok"
            set cursor_offset (string replace 'cursor_offset=' '' -- "$tok")
        else if test "$tok" = "execute=1"
            set execute 1
        end
    end

    set -l raw_text (_zacrs_fish_decode_hex "$text_hex" | string collect -N)
    set -l raw_suffix (_zacrs_fish_decode_hex "$suffix_hex" | string collect -N)
    set -l insert_text "$raw_text"
    if test "$payload_kind" = "unquoted"
        set -l escaped_text (_zacrs_fish_escape_unquoted "$raw_text" "$quote_state" | string collect -N)
        set insert_text "$escaped_text$raw_suffix"
    end

    set -l before ""
    if test "$edit_start" -gt 0
        set before (string sub -s 1 -l "$edit_start" -- "$expected_buf" | _zacrs_fish_chomp | string collect -N)
    end
    set -l total_len (string length -- "$expected_buf")
    set -l after ""
    if test "$edit_end" -lt "$total_len"
        set -l after_start (math "$edit_end + 1")
        set after (string sub -s "$after_start" -- "$expected_buf" | _zacrs_fish_chomp | string collect -N)
    end

    set -l new_buf "$before$insert_text$after"
    commandline -r -- "$new_buf"

    if test -n "$cursor_offset"
        commandline -C (math "$edit_start + $cursor_offset")
    else
        set -l ins_len (string length -- "$insert_text")
        commandline -C (math "$edit_start + $ins_len")
    end

    if test "$execute" -eq 1
        commandline -f execute
    end
    return 0
end

function _zacrs_fish_complete
    set -g _zacrs_fish_seq (math $_zacrs_fish_seq + 1)
    set -l seq $_zacrs_fish_seq

    set -l buf (commandline -b | _zacrs_fish_chomp | string collect -N)
    set -l cursor (commandline -C)
    set -l buf_len (string length -- "$buf")
    set -l current_tok (commandline -ct | _zacrs_fish_chomp | string collect -N)
    set -l full_tok (commandline -t | _zacrs_fish_chomp | string collect -N)
    set -l tok_len (string length -- "$current_tok")
    set -l full_len (string length -- "$full_tok")
    set -l word_start (math "$cursor - $tok_len")
    set -l word_end "$cursor"
    if test "$full_len" -gt "$tok_len"
        set -l maybe_end (math "$word_start + $full_len")
        if test "$maybe_end" -le "$buf_len"
            set word_end "$maybe_end"
        end
    end

    set -l tokens (commandline -xpc)
    set -l cmd_pos "argument"
    set -l cmd_ctx ""
    if test (count $tokens) -eq 0
        set cmd_pos "command"
    else
        set cmd_ctx "$tokens[1]"
    end

    set -l quote_state "unquoted"
    if string match -qr "^'" -- "$current_tok"
        set quote_state "single"
    else if string match -qr '^"' -- "$current_tok"
        set quote_state "double"
    end

    set -l topology "bare"
    if string match -q '*/*' -- "$current_tok"
        set topology "os_path"
    end

    # Delegate quoted, escaped, expansion, glob, and substitution tokens to fish native completion.
    set -l context_support "verified"
    if string match -qr '[\x27"\\\\${}*?()]' -- "$full_tok"
        set context_support "native_only"
    end

    set -l cols "$COLUMNS"
    if test -z "$cols"
        set cols 80
    end
    set -l rows "$LINES"
    if test -z "$rows"
        set rows 24
    end
    set -l pre_cwd "$PWD"

    set -l ask_reply ($ZACRS_BIN dialogue ask \
        --session-id "$_zacrs_fish_session" \
        --seq "$seq" \
        --epoch "$_zacrs_fish_epoch" \
        --action tab \
        --encoding scalar \
        --cursor-row 0 \
        --cursor-col 0 \
        --cols "$cols" \
        --rows "$rows" \
        --accept-single \
        --no-tty-draw \
        --shell fish \
        --cwd="$pre_cwd" \
        --home="$HOME" \
        --options="" \
        --buffer="$buf" \
        --cursor "$cursor" \
        --word-start "$word_start" \
        --word-end "$word_end" \
        --command-position "$cmd_pos" \
        --command-context="$cmd_ctx" \
        --quote-state "$quote_state" \
        --token-topology "$topology" \
        --context-support "$context_support" 2>/dev/null)

    if test -z "$ask_reply"
        commandline -f complete
        return
    end

    set -l final_reply "$ask_reply"

    if string match -q 'GATHER *' -- "$ask_reply"
        set -l fallback_prefix ""
        for tok in (string split ' ' -- "$ask_reply")
            if string match -q 'fallback_cmd_hex=*' -- "$tok"
                set fallback_prefix (_zacrs_fish_decode_hex (string replace 'fallback_cmd_hex=' '' -- "$tok") | string collect -N)
            end
        end

        set -l native_cmd (commandline -cp | _zacrs_fish_chomp | string collect -N)
        set -l native_lines (complete --do-complete="$native_cmd" 2>/dev/null)
        set -l post_cwd "$PWD"
        set -l post_buf (commandline -b | _zacrs_fish_chomp | string collect -N)
        set -l post_cursor (commandline -C)
        set -l post_len (string length -- "$post_buf")
        set -l post_before ""
        if test "$post_cursor" -gt 0
            set post_before (string sub -s 1 -l "$post_cursor" -- "$post_buf" | _zacrs_fish_chomp | string collect -N)
        end
        set -l post_after ""
        if test "$post_cursor" -lt "$post_len"
            set post_after (string sub -s (math "$post_cursor + 1") -- "$post_buf" | _zacrs_fish_chomp | string collect -N)
        end

        set -l supply_args \
            --session-id "$_zacrs_fish_session" \
            --seq "$seq" \
            --shell fish \
            --cwd="$post_cwd" \
            --home="$HOME" \
            --options="" \
            --before-cursor="$post_before" \
            --after-cursor="$post_after" \
            --no-tty-draw

        if test (count $native_lines) -gt 0
            set final_reply (printf '%s\n' $native_lines | $ZACRS_BIN dialogue supply $supply_args --payload-kind unquoted 2>/dev/null)
        else if test -n "$fallback_prefix"
            set final_reply (_zacrs_fish_collect_symbols "$fallback_prefix" | $ZACRS_BIN dialogue supply $supply_args --fallback-symbols 2>/dev/null)
        else
            set final_reply (printf '' | $ZACRS_BIN dialogue supply $supply_args 2>/dev/null)
        end
    end

    if string match -q 'EDIT *' -- "$final_reply"
        _zacrs_fish_apply_edit "$final_reply" "$buf" "$cursor" "$pre_cwd" "$quote_state"
    else
        commandline -f complete
    end
end

bind \t _zacrs_fish_complete
