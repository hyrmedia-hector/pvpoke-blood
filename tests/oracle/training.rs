use pvpoke_rust::{
    battle::{ActionKind, Battle, ChargedMove, Mulberry32, RealTimeBattle},
    gamemaster::{GameMaster, Rules},
    pokemon::{Arena, Pokemon, auto_select_moves, select_moveset},
    training::{
        Ai, AiBattle, AiBattleRun, AiObserver, Archetype, Call, DEFAULT_MAX_TIME, Scenario, Tactic,
        parse_archetypes,
    },
};
use std::{
    collections::HashMap,
    error::Error,
    io::{BufWriter, Write},
};

// standard_archetypes in engine/teams.blood.
const ARCHETYPES: &[u8] = br#"[
    {"name": "Novice", "level": 0, "energyGuessRange": 15, "reactionTime": 12,
        "strategies": ["DEFAULT", "SHIELD"]},
    {"name": "Rival", "level": 1, "energyGuessRange": 10, "reactionTime": 8,
        "strategies": ["DEFAULT", "SHIELD", "SWITCH_BASIC"]},
    {"name": "Elite", "level": 2, "energyGuessRange": 5, "reactionTime": 4,
        "strategies": ["DEFAULT", "SHIELD", "SWITCH_BASIC", "FARM_ENERGY", "BAIT_SHIELDS"]},
    {"name": "Champion", "level": 3, "energyGuessRange": 0, "reactionTime": 0,
        "strategies": ["DEFAULT", "SHIELD", "SWITCH_BASIC", "SWITCH_FARM", "FARM_ENERGY", "OVERFARM",
            "BAIT_SHIELDS", "WAIT_CLOCK", "PRESERVE_SWITCH_ADVANTAGE", "ADVANCED_SHIELDING",
            "BAD_DECISION_PROTECTION"]}
]"#;

const FORMS: [&str; 6] = [
    "mimikyu",
    "morpeko_full_belly",
    "aegislash_shield",
    "minior_core",
    "cramorant",
    "melmetal",
];

// The trace of verify_training.blood with the fields that both engines have.
struct Trace<'m> {
    moves: &'m HashMap<&'m str, i64>,
    hash: u64,
    calls: u64,
}

impl Trace<'_> {
    fn add(&mut self, x: i64) {
        self.hash = ((self.hash ^ x as u64).wrapping_mul(0x9E3779B97F4A7C15)).rotate_left(29);
    }
    fn add_float(&mut self, x: f64) {
        self.add(x.to_bits() as i64);
    }
    fn add_text(&mut self, x: &str) {
        self.add(x.len() as i64);
        for b in x.bytes() {
            self.add(i64::from(b));
        }
    }
    fn add_pokemon(&mut self, p: &Pokemon) {
        for x in [
            p.hp,
            p.energy,
            p.shields,
            p.stat_buffs[0],
            p.stat_buffs[1],
            p.cooldown,
            p.start_hp,
            p.start_energy,
            p.start_cooldown,
            p.starting_shields,
            p.priority,
            p.shields_used,
            p.bait_shields,
            p.stats.hp,
            i32::from(p.farm_energy),
            i32::from(p.optimize_move_timing),
            i32::from(p.charged_moves_only),
            i32::from(p.has_acted),
        ] {
            self.add(i64::from(x));
        }
        self.add_text(&p.species_name);
        let moves = p.fast_move.iter().copied();
        for m in moves.chain(p.charged_moves.iter().flatten()) {
            self.add(self.moves[p.mv(m).id()]);
        }
    }
    fn add_scenario(&mut self, s: &Scenario) {
        for &x in &s.matchups {
            self.add(i64::from(x));
        }
        self.add(i64::from(s.min_shields));
        self.add(s.opponent as i64);
        self.add_float(s.average);
    }
    fn add_state(&mut self, b: &Battle, pk: &[Pokemon], ais: &[Ai; 2]) {
        for p in pk {
            self.add_pokemon(p);
        }
        for x in [b.turns(), b.duration()] {
            self.add(i64::from(x));
        }
        for p in b.players() {
            self.add(i64::from(p.shields));
            self.add(i64::from(p.switch_timer));
        }
        if let Some(mut rng) = b.rng {
            self.add(i64::from(rng.draws()));
            self.add_float(rng.next_f64());
        }
        for ai in ais {
            self.add(i64::from(ai.turn_last_evaluated()));
            for tactic in [ai.current_strategy(), ai.previous_strategy()] {
                self.add(match tactic {
                    None => 0,
                    Some(Tactic::Default) => 1,
                    Some(Tactic::BaitShields) => 2,
                    Some(Tactic::Farm) => 3,
                    Some(Tactic::SwitchFarm) => 4,
                    Some(Tactic::SwitchBasic) => 5,
                });
            }
            if let Some(s) = ai.scenarios() {
                for s in [&s.both_bait, &s.neither_bait, &s.no_bait, &s.farm] {
                    self.add_scenario(s);
                }
            }
        }
    }
}

