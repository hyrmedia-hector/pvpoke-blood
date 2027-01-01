use pvpoke_rust::{
    alternates::{Outcome, movesets, run},
    battle::{Battle, DecisionMethod, Mulberry32, Policy, ShieldPolicy},
    gamemaster::{GameMaster, Rules},
    pokemon::{
        Arena, MoveSlot, Play, Pokemon, auto_select_moves, select_move, select_moveset,
        set_start_hp_fraction,
    },
    teamranker,
};
use std::error::Error;

const MARKING: [&str; 2] = ["FOCUS_BLAST", "ZAP_CANNON"];

// Focus Blast keeps a mark after a selection together with Zap Cannon.
fn keeps_mark(g: &GameMaster, i: usize) -> bool {
    let a = Arena::new(1500, 50.);
    Pokemon::new(g, &g.pokemon[i].species_id, 0, &a)
        .is_ok_and(|p| movesets(&p).any(|m| m.charged == MARKING))
}

fn side<'g>(
    g: &'g GameMaster,
    i: usize,
    k: usize,
    key: usize,
    a: &Arena,
) -> Result<Pokemon<'g>, Box<dyn Error>> {
    let mut p = Pokemon::new(g, &g.pokemon[i].species_id, k, a)?;
    p.initialize_at_cp(a)?;
    let sets: Vec<_> = movesets(&p).collect();
    // An earlier selection can leave marks on the moves.
    match key / 2 % 4 {
        0 | 2 | 3 if keeps_mark(g, i) => {
            select_moveset(&mut p, None, Some(&MARKING), a)?;
            p.reset_moves(a);
        }
        1 => auto_select_moves(&mut p, 2, a)?,
        2 if !sets.is_empty() => {
            let m = &sets[key / 3 % sets.len()];
            select_moveset(&mut p, Some(m.fast), Some(&m.charged), a)?;
            p.reset_moves(a);
        }
        _ => {}
    }
    if !sets.is_empty() {
        let mut m = sets[key % sets.len()].clone();
        match key % 4 {
            0 => m.charged.reverse(),
            1 => m.charged.truncate(1),
            _ => {}
        }
        select_moveset(&mut p, Some(m.fast), Some(&m.charged), a)?;
        let third = g.pokemon[i].has_third_charged_move() && !p.extra_charged_move_pool.is_empty();
        if key % 2 == 0 && third {
            let id = match key % 6 {
                0 => m.charged[0],
                _ => p.mv(p.extra_charged_move_pool[0]).id(),
            };
            select_move(&mut p, MoveSlot::ExtraCharged, id, 2, false, a)?;
        }
    }
    p.set_shields((key % 3) as i32);
    set_start_hp_fraction(&mut p, [1., 0.5, 0.01, 1.][key / 3 % 4]);
    p.start_stat_buffs = [key as i32 % 5 - 2, key as i32 % 7 - 3];
    p.bait_shields = (key / 2 % 3) as i32;
    if key % 8 > 3 {
        p.play = Some(Play {
            shielded: key % 3,
            open: key / 3 % 3,
        });
    }
    Ok(p)
}

fn show(o: &Outcome) -> String {
    match o.winner {
        Some(w) => format!("{}/{w}", o.rating),
        None => format!("{}/-", o.rating),
    }
}

fn battle_rating(p: &Pokemon, o: &Pokemon) -> i32 {
    p.battle_rating(Some(o))
}

fn case(g: &GameMaster, i: usize, cp: i32, offset: usize) -> Result<String, Box<dyn Error>> {
    let a = Arena::new(cp, 50.);
    let key = i * 31 + offset * 17;
    let mut j = (i * 53 + 110 + offset * 197) % g.pokemon.len();
    // Cross the movesets with an opponent that has few of them.
    let size = key / 11 % 3;
    while size == 2 {
        let p = Pokemon::new(g, &g.pokemon[j].species_id, 1, &a)?;
        if (1..=6).contains(&movesets(&p).count()) {
            break;
        }
        j = (j + 1) % g.pokemon.len();
    }
    let keys = [key, key / 2 + 43];
    let pair = [side(g, i, 0, keys[0], &a)?, side(g, j, 1, keys[1], &a)?];
    let mut b = Battle::new();
    b.cp = cp;
    if key % 5 < 2 {
        b.policy = Some(Policy {
            shield_mode: [ShieldPolicy::Always, ShieldPolicy::Ko][key % 5],
            overrides: Vec::new(),
        });
    }
    b.rng = Some(Mulberry32::new(key as u32));
    if key % 7 == 0 {
        b.decision_method = DecisionMethod::Random;
    }
    let rate = [battle_rating, teamranker::rating][key % 2];
    let found = run(&b, &pair, [0, 300, 1500][size], rate, |k, p| {
        let fast = p.mv(p.fast_move.unwrap());
        let count = (keys[k] % 4 * 3) as i32 * 500 / fast.cooldown();
        p.start_energy = (count * fast.energy_gain()).min(100);
        Ok(())
    })?;
    let mut s = format!("{} {}", g.pokemon[j].species_id, found.battles);
    for o in found.baits.as_flattened() {
        s.push_str(&format!(" {}", show(o)));
    }
    for side in &found.sides {
        s.push_str(&format!(" | {}", side.movesets));
        for p in &side.plays {
            let moves = p.moves.map_or("-".to_string(), |m| m.join(">"));
            s.push_str(&format!(" {moves}:{}:{}", p.selected, show(&p.outcome)));
        }
        for r in &side.rows {
            let moves = r.moveset.charged.join("+");
            let beats = r.beats.map_or("-".to_string(), |n| n.to_string());
            s.push_str(&format!(
                " {}+{moves}:{}:{}:{}:{}:{beats}",
                r.moveset.fast,
                r.selected,
                show(&r.outcome),
                r.lowest,
                r.highest
            ));
        }
    }
    Ok(s)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let g = GameMaster::parse(&std::fs::read(&args[0])?, Rules::PvPoke)?;
    let (cp, offset): (i32, usize) = (args[1].parse()?, args[2].parse()?);
    for i in 0..g.pokemon.len() {
        // A kept mark changes few battles, so these species get more runs.
        let runs = if keeps_mark(&g, i) { 24 } else { 1 };
        for n in 0..runs {
            let line =
                case(&g, i, cp, offset + n * 10007).unwrap_or_else(|e| format!("error: {e}"));
            println!("{} {line}", g.pokemon[i].species_id);
        }
    }
    Ok(())
}
