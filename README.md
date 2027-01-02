# pvpoke-blood — Experimental

[![written in Blood](docs/badges/written-in-blood.svg)](https://github.com/build-on-blood)

A [Blood](https://github.com/anomalyco/blood) library and command-line tool for Pokémon GO PvP battles, IVs, teams, and cup rankings. This fork starts at [pvpoke-rust 2419423](https://github.com/HYRMedia-LLC/pvpoke-rust/tree/2419423a84657426c4c47f61d2dabcf6bd6e3835). It uses the [PvPoke](https://github.com/pvpoke/pvpoke) game master in this repository.

> **Experimental.** The Blood engine matches the results of the [pinned Rust commit](https://github.com/HYRMedia-LLC/pvpoke-rust/tree/f18ad40f09a0f359a53e21f1a4e8be6f7ad47b17) for all 19,200 Great League battles and all 301 ranking files. The checks also cover 758,160 varied battle cases, 69,804 alternates runs, 4,000 training battles, 8,914 team rankings, 6,266 small custom rankings, 22,140 move usage cases, 116,260 IV spreads, and 10,647 JSON inputs. The last bits of some team scores can differ. See [verification](docs/verification.md) for the inputs, the scope, and the known differences.

## Run the example

Install [Blood 0.0.25](https://github.com/anomalyco/blood/releases/tag/v0.0.25) and Clang. The [workspace](workspace.blood) selects the compiler version. Run these commands at the repository root.

```sh
blood test --skip-tag wide
blood run
```

```text
Loaded 1755 species and 363 moves
Charizard won with 89 HP
closers #1 Charizard (591)
closers #2 Venusaur (408)
```

The battle uses the first moves in ID order. The ranking selects moves with Yawn as the baseline. The two ratings apply only to this pair.

## Use the command line

```sh
blood run -- battle venusaur charizard 1500 1
blood run -- iv medicham 1500
blood run -- roster fantasy 1500
blood run -- rank all 1500 closers venusaur charizard
blood run -- rank fantasy 1500 overall
blood run -- check-team all 1500 venusaur,blastoise,charizard
blood run -- counters fantasy 1500 steelix,azumarill
blood run -- team 1500 venusaur,blastoise charizard,medicham 9
```

Use species IDs from the game master. Use 500, 1500, 2500, or 10000 for CP. The last value selects Master League. Use 0, 1, or 2 shields for a battle.

For a ranking, select `leads`, `closers`, `switches`, `chargers`, `attackers`, `overall`, or `consistency`. Omit the species IDs to rank all eligible species. Each overall row includes the five scenario scores in that order and a consistency score. The optional last argument of `team` is a 32-bit seed. The default is 0. Both players use the Champion level. The team battle reports the left player as 0, the right player as 1, and a tie as null.

Set `PVPOKE_SOURCES` to the PvPoke `src/data` directory for published moves, aliases, overrides, and ranking filters. Use the same data revision for the game master. Without that directory, the rank command uses automatic moves unless you supply a ranking file.

Use `PVPOKE_DATA` to select another game master. For `rank` and `counters`, set `PVPOKE_RANKINGS` to a ranking file or `PVPOKE_OVERRIDES` to a JSON array of move overrides. Run `blood run -- trim rankings.json` to keep only the fields used for ranking.

- [Use the Blood library](docs/library.md)
- [Build, verify, and update the data](docs/verification.md)
- [Compare release performance with Rust](docs/verification.md#compare-release-performance)
- [Read the engine source](engine/)

This independent port retains the [MIT license](LICENSE). Copyright © 2019 pvpoke.

The "written in Blood" badge is from the [Build on Blood brand kit](https://github.com/build-on-blood/brand-kit). It is used unchanged under its [MIT license](docs/badges/LICENSE-build-on-blood.txt).
