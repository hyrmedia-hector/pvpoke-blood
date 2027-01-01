#!/usr/bin/env bash
# An alternates run reuses a battle when it knows that the result is the same.
# Play each battle of varied runs alone and compare the full state of both
# sides. This needs no Rust. Each round has one run for each species.
set -euo pipefail
cd "$(dirname "$0")/.."
rounds=${1:-10}
if (( $# > 1 )) || [[ ! $rounds =~ ^[1-9][0-9]{0,3}$ ]]; then
  echo "Usage: scripts/verify-replays.sh [ROUNDS]" >&2
  exit 2
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
blood build --release pvpoke_cli.verify_replays.main -o "$work/replays"
jobs=()
for cp in 500 1500 2500 10000; do
  "$work/replays" "$cp" 0 "$rounds" > "$work/$cp" &
  jobs+=("$!")
done
failed=0
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
cat "$work"/[0-9]*
if (( failed )); then
  echo "Some battles of the runs differ from the battle alone." >&2
  exit 1
fi
awk '/ runs, /{runs += $1; battles += $3} END {print "All " battles " battles of " runs " runs match the battle alone."}' "$work"/[0-9]*
