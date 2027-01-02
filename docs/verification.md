# Verify the experimental port

Use [Rust commit c8476d1](https://github.com/HYRMedia-LLC/pvpoke-rust/tree/c8476d148db2dfe08c4516707fce3997245d5b9b) and the [recorded game master](../data/SOURCE.json) as the reference. Use Blood 0.0.25, Clang, Bash, Git, jq, realpath, and shasum. Run the commands at the root of this repository.

```sh
scripts/verify.sh --doctor
scripts/verify.sh
scripts/verify-rankings.sh
```

The first command checks the tools and the game master. The second command runs the compiler checks, lint, and tests. It builds the CLI and the [API test program](../reference.blood). It checks the example, CLI behavior, and [reference hashes](../tests/results.sha256). The third command downloads the ranking inputs from the recorded PvPoke commit. It checks the [battle counts](../tests/ranking-counts.txt), file list, and [ranking hashes](../tests/rankings.sha256). These checks use Blood only.

## Results against the pinned Rust commit

| Check | Exact matches |
| --- | --- |
| Level 1 CP | 1,755 species |
| Top three IV spreads where available at 500, 1500, and 2500 CP | 5,265 rows |
| Eligible species in order | [42 formats](../tests/formats.txt) |
| Great League winner, HP, energy, ratings, and turn count | 19,200 of 19,200 battles |
| Varied starting conditions, random decisions, and selected plays | 758,160 of 758,160 cases across both rulesets |
| Alternate movesets, bait modes, and plays | 69,804 of 69,804 runs |
| Move usage in pool order | 22,140 of 22,140 cases |
| IVs for six sort keys | 116,260 spreads from 10,530 queries |
| Seeded training battles in the unit tests | 150 of 150 battles |
| Training battles with varied teams, levels, and seeds, including 47 that stop with an error, and the state at each AI decision and step | 4,000 of 4,000 battles |
| Team rankings, including 62 errors | 8,914 of 8,914 calls, [except for the last bits of some scores](#known-differences) |
| Similarity of team members | 22,005 of 22,005 pairs, with the same exception |
| Traits and moveset names | 28,080 of 28,080 cases |
| Small rankings with custom moves, including 690 errors | 6,266 of 6,266 outputs |
| Small rankings with Morpeko in Hangry Mode, including 146 errors, with one and with four workers | 7,416 of 7,416 outputs |
| JSON reads, including 8,314 error messages and 288 trimmed outputs | 10,647 of 10,647 inputs |
| Ranking output for 42 published formats and one custom cup | 301 of 301 files, byte for byte |

The [Great League input](../tests/battle-input.json) contains the first 80 species and their movesets from the [upstream ranking](https://github.com/pvpoke/pvpoke/blob/bc7de871655a087823b94f382e2967fbf2bf5c33/src/data/rankings/all/overall/rankings-1500.json). The test plays each ordered pair with zero, one, and two shields. The varied cases use all species at 500, 1500, 2500, and 10000 CP. They include initial energy, stat changes, cooldowns, and unequal shields. The extended test runs 21,060 cases for each combination of nine seed offsets, two rulesets, and two slot configurations. The slots refer to separate fighters or to the same fighter.

The [training tests](../training_tests.blood) replay [144 teams](../tests/training.json) across four AI levels. They check HP, shields, switches, faint order, turns, time, and random draws. The [engine tests](../engine/training_tests.blood) cover six more battles. Run `scripts/verify-training.sh` to play [4,000 more AI battles](../verify_training.blood) with varied teams, moves, CP limits, AI levels, priorities, and seeds. It compares a [hash](../tests/training.sha256) of all results and of the state at each AI decision and each step. Run `scripts/compare-training.sh` to compare the same battles with Rust. Do this before you replace the hash. Pass a Blood commit to compare with that engine. The ranking runs include 75,257,285 battles.

Most battles run as a [duel](../engine/duel.blood), which is a compact form of the turn loop. The turn loop runs all other battles. Both use the same functions for the [damage](../engine/damage.blood), the [move order](../engine/reset.blood), the [choice between planned moves](../engine/strategy_rules.blood), and the [shield limits](../engine/shield.blood). The other rules exist two times, so a change to one of them must go into both. The [duel tests](../engine/duel_tests.blood) play varied battles both ways and compare the full state, the actions, the move queue, and the questions that a battle asked about its bait modes and plays. The [ranked duel tests](../engine/duel_rank_tests.blood) also compare the move order, ratings, and move usage. Both also use changed game data with values outside the limits of a duel, which must go to the turn loop. The training AI plays its [scenarios](../engine/scenario_duel.blood) as duels and plays equal battles one time. The [scenario tests](../engine/scenario_tests.blood) compare the results, the live state, and the random source with the turn loop. The team ranker plays its pairs as duels too. The [team duel tests](../engine/teamrank_duel_tests.blood) compare each result, both fighters, and the recommended moves with the full battle. Both can play the forms of Mimikyu, Morpeko, and Cramorant as [profiles of one side](../engine/duel_forms.blood).

Run `scripts/compare-duels.sh` after a change to a battle rule. It plays 2,019,840 battles with all species at the four CP limits in less than one minute. The starts vary the shields, energy, cooldowns, stat stages, bait modes, plays, and movesets, and include mirror matches. The script also compares 55,031 ranked pairs in all scenarios. It also plays all species against Mimikyu, Cramorant, Morpeko, and Melmetal as team duels and as full battles. It fails if fewer than 70% of the battles run as duels. It does not use Rust. `scripts/verify.sh` skips these tests.

An [alternates run](../engine/alternates.blood) plays its battles as duels. It uses a result again when the questions that the battle asked have the same answers, and it keeps the start of a battle while `prepare` gives the same side. Run `scripts/verify-replays.sh` after a change to the alternates, a battle rule, or a field of `Side` or `Fighter`. The [program](../verify_replays.blood) plays 17,599,761 battles of 69,908 runs again, each one alone in the turn loop, and compares the full state of both sides. The runs vary the movesets, battle limits, start values, policies, random decisions, and the changes of `prepare`. The script does not use Rust and needs less than one minute. The [side tests](../engine/side_state_tests.blood) fail if a new field is not in the [side comparison](../engine/side_state.blood).

## Known differences

- Scores use a power function. Blood has [its own](../engine/power.blood), which rounds correctly on each platform. Rust and PvPoke use the function of the operating system, which can give a different last bit. In the comparison of team rankings on macOS, one of 229,634 output lines contains such a difference, which is one unit in the last place. The comparison script permits four units. The rounding of a ranking can make the difference larger: in 12,000 small rankings, two of 55,344 output lines contain a score that differs by 0.2. When the Rust program uses the function of Blood, all lines in both comparisons are equal.
- `replace_move` can select a move that is not in a pool. PvPoke and Rust keep the damage that this move had against the opponent of that time, also in later battles. Blood does the same for the moves of a form change. For other moves, which only a caller of `replace_move` can select, Blood calculates the damage at each reset.
- Blood finds a selected move by its ID. If you call `remove_move` for a charged move that is still selected and then add the same move again, Rust keeps the two copies apart and Blood does not. The results can then differ. To prevent this, select another move before you call `remove_move`.
- The traits of a fighter use its fastest and best charged moves. Rust keeps the two moves of the last reset. Blood keeps them only after an automatic selection. If you make a fighter without automatic moves and then select its moves, Blood uses the new moves and Rust uses the initial ones. The traits can then differ.

## Compare JSON diagnostics

Run `scripts/compare-json.sh` with rustup and Rust 1.100.1. The script [downloads the pinned Rust commit](../scripts/rust-reference.sh) and builds the [reference program](../tests/oracle/json.rs) with the locked Rust dependencies in a temporary directory. It also checks the [Unicode escape table](../engine/json_unicode.blood) against the pinned compiler. The Blood library and CLI do not need Rust.

The [Blood test program](../verify_json.blood) reads the same bytes through eight APIs. These APIs read the game master, ranking entries, ranking rows, trimmed rankings, overrides, groups, training archetypes, and team rules. The test compares acceptance and the complete first error message. For trimmed rankings it also compares the output bytes, including key order and number format. Inputs include truncated files, invalid UTF-8, escaped keys, duplicate fields, incorrect types, overflow, and deep nesting. It also checks the default rules for malformed cup documents.

These results apply to the listed inputs.

## Compare with a local Rust run

In a separate checkout of the Rust commit, run the [Rust API driver](https://github.com/HYRMedia-LLC/pvpoke-rust/blob/c8476d148db2dfe08c4516707fce3997245d5b9b/.agents/skills/verify/drive-api.sh). Keep the evidence directory that the driver prints. Set `head` to its `head` subdirectory. Run these commands in the Blood checkout.

```sh
head=/path/to/evidence/head
scripts/compare-battles.sh tests/battle-input.json "$head/battles.txt"
scripts/verify-rankings.sh "$head"
scripts/compare-varied.sh --both 0 1 2 3 4 5 6 7 8
scripts/compare-alternates.sh 0 1 2 3 4 5 6 7 8
scripts/compare-usage.sh
scripts/compare-duels.sh
scripts/verify-replays.sh
scripts/compare-ivs.sh
scripts/compare-custom.sh
scripts/compare-teams.sh
scripts/compare-training.sh
```

If you have the recorded PvPoke data locally, use `scripts/compare-rankings.sh /path/to/src/data "$head"` to skip the download. Both ranking commands compare every output file with Rust when you supply the evidence directory.

The `compare-varied`, `compare-alternates`, `compare-usage`, `compare-ivs`, `compare-custom`, `compare-teams`, and `compare-training` scripts need Cargo and Rust 1.100.1. `compare-custom` and `compare-teams` also need Python 3. Each script downloads the Rust commit and builds a test program in a temporary directory. The [battle test](../tests/oracle/varied.rs) compares all result rows, including setup errors. The [alternates test](../tests/oracle/alternates.rs) plays one matchup for each species at four CP limits. It varies the movesets, start values, shields, policies, and battle limit, and compares every rating, winner, and count. The [move test](../tests/oracle/usage.rs) checks move usage. The [IV test](../tests/oracle/ivs.rs) varies the CP and level caps, sort key, direction, filters, result count, and minimum IV. It compares floating-point values by bit pattern. The library and CLI have no Rust dependency.

The [team test](../tests/oracle/teams.rs) ranks 3,000 random teams up to three times each. It varies the contexts, shield modes, directions, settings, meta groups, ranking entries, excluded species, and cups. It compares the full result with its timelines and CSV text, then the similarity and the traits of the fighters. Last, it compares the traits of each species 16 times: four times at each of four CP limits, with varied movesets. The [training test](../tests/oracle/training.rs) plays the battles of `scripts/verify-training.sh`. The [custom ranking test](../tests/oracle/custom.rs) ranks 4,002 [small groups](../scripts/custom-cases.py) with custom moves. Many of them select Focus Blast with Zap Cannon, because this pair changes the rules for a move. The script then ranks 1,600 [groups with Morpeko in Hangry Mode](../scripts/form-cases.py), with a changed game master that releases this form. Its form move keeps its damage from one battle to the next, so these battles run one after the other in the order of PvPoke. The test compares each output and each error message.

## Compare release performance

Use the same checkout and Rust toolchain as above. Install Python 3. Stop other CPU-intensive work before the run.

```sh
scripts/benchmark.sh 2936b6b
```

The optional argument selects an earlier Blood commit. Omit it to compare only the current checkout with Rust. The script builds the [Blood driver](../benchmark.blood) and the [Rust driver](../tests/oracle/benchmark.rs) in release mode. Both use the same data files. The [measurement script](../scripts/measure.py) runs the programs in forward order and then in reverse order. Each program runs one warm-up and three timed samples in each block. The script checks all result checksums and reports the median of six samples in milliseconds. A checksum mismatch stops the run. Use the full output comparisons above to check behavior.

| Workload | Timed operation |
| --- | --- |
| `parse` | Parse and validate the game master from memory. Average ten calls per sample. |
| `pair` | Rank Venusaur and Charizard as closers. Average 1,000 runs per sample. |
| `battle` | Prepare and play 19,200 Great League battles with the list API. |
| `ivs` | Select the top three overall spreads for each species at 1500 CP. |
| `fantasy1` | Rank the Fantasy Cup at 1500 CP with one worker. |
| `fantasy` | Rank the same cup with the default worker count. |
| `full` | Rank the open Great League with the default worker count. |

The rank tests select moves automatically and keep the rating matrices. File reads, process startup, and output encoding occur outside the timed loops. The [allocation test](../engine/battle_allocations_tests.blood) warms the battle buffers on a sample of the Great League roster and all eligible form changers. It then runs every ordered pair again in each scenario and requires zero new heap allocations.

## Data updates

Run `scripts/verify-sync.sh` to test the update procedure in a temporary copy. Run `scripts/sync-gamemaster.sh` to update the data in this checkout. Supply a full upstream commit ID to select a revision. The script checks the Git blob and commit history before it replaces the two data files.

The [sync workflow](../.github/workflows/gamemaster-sync.yml) supports manual runs. Set the repository variable `PVPOKE_AUTO_SYNC` to `true` to enable daily checks for updates. Review the upstream changes and repeat the comparisons with the same data on both sides before you replace any expected results.
