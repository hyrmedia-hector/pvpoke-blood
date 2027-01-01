# Use the Blood library

The [engine package](../engine/package.blood) exports the `pvpoke` namespace. It has no external dependencies. The [command-line package](../package.blood) is a separate consumer. Use Blood 0.0.25.

To use this repository from another Blood package, add this dependency to its `package.blood`. Run `blood pkg lock` to record the revision.

```blood
deps: [
    Dep {
        name: "pvpoke"
        caps: [.Scheduler]
        source: .Git { url: "https://github.com/hyrmedia-hector/pvpoke-blood.git", branch: "main", path: "engine" }
    }
]
```

## Simulate a battle

Pass the contents of the game master to `parse`. Use the same game master for both fighters and all later calls. Fighters refer to species and moves by index.

```blood
namespace example

pub fn play(text: str) -> i64 fails { pvpoke.Invalid, pvpoke.JsonError } {
    let g = pvpoke.parse(text)?
    let a = pvpoke.fighter(g, "venusaur", 1500, 50.0, false)?
    let b = pvpoke.fighter(g, "charizard", 1500, 50.0, false)?
    let battle = pvpoke.Battle {
        sides: [pvpoke.side(a, 0, 0), pvpoke.side(b, 0, 0)],
        observe: true,
    }
    pvpoke.simulate(g, mut battle)?
    battle.sides[1].hp
}
```

The result is 89 for the included data. The last argument of `fighter` selects automatic moves when true. For a specific moveset, call `pvpoke.select_moveset(g, mut a, ["VINE_WHIP", "FRENZY_PLANT", "SLUDGE"])?` before you create the sides. An empty list leaves the moves unchanged. If you supply only a fast move, the fighter keeps its charged moves. Use `select_optional_moveset` to supply the fast and charged moves separately. Use `select_checked_moveset` to validate the full list before you change the fighter.

The arguments after the fighter in `side` are the shield count and start energy. Call `start_hp` on a side to set its HP fraction.

Call `a.reset_for_battle(g, .Some(d))?` to restore side `a` and calculate move damage against side `d`. Use `a.reset(g, true, .Some(d))?` for a switch. Pass `.None` for neutral damage. Use `full_reset(g, mut a, .Some(d))?` to clear the start values and keep the starting shield count.

Use `battle.winner()` for the winning side. Read `battle.result` for the winner values and `battle.battle_ratings` for both ratings. The time unit is one millisecond. One turn is 500 ms. A charged move adds time for its animation. Use `battle.turns` for the Rust turn counter and `battle.duration` for the battle time.

Read `battle.events` for the complete timeline. Each event has the type, actor, time, turn, forms, values, and edit flag. Set `battle.taps` to false to omit taps and swipes. Implement [Observer](../engine/battle_observer.blood) and call `simulate_observed` to receive each start, action, event, and step.

Read `battle.timeline` for damage, shields, and energy. Look up each event with `g.data.moves[event.move_index]`. To control actions, call `pvpoke.step(g, mut battle, choices, shields)?`. Set each choice to −1 to wait, 0 for a fast move, or 1 through 3 for a charged move. Wait while a fast move is in progress. The shield flags apply to the defending sides.

## Read a JSON error

Pass a string or a byte slice to the file readers. Use `std.sys.Fs.read(path)?` for files that can contain invalid UTF-8. The readers report `pvpoke.JsonError` for syntax and field errors. The `reason` field contains the full message. The `line` and `column` fields give the location. The first line is 1. The column counts bytes from the last line feed. An error before the first byte of a line has column 0.

The game master, ranking, group, and override readers remove one leading UTF-8 byte order mark. The training reader keeps it. The team rule reader uses default rules for malformed documents. It reports an invalid rule in a valid document as `pvpoke.Invalid`.

Use `pvpoke.JsonError` in place of `std.json.Bad` in the failure list of a caller. Keep `pvpoke.Invalid` for game data validation errors.

## See what can change a matchup

Call `alternates` to play one matchup with each moveset of both fighters, each bait mode, and each play of the charged moves. A moveset is a fast move with two charged moves of the pools, or with the only charged move.

```blood
namespace example

pub fn compare(g: pvpoke.Game) -> pvpoke.Alternates fails { pvpoke.Invalid } {
    let a = pvpoke.fighter(g, "azumarill", 1500, 50.0, true)?
    let b = pvpoke.fighter(g, "medicham", 1500, 50.0, true)?
    pvpoke.alternates(g, pvpoke.Battle.new(), [pvpoke.side(a, 1, 0), pvpoke.side(b, 1, 0)], 10000,
        { p, opponent => pvpoke.rating(p, opponent) }, { _, mut _ => })?
}
```

