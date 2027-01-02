#!/usr/bin/env bash
# Build one program of tests/oracle with the pinned Rust library.
# The program is <work directory>/target/release/<name>.
set -euo pipefail
if [[ $# != 2 ]]; then
  echo "usage: $0 <work directory> <oracle name>" >&2
  exit 2
fi
work=$(realpath "$1")
cd "$(dirname "$0")/.."
base=79fd1e59cd7d548ead990c9d222c9b47a5fbd118
git init --quiet "$work/rust"
git -C "$work/rust" fetch --quiet --depth 1 https://github.com/HYRMedia-LLC/pvpoke-rust.git "$base"
git -C "$work/rust" checkout --quiet FETCH_HEAD
mkdir -p "$work/rust/src/bin"
cp "tests/oracle/$2.rs" "$work/rust/src/bin/"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust/rust-toolchain.toml")
cd "$work/rust"
RUSTC=$(rustup which --toolchain "$channel" rustc)
export RUSTC
rustup run "$channel" cargo build --locked --release --quiet --bin "$2" --target-dir "$work/target"