impl AiObserver for Trace<'_> {
    const CALLS: bool = true;
    fn call(&mut self, c: Call, draws: u32, b: &Battle, pk: &[Pokemon], ais: &[Ai; 2]) {
        self.calls += 1;
        self.add(i64::from(draws));
        match c {
            Call::Evaluate { side } => self.add(side as i64),
            Call::Action { side, turn, result } => {
                self.add(side as i64 + 10);
                self.add(i64::from(turn));
                self.add(match result {
                    None => 0,
                    Some(ActionKind::Fast) => 1,
                    Some(ActionKind::Switch(n)) => 100 + n as i64,
                    Some(ActionKind::Charged(ChargedMove::Slot(n))) => 200 + n as i64,
                    Some(ActionKind::Charged(ChargedMove::Gulp(_))) => 300,
                });
            }
            Call::Switch { side, team_index } => self.add((side * 100 + team_index + 1000) as i64),
            Call::Shield {
                side,
                attacker,
                defender,
                result,
            } => {
                self.add((side * 100 + attacker * 10 + defender + 2000) as i64);
                self.add(i64::from(result));
            }
        }
        self.add_state(b, pk, ais);
    }
    fn step(&mut self, b: &Battle, pk: &[Pokemon], ais: &[Ai; 2]) {
        self.add_state(b, pk, ais);
    }
}

struct Choices(Mulberry32);

impl Choices {
    fn below(&mut self, n: usize) -> usize {
        (self.0.next_f64() * n as f64) as usize
    }
}

fn pick_moves(c: &mut Choices, p: &mut Pokemon, a: &Arena) -> Result<(), Box<dyn Error>> {
    let n = c.below(p.fast_move_pool.len());
    let mut ids = vec![p.mv(p.fast_move_pool[n]).id().to_string()];
    for _ in 0..1 + c.below(2) {
        let n = c.below(p.charged_move_pool.len());
        ids.push(p.mv(p.charged_move_pool[n]).id().to_string());
    }
    if ids.len() == 3 && ids[1] == ids[2] {
        ids.truncate(2);
    }
    select_moveset(p, Some(&ids[0]), Some(&ids[1..]), a)?;
    Ok(())
}

fn build<'g>(
    g: &'g GameMaster,
    id: &str,
    a: &Arena,
    auto: bool,
) -> Result<Pokemon<'g>, Box<dyn Error>> {
    let mut p = Pokemon::new(g, id, 0, a)?;
    p.initialize_at_cp(a)?;
    if auto {
        auto_select_moves(&mut p, 2, a)?;
    }
    Ok(p)
}

fn pick_team<'g>(g: &'g GameMaster, c: &mut Choices, n: usize, a: &Arena) -> Vec<Pokemon<'g>> {
    let mut team = Vec::new();
    while team.len() < n {
        let id = if c.below(5) == 0 {
            FORMS[c.below(6)]
        } else {
            &g.pokemon[c.below(g.pokemon.len())].species_id
        };
        let auto = c.below(3) > 0;
        let Ok(mut p) = build(g, id, a, auto) else {
            continue;
        };
        if c.below(2) == 0 && !p.charged_move_pool.is_empty() && pick_moves(c, &mut p, a).is_err() {
            continue;
        }
        team.push(p);
    }
    team
}

