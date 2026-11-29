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
scratch="${TMPDIR:-/tmp}/adapter-contract-$$"
status=0
while read -r spec config expected; do
    [ -n "$config" ] || continue
    output=$(${TLC:-tlc} -workers auto -metadir "$scratch" \
        -config "$config.cfg" "$spec.tla" 2>&1)
    if printf '%s\n' "$output" | grep -q 'No error has been found'; then
        actual=holds
    elif printf '%s\n' "$output" | grep -q 'Invariant .* is violated'; then
        actual=violated
    else
        actual=error
        printf '%s\n' "$output" | tail -20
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
AdapterContract WithoutEngineCompare violated
AdapterContract WithoutPostGather violated
AdapterContract WithoutEditCheck violated
AdapterContract OutsideChanges violated
AdapterContract WrongDeclaration violated
WireVersions WireUpgrades holds
WireVersions WireDowngrade holds
WireVersions WireDowngradeTab violated
WireVersions WireTokens violated
WireVersions WireTokensUpgrades holds
WireVersions WireNoCapability violated
CONFIGS
rm -rf "$scratch"
exit $status
