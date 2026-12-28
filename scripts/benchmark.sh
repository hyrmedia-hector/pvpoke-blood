#!/usr/bin/env bash
# Run the same public API workloads on release builds. File I/O and setup
# are outside the timed loops. Pass an earlier Blood commit for a third run.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=2419423a84657426c4c47f61d2dabcf6bd6e3835
git archive "$base" | tar -x -C "$work"
mkdir -p "$work/src/bin"
cp tests/oracle/benchmark.rs "$work/src/bin/benchmark.rs"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust-toolchain.toml")
(
  cd "$work"
  RUSTC=$(rustup which --toolchain "$channel" rustc)
  export RUSTC
  rustup run "$channel" cargo build --locked --release --quiet --bin benchmark --target-dir "$work/target"
)
blood build --release pvpoke_cli.benchmark.main -o "$work/current"
if [[ $# == 1 ]]; then
  ref=$(git rev-parse --verify --end-of-options "$1^{commit}")
  mkdir "$work/previous"
  git archive "$ref" | tar -x -C "$work/previous"
  cp benchmark.blood "$work/previous/"
  (cd "$work/previous" && blood build --release pvpoke_cli.benchmark.main -o "$work/old")
elif [[ $# != 0 ]]; then
  echo "Usage: scripts/benchmark.sh [earlier Blood commit]" >&2
  exit 2
fi
python3 scripts/measure.py "$work"
