#!/usr/bin/env bash
# Use src/data from the PvPoke commit in data/SOURCE.json.
# The optional second argument is the head directory from the Rust API driver.
set -euo pipefail
if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "usage: $0 <PvPoke src/data> [Rust evidence/head]" >&2
  exit 2
fi
data=$(realpath "$1")
reference=''
if [[ $# == 2 ]]; then reference=$(realpath "$2"); fi
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export LC_ALL=C

cmp data/gamemaster.json "$data/gamemaster.json"
# Check the file list too. A checksum check alone ignores extra files.
awk '{ print $2 }' tests/rankings.sha256 | sort > "$work/expected"
check_files() {
  (cd "$1" && find ./rankings -type f | sort) > "$work/files"
  diff -u "$work/expected" "$work/files"
}
if [[ -n $reference ]]; then
  check_files "$reference"
  (cd "$reference" && shasum -a 256 -c "$root/tests/rankings.sha256" > /dev/null)
fi

formats=()
while IFS= read -r format; do formats+=("$format"); done < tests/formats.txt
formats+=(custom/1500)
blood build pvpoke_cli.verify_rank.main -o "$work/verify_rank"
"$work/verify_rank" "$data" "$work/output" "${formats[@]}" | tee "$work/engine.txt"
diff -u tests/ranking-counts.txt "$work/engine.txt"
check_files "$work/output"
if [[ -n $reference ]]; then
  diff -rq "$reference/rankings" "$work/output/rankings"
else
  (cd "$work/output" && shasum -a 256 -c "$root/tests/rankings.sha256")
fi
echo "All $(awk 'END { print NR }' "$work/expected") ranking files match Rust."
