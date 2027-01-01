#!/usr/bin/env bash
# Compare the alternate results of a matchup with the Rust library at the
# pinned commit. Each offset changes the opponents, moves and start values.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( $# == 0 )); then set -- 0; fi
for offset in "$@"; do
  if [[ ! $offset =~ ^[0-9]{1,5}$ ]]; then
    echo "Usage: scripts/compare-alternates.sh [OFFSET ...]" >&2
    exit 2
  fi
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
scripts/rust-reference.sh "$work" alternates
blood build --release pvpoke_cli.verify_alternates.main -o "$work/alternates"
compare() {
  local out="$work/$1-$2"
  "$work/target/release/alternates" data/gamemaster.json "$1" "$2" > "$out.rust"
  "$work/alternates" "$1" "$2" > "$out.blood"
  cmp "$out.rust" "$out.blood"
}
for offset in "$@"; do
  echo "Compare alternates at offset $offset"
  jobs=()
  for cp in 500 1500 2500 10000; do
    compare "$cp" "$offset" &
    jobs+=("$!")
  done
  for job in "${jobs[@]}"; do wait "$job"; done
done
species=$(jq '.pokemon | length' data/gamemaster.json)
total=$(cat "$work"/*.rust | awk 'END {print NR}')
test "$total" -eq $((species * 4 * $#))
echo "All $total alternates runs match Rust."
