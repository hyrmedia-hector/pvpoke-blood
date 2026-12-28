#!/usr/bin/env bash
# Compare separate opponents and shared slots. Each offset changes the
# opponents, initial conditions and random seeds.
set -euo pipefail
cd "$(dirname "$0")/.."
rules=(pvpoke)
case ${1:-} in
  --both) rules=(pvpoke pvprank); shift ;;
  --pvprank) rules=(pvprank); shift ;;
  --pvpoke) shift ;;
esac
if (( $# == 0 )); then set -- 0; fi
for offset in "$@"; do
  if [[ ! $offset =~ ^[0-9]{1,5}$ ]] || (( 10#$offset > 65535 )); then
    echo "Usage: scripts/compare-varied.sh [--pvpoke|--pvprank|--both] [OFFSET ...]" >&2
    exit 2
  fi
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=2419423a84657426c4c47f61d2dabcf6bd6e3835
git archive "$base" | tar -x -C "$work"
mkdir -p "$work/src/bin"
cp tests/oracle/varied.rs "$work/src/bin/varied.rs"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust-toolchain.toml")
(
  cd "$work"
  RUSTC=$(rustup which --toolchain "$channel" rustc)
  export RUSTC
  rustup run "$channel" cargo build --release --quiet --locked --bin varied --target-dir "$work/target"
)
blood build --release pvpoke_cli.reference.main -o "$work/reference"
total=0
for rule in "${rules[@]}"; do
  for offset in "$@"; do
    for kind in varied mirror; do
      echo "Compare $rule $kind at offset $offset"
      "$work/target/release/varied" data/gamemaster.json "$kind" "$offset" "$rule" > "$work/rust.txt"
      "$work/reference" "$kind" "$offset" "$rule" > "$work/blood.txt"
      cmp "$work/rust.txt" "$work/blood.txt"
      count=$(awk 'END {print NR}' "$work/rust.txt")
      test "$count" -eq 14040
      total=$((total + count))
    done
  done
done
echo "All $total cases match Rust."
