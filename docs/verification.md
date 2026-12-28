# Verify the experimental port

Run `scripts/verify.sh` at the repository root. It needs Blood 0.0.25, Clang, Bash, Git, jq, and shasum. It checks the data blob, runs the compiler checks and tests, builds both programs, and checks the public API and CLI. It removes its temporary files on exit.

## Reference results

The baseline is [Rust commit 2419423](https://github.com/HYRMedia-LLC/pvpoke-rust/tree/2419423a84657426c4c47f61d2dabcf6bd6e3835) with the [recorded game master](../data/SOURCE.json). The [expected hashes](../tests/results.sha256) come from the Rust API driver. The Blood reference program generates the same text files from the game master.

| Check | Result |
| --- | --- |
| Species and moves | 1,755 species and 363 moves |
| Example battle and two rankings | All four lines match |
| Level 1 CP for all species | Exact match |
| Top three IV spreads where available, at 500, 1500 and 2500 CP | All three files match |
| Eligible species in [39 formats](../tests/formats.txt) | All IDs match in order |
| Winning side or tie | 17,499 of 19,200 agree |
| Full battle result, including HP, energy, ratings, and turn count | 10,931 of 19,200 match |

To repeat the battle comparison, run the [Rust API driver](https://github.com/HYRMedia-LLC/pvpoke-rust/blob/2419423a84657426c4c47f61d2dabcf6bd6e3835/.agents/skills/verify/drive-api.sh) at that commit. Keep the evidence directory. Download the [Great League ranking](https://raw.githubusercontent.com/pvpoke/pvpoke/2b9adddd7822643eb81a606d2669f2cdca561c84/src/data/rankings/all/overall/rankings-1500.json) from the same data revision. In this checkout, run the following command with the two file paths.

```sh
scripts/compare-battles.sh rankings-1500.json /path/to/evidence/head/battles.txt
```

The program uses the first 80 species and their recorded movesets. It plays every ordered pair with zero, one, and two shields. The script reports agreement separately from the exact regression checks.

## Limits

The Blood engine uses a bounded search for charged moves. Its action timing, shield decisions, form changes, and stat effects can differ from Rust. Training uses deterministic decisions and supports a subset of the AI strategies. It does not reproduce seeded real-time play.

Rankings run on one thread. Move selection, opponent weights, key matchups, and consistency scores can differ from PvPoke. Output rows omit some source fields, including full move usage totals and editor notes. The comparison tests do not establish equivalent rankings. Use the Rust version for results that must match the original port.

## Data updates

Run `scripts/sync-gamemaster.sh` to read the latest PvPoke game master. You can supply an upstream commit ID. The script checks the recorded Git blob and commit history before it replaces the two data files. After an update, repeat the reference checks with the same data on both sides. Review differences before you update the expected output or hashes.
