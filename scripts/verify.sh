#!/usr/bin/env bash
# Compare the public Blood API and the CLI with results from the pinned Rust commit.
set -euo pipefail
cd "$(dirname "$0")/.."
unset PVPOKE_DATA PVPOKE_RANKINGS PVPOKE_OVERRIDES PVPOKE_SOURCES
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

test "$(git hash-object data/gamemaster.json)" = "$(jq -r .blob data/SOURCE.json)"
if [[ $# == 1 && $1 == --doctor ]]; then
  blood --version
  clang --version
  jq -er '"Loaded \(.pokemon | length) species and \(.moves | length) moves"' data/gamemaster.json
  blood check
  exit 0
fi
if [[ $# != 0 ]]; then
  echo "usage: $0 [--doctor]" >&2
  exit 2
fi
blood check
blood lint
blood test --skip-tag wide
blood build -o "$work/pvpoke"
blood build pvpoke_cli.reference.main -o "$work/reference"
mkdir "$work/empty"
(cd "$work/empty" && PVPOKE_DATA="$root/data/gamemaster.json" "$work/pvpoke") > "$work/battle.txt"
test -z "$(ls -A "$work/empty")"
cmp tests/battle.txt "$work/battle.txt"
cat "$work/battle.txt"
"$work/pvpoke" rank fantasy 1500 closers > "$work/ranking.json"
jq -e 'length == 199 and .[0].score == 100 and all(.[]; .rating >= 0 and .rating <= 1000)' "$work/ranking.json" >/dev/null
"$work/pvpoke" trim "$work/ranking.json" > "$work/trim.json"
PVPOKE_RANKINGS="$work/trim.json" "$work/pvpoke" rank fantasy 1500 overall steelix azumarill |
  jq -e 'length == 2 and all(.[]; .scores | length == 6)' >/dev/null
"$work/pvpoke" team 1500 venusaur,blastoise charizard,medicham |
  jq -e '.turns > 0 and .turns < 480 and .hp[0] != .hp[1] and .draws > 0 and .winner != null' >/dev/null
if "$work/pvpoke" battle missing charizard > "$work/out" 2> "$work/err"; then
  echo "unexpected success for an unknown species" >&2
  exit 1
fi
grep -q 'pokemon: missing not found' "$work/err"

# The CLI must keep the full diagnostic from each file reader.
printf '\357\273\277{\r\n"雪":,}' > "$work/bad.json"
if PVPOKE_DATA="$work/bad.json" "$work/pvpoke" > "$work/out" 2> "$work/err"; then
  echo "unexpected success for malformed game data" >&2
  exit 1
fi
test ! -s "$work/out"
printf '%s\n' 'gamemaster: expected value at line 2 column 7' | cmp - "$work/err"
printf '[{"speciesId":"\377"}]' > "$work/bad.json"
if "$work/pvpoke" trim "$work/bad.json" > "$work/out" 2> "$work/err"; then
  echo "unexpected success for malformed ranking data" >&2
  exit 1
fi
test ! -s "$work/out"
printf '%s\n' 'gamemaster: invalid unicode code point at line 1 column 16' | cmp - "$work/err"

"$work/reference" battles tests/battle-input.json > "$work/battles.txt"
"$work/reference" varied > "$work/varied.txt"
test "$(wc -l < "$work/battles.txt")" -eq 19200
test "$(wc -l < "$work/varied.txt")" -eq 21060

formats=()
while IFS= read -r format; do formats+=("$format"); done < tests/formats.txt
"$work/reference" "${formats[@]}" > "$work/rosters.txt"
"$work/reference" cp > "$work/level-1.txt"
for cp in 500 1500 2500; do
  "$work/reference" "ivs-$cp" > "$work/ivs-$cp.txt"
done
(cd "$work" && shasum -a 256 -c "$root/tests/results.sha256")