fn play(
    g: &GameMaster,
    archetypes: &[Archetype],
    moves: &HashMap<&str, i64>,
    i: usize,
) -> Result<String, Box<dyn Error>> {
    let mut c = Choices(Mulberry32::new(i as u32 * 7919 + 13));
    let cp = [1500, 1500, 2500, 500, 10000][c.below(5)];
    let a = Arena::new(cp, 50.);
    let mut sizes = [1 + c.below(3), 1 + c.below(3)];
    if c.below(2) == 0 {
        sizes = [3, 3];
    }
    let left = pick_team(g, &mut c, sizes[0], &a);
    let right = if c.below(6) == 0 {
        left.clone()
    } else {
        pick_team(g, &mut c, sizes[1], &a)
    };
    let mut line = format!("{i} {cp}");
    for p in left.iter().chain(&right) {
        line.push_str(&format!(" {}", p.data.species_id));
    }
    let teams = [
        (0..left.len()).collect(),
        (left.len()..left.len() + right.len()).collect(),
    ];
    let count = left.len();
    let mut pk: Vec<Pokemon> = left.into_iter().chain(right).collect();
    for p in &mut pk[count..] {
        p.index = 1;
    }
    let spec = AiBattle {
        teams,
        levels: [c.below(4), c.below(4)],
        seed: (i as u64 * 104729 % 4294967296) as u32,
        priority: c.below(2),
        max_time: DEFAULT_MAX_TIME,
    };
    for p in &mut pk {
        if c.below(8) == 0 {
            p.optimize_move_timing = false;
        }
    }
    line.push_str(&format!(
        " {}{}{}",
        spec.levels[0], spec.levels[1], spec.priority
    ));
    let mut b = Battle::new();
    b.cp = cp;
    let mut b = RealTimeBattle::new(b);
    let mut trace = Trace {
        moves,
        hash: 14695981039346656037,
        calls: 0,
    };
    let mut run = AiBattleRun::start(&mut b, &mut pk, archetypes, &spec, &mut trace)?;
    loop {
        match run.step(&mut b, &mut pk) {
            Ok(true) => {}
            Ok(false) => break,
            // The engines can stop a failed step at different places.
            Err(e) => {
                drop(run);
                return Ok(format!("{line} {e} {} {}", trace.calls, trace.hash));
            }
        }
    }
    let r = run.result(&b, &pk);
    let winner = r.winner.map_or("null".to_string(), |w| w.to_string());
    let result = r
        .result
        .map_or("null".to_string(), |r| format!("\"{r:?}\""));
    let fields = [
        ("winner", winner),
        ("result", result),
        ("remaining", format!("{:?}", r.remaining)),
        ("hp", format!("{:?}", r.hp)),
        ("max_hp", format!("{:?}", r.max_hp)),
        ("shields_used", format!("{:?}", r.shields_used)),
        ("shields_left", format!("{:?}", r.shields_left)),
        ("switches", format!("{:?}", r.switches)),
        ("faints", format!("{:?}", r.faints)),
        ("turns", r.turns.to_string()),
        ("duration", r.duration.to_string()),
        ("time", r.time.to_string()),
        ("draws", r.draws.to_string()),
    ];
    let fields = fields.map(|(name, x)| format!("\"{name}\":{}", x.replace(' ', "")));
    let result = format!("{{{}}}", fields.join(","));
    line.push_str(&format!(" {result} {} {}", trace.calls, trace.hash));
    Ok(line)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read(std::env::args().nth(1).ok_or("missing game master")?)?;
    let g = GameMaster::parse(&input, Rules::PvPoke)?;
    let archetypes = parse_archetypes(ARCHETYPES)?;
    let moves = g.moves.iter().enumerate();
    let moves = moves.map(|(i, m)| (m.move_id.as_str(), i as i64)).collect();
    let mut out = BufWriter::new(std::io::stdout().lock());
    for i in 0..4000 {
        let line = play(&g, &archetypes, &moves, i).unwrap_or_else(|e| format!("{i} error: {e}"));
        writeln!(out, "{line}")?;
    }
    Ok(())
}
