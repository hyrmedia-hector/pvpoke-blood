# pvpoke-blood — Experimental

A [Blood](https://github.com/anomalyco/blood) library and command-line tool for Pokémon GO PvP battles, IVs, teams, and cup rankings. This fork starts at [pvpoke-rust 2419423](https://github.com/HYRMedia-LLC/pvpoke-rust/tree/2419423a84657426c4c47f61d2dabcf6bd6e3835). It uses the [PvPoke](https://github.com/pvpoke/pvpoke) game master in this repository.

> **Experimental.** The battle engine and rankings can give different results from Rust and PvPoke. In 19,200 Great League battles, 17,499 outcomes agreed with Rust. See the [comparison and limits](docs/verification.md).

## Run the example

Install [Blood 0.0.25](https://github.com/anomalyco/blood/releases/tag/v0.0.25) and Clang. The [workspace](workspace.blood) selects the compiler version. Run these commands at the repository root.

```sh
blood test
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
blood run -- team 1500 venusaur,blastoise charizard,medicham
```

Use species IDs from the game master. Use 500, 1500, 2500, or 10000 for CP. The last value selects Master League. Use 0, 1, or 2 shields for a battle.

For a ranking, select `leads`, `closers`, `switches`, `chargers`, `attackers`, or `overall`. Omit the species IDs to rank all eligible species. Each overall row includes the five scenario scores in that order and a consistency score. The team battle reports the left player as 0, the right player as 1, and a tie as null.

Use `PVPOKE_DATA` to select another game master. For `rank` and `counters`, set `PVPOKE_RANKINGS` to a ranking file or `PVPOKE_OVERRIDES` to a JSON array of move overrides. Run `blood run -- trim rankings.json` to keep only the fields used for ranking.

- [Use the Blood library](docs/library.md)
- [Build, verify, and update the data](docs/verification.md)
- [Read the engine source](engine/)

This independent port retains the [MIT license](LICENSE). Copyright © 2019 pvpoke.
