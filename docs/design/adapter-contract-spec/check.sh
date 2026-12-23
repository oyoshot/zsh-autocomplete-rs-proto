#!/bin/sh
# Check every configuration of the specifications here against the result the
# contract relies on.
#
# usage: sh check.sh
#        TLC='java -cp tla2tools.jar tlc2.TLC' sh check.sh
#
# TLC defaults to the `tlc` command.
set -u
cd "$(dirname "$0")" || exit 1
scratch=$(mktemp -d "${TMPDIR:-/tmp}/adapter-contract.XXXXXX") || exit 1
trap 'rm -rf "$scratch"' EXIT
trap 'exit 1' HUP INT TERM
status=0
# Each line: specification, configuration, and "holds" or the invariant that
# must be the one violated.
while read -r spec config expected; do
    [ -n "$config" ] || continue
    # $TLC is split on purpose: it may be a command with arguments.
    # TLC names its state directory by the second it starts, and must not
    # read the list of configurations below as its input.
    output=$(${TLC:-tlc} -workers auto -metadir "$scratch/$config" \
        -config "$config.cfg" "$spec.tla" 2>&1 </dev/null)
    if printf '%s\n' "$output" | grep -q 'No error has been found'; then
        actual=holds
    else
        actual=$(printf '%s\n' "$output" |
            sed -n 's/^Error: Invariant \(.*\) is violated\.$/\1/p' | head -n 1)
        if [ -z "$actual" ]; then
            actual=error
            printf '%s\n' "$output" | tail -20
        fi
    fi
    if [ "$actual" = "$expected" ]; then
        echo "ok: $config $actual"
    else
        echo "not ok: $config is $actual, expected $expected"
        status=1
    fi
done <<'CONFIGS'
AdapterContract Rule8Quiet holds
AdapterContract Rule8 holds
AdapterContract WithoutEngineCompare Safe
AdapterContract WithoutPostGather Safe
AdapterContract WithoutEditCheck Safe
AdapterContract OutsideChanges Safe
AdapterContract WrongDeclaration Safe
WireVersions WireUpgrades holds
WireVersions WireDowngrade holds
WireVersions WireStalePlan TurnedAwayOnlyAfterChange
WireVersions WireNoCapability TurnedAwayOnlyAfterChange
WireVersions WireTokens NoMisread
WireVersions WireTokensUpgrades holds
WireVersions WireDowngradeTab ClientAccepts
WireVersions WireAsksClient holds
Asking Asks holds
Asking AsksWithoutWidget holds
Asking AsksAnswers NeverAnswered
Asking AsksBeforeFix AtRest
Asking AsksHookSkipped AtRest
Asking AsksBorrowedSkipped AtRest
Asking AsksBorrowedSkippedInsertions holds
Asking AsksGrows AtRest
Asking AsksResized AtRest
StagedDialogue DialogueSafe holds
StagedDialogue DialogueUninterruptible holds
StagedDialogue DialogueNoSeqGuard Safe
StagedDialogue DialogueNoPostSnapshot Safe
StagedDialogue DialogueNoDirStamp Safe
CONFIGS
exit $status
