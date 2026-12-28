#!/usr/bin/env bash
# The second argument is the head/battles.txt file from the Rust API driver.
set -euo pipefail
if [[ $# != 2 ]]; then
  echo "usage: $0 <overall Great League JSON> <Rust battles.txt>" >&2
  exit 2
fi
ranking=$(realpath "$1")
reference=$(realpath "$2")
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
blood build pvpoke_cli.reference.main -o "$work/reference"
"$work/reference" battles "$ranking" > "$work/actual"
paste "$reference" "$work/actual" | awk -F '\t' '
  {
    split($1, a, ",")
    split($2, b, ",")
    if (a[1] == b[1]) winners++
    if ($1 == $2) exact++
    if ($1 == "" || $2 == "") missing++
  }
  END {
    if (missing || NR != 19200) exit 1
    printf "%d of %d outcomes agree. %d rows match in full.\n", winners, NR, exact
  }
'
cmp "$reference" "$work/actual"
