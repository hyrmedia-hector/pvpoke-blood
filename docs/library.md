# Use the Blood library

The [engine package](../engine/package.blood) exports the `pvpoke` namespace. It has no external dependencies. The [command-line package](../package.blood) is a separate consumer. Use Blood 0.0.25.

To use this repository from another Blood package, add this dependency to its `package.blood`. Run `blood pkg lock` to record the revision.

```blood
deps: [
    Dep {
        name: "pvpoke"
        source: .Git { url: "https://github.com/hyrmedia-hector/pvpoke-blood.git", branch: "main", path: "engine" }
    }
]
```

## Simulate a battle

Pass the contents of the game master to `parse`. Use the same game master for both fighters and all later calls. Fighters refer to species and moves by index.

```blood
namespace example

pub fn play(text: str) -> i64 fails { pvpoke.Invalid, std.json.Bad } {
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

The result is 89 for the included data. The last argument of `fighter` selects automatic moves when true. For a specific moveset, call `pvpoke.select_moveset(g, mut a, ["VINE_WHIP", "FRENZY_PLANT", "SLUDGE"])?` before you create the sides. The arguments after the fighter in `side` are the shield count and start energy. Call `start_hp` on a side to set its HP fraction.

Use `battle.winner()` for the winning side. Read `battle.timeline` for damage, shields, and energy. Look up each event with `g.data.moves[event.move_index]`. To control actions, call `pvpoke.step(g, mut battle, choices, shields)?`. Set each choice to −1 to wait, 0 for a fast move, or 1 through 3 for a charged move. Wait while a fast move is in progress. The shield flags apply to the defending sides.

## Select a cup and rank a team

1. Get a cup with `g.cup("fantasy")?`. Call `pvpoke.roster(g, cup, 1500)?` for eligible IDs. Use `exclusions` for the reasons that exclude a species.
2. Call `pvpoke.prepare(g, ids, 1500, cup.cap)?` to select moves. Use `prepare_ranked` to supply previous ranking entries and overrides.
3. Call `pvpoke.rank(g, team, g.scenario("leads")?, false)?` to calculate one ranking. Use `pipeline` for the overall ranking. Set the last argument to true for the seven scoring passes of a custom cup.
4. Call `matrix` to keep ratings in target order. Use `team_rank` to compare candidates with a team across zero and one shield.
5. Use `team_rules` and `violation` to check a proposed team. The check reserves points and minimum pool counts for empty slots. Check individual eligibility with `roster` first.

The [reference program](../reference.blood) shows how to query IVs, levels, rosters, and battle results. See [teams.blood](../engine/teams.blood) for training battles and switches.
