#!/usr/bin/env bash
# Fetch the same input files as the Rust API driver. Run the Blood engine only.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sha=$(jq -er .commit data/SOURCE.json)
[[ $sha =~ ^[0-9a-f]{40}$ ]]
git init -q "$work/pvpoke"
upstream=(git -C "$work/pvpoke")
"${upstream[@]}" fetch --quiet --depth 1 --filter=blob:none https://github.com/pvpoke/pvpoke.git "$sha"
"${upstream[@]}" sparse-checkout set --no-cone /src/data/gamemaster.json /src/data/rankings/ /src/data/overrides/
"${upstream[@]}" checkout --quiet FETCH_HEAD
scripts/compare-rankings.sh "$work/pvpoke/src/data" "$@"
