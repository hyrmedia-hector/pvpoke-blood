#!/usr/bin/env bash
# Compare the public Blood API and the CLI with results from the Rust fork point.
set -euo pipefail
cd "$(dirname "$0")/.."
unset PVPOKE_DATA PVPOKE_RANKINGS PVPOKE_OVERRIDES
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

test "$(git hash-object data/gamemaster.json)" = "$(jq -r .blob data/SOURCE.json)"
blood check
blood lint
blood test
blood build -o "$work/pvpoke"
blood build pvpoke_cli.reference.main -o "$work/reference"
"$work/pvpoke" > "$work/battle.txt"
cmp tests/battle.txt "$work/battle.txt"
cat "$work/battle.txt"
"$work/pvpoke" rank fantasy 1500 closers > "$work/ranking.json"
jq -e 'length == 199 and .[0].score == 100 and all(.[]; .rating >= 0 and .rating <= 1000)' "$work/ranking.json" >/dev/null
"$work/pvpoke" trim "$work/ranking.json" > "$work/trim.json"
PVPOKE_RANKINGS="$work/trim.json" "$work/pvpoke" rank fantasy 1500 overall steelix azumarill |
  jq -e 'length == 2 and all(.[]; .scores | length == 6)' >/dev/null
"$work/pvpoke" team 1500 venusaur,blastoise charizard,medicham |
  jq -e '.turns > 0 and .turns < 480 and .left_hp != .right_hp' >/dev/null
if "$work/pvpoke" battle missing charizard > "$work/out" 2> "$work/err"; then
  echo "unexpected success for an unknown species" >&2
  exit 1
fi
grep -q 'unknown species missing' "$work/err"

formats=()
while IFS= read -r format; do formats+=("$format"); done < tests/formats.txt
"$work/reference" "${formats[@]}" > "$work/rosters.txt"
"$work/reference" cp > "$work/level-1.txt"
for cp in 500 1500 2500; do
  "$work/reference" "ivs-$cp" > "$work/ivs-$cp.txt"
done
(cd "$work" && shasum -a 256 -c "$root/tests/results.sha256")
