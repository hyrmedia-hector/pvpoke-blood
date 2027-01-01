#!/usr/bin/env bash
# Play seeded AI battles with varied teams, levels, moves and seeds. Compare
# the results and the state at each observer call with the recorded hash. Pass
# an earlier Blood commit to compare each battle with that engine instead.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
blood build --release pvpoke_cli.verify_training.main -o "$work/current"
"$work/current" 0 4000 > "$work/training.txt"
test "$(wc -l < "$work/training.txt")" -eq 4000
if [[ $# == 0 ]]; then
  root=$PWD
  (cd "$work" && shasum -a 256 -c "$root/tests/training.sha256")
elif [[ $# == 1 ]]; then
  ref=$(git rev-parse --verify --end-of-options "$1^{commit}")
  mkdir "$work/previous"
  git archive "$ref" | tar -x -C "$work/previous"
  cp verify_training.blood "$work/previous/"
  (cd "$work/previous" && blood build --release pvpoke_cli.verify_training.main -o "$work/old")
  "$work/old" 0 4000 | cmp - "$work/training.txt"
  echo "All 4000 training battles match $1."
else
  echo "Usage: scripts/verify-training.sh [earlier Blood commit]" >&2
  exit 2
fi