1. Prepare two sides with their selected moves, bait mode, `play`, shields, and start values. Do not play a battle with them first.
2. Create a `Battle` with the league, the `policy`, and the random source.
3. Pass the limit for the number of battles and a rating formula. Use `rating` for the rating of a battle or `team_match_rating` for the rating of a matrix. Use the last argument to set a start value that depends on the moves.
4. Read `baits` for the selected moves with each bait mode. Read `sides` for the movesets and the plays of each fighter. Moves are indices into `g.data.moves`.

A `Play` names the charged slot to use while the opponent has shields, and the slot to use after that. The battle logic does not always select the move that wins. The `plays` of a side show the result of each other choice. Set `play` on a fighter or a side to use a play in your own battle.

Each rating is the rating of slot 0. The movesets that change the winner come first. Read the `winner` of a result, because ratings are rounded down and a tie can have a rating of 499. When all combinations are more than the limit, the moves of one side change at a time. A row has `beats` only when it met every moveset of the other side. A fighter with too many movesets, such as Smeargle, keeps its selected moves. Its `movesets` count is then larger than its number of rows.

Call `movesets` to list the movesets without a battle.

## Reuse a list

Create a `Vec<pvpoke.Side>` and a `pvpoke.Battle.new()`. Call `b.set_new_pokemon(g, mut list, index, slot)?` once for each slot. Set the start values on the list entries. Call `b.simulate(g, mut list)?` to play the pair and write the results to the list. If both slots have the same index, only player 1 acts. Use `b.clear_pokemon()` before you replace the list.

Use `parse_with_rules(text, .PvPRank)` for the PvPRank form rules. The default is `.PvPoke`. For custom moves, use `select_move` or `select_optional_moveset`. Use `generate_iv_combinations` for sorted IV results with filters and `maximize_stat` to apply the best spread.

## Select a cup and rank a team

1. Get a cup with `g.cup("fantasy")?`. Call `pvpoke.roster(g, cup, 1500)?` for eligible IDs. Use `exclusions` for the reasons that exclude a species.
2. Call `pvpoke.prepare(g, ids, 1500, cup.cap)?` to select moves. Use `prepare_ranked` to supply previous ranking entries and overrides.
3. Call `pvpoke.rank(g, team, g.scenario("leads")?, false)?` to calculate one ranking. Use `pipeline` for the overall ranking. Set the last argument to true for the seven scoring passes of a custom cup.
4. Call `matrix` to keep ratings in target order. Use `team_rank` to compare candidates with a team across zero and one shield.
5. Use `team_rules` and `violation` to check a proposed team. The check reserves points and minimum pool counts for empty slots. Check individual eligibility with `roster` first.

## Run the ranking pipeline

Use `provide { std.sys.Host, std.tasks.PoolTasks }` at the entry point. Build a config with `sources_config(g, "fantasy", 1500, root)?`. The root is the PvPoke `src/data` directory. Call `run_pipeline(g, cfg, pvpoke.RunOptions { matrix: true, workers: 3 })?` to get the scenarios, matrices, overall rankings, and consistency rankings. A worker count of zero selects the default. Use `run_observed` with a cancellation check and a progress function to track the rows. Both callbacks run on the caller so they can use local variables.

For the Rust observer model, implement [RunObserver](../engine/rank_observer.blood) and call `run_with_observer`. Use shared, thread-safe state for the observer. Each worker checks for cancellation before it starts a row. The caller checks before setup, before each receive, and before each scenario score pass. The caller reports progress in row and scenario order. On a single-thread executor the caller runs the rows locally. A canceled run returns `ranker: run canceled`.

See the [ranking driver](../verify_rank.blood) for a custom cup and JSON output.

## Run a training battle

Call `prepare` for each team. Call `ai_battle(g, left, right, standard_archetypes(), [3, 3], 9, 0)?` for two Champion players, seed 9, and priority for player 0. The result includes HP, maximum HP, shields, switches, faint order, battle time, virtual time, and the number of random draws. For individual decisions and 500 ms updates, use [AiBattleRun and AiObserver](../engine/training_battle.blood). Use [RealTimeBattle](../engine/realtime.blood) and `PlayerAi` to supply your own decisions.

The [reference program](../reference.blood) shows how to query IVs, levels, rosters, and battle results. See [teams.blood](../engine/teams.blood) for training battles and switches.
