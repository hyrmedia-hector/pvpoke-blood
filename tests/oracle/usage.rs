use pvpoke_rust::{
    gamemaster::{GameMaster, Rules},
    pokemon::{
        Arena, MoveSlot, Pokemon, calculate_consistency, generate_move_usage, select_move,
        select_moveset,
    },
};
use std::error::Error;

// A mark stays on a move that is no longer selected. An extra move with the same id has no mark.
fn marked(
    g: &GameMaster,
    i: usize,
    n: usize,
    arena: &Arena,
) -> Result<Option<String>, Box<dyn Error>> {
    let mut p = Pokemon::new(g, &g.pokemon[i].species_id, 0, arena)?;
    p.initialize_at_cp(arena)?;
    let pool: Vec<&str> = p.charged_move_pool.iter().map(|&m| p.mv(m).id()).collect();
    let pair = if pool.contains(&"FOCUS_BLAST") && pool.contains(&"ZAP_CANNON") {
        ["FOCUS_BLAST", "ZAP_CANNON"]
    } else if p.species_id == "aegislash_shield" {
        [pool[0], pool[1]]
    } else {
        return Ok(None);
    };
    let others: Vec<&str> = pool.into_iter().filter(|id| !pair.contains(id)).collect();
    let j = (i * 53 + 110 + n * 197) % g.pokemon.len();
    let mut other = Pokemon::new(g, &g.pokemon[j].species_id, 1, arena)?;
    other.initialize_at_cp(arena)?;
    let battle = arena.against(other.defender());
    select_moveset(&mut p, None, Some(&pair), arena)?;
    let mut steady = vec![calculate_consistency(&p)];
    p.reset_moves(arena);
    steady.push(calculate_consistency(&p));
    if n % 2 == 0 {
        p.reset_moves(&battle);
        steady.push(calculate_consistency(&p));
    }
    if n % 3 > 0 {
        let count = others.len().min(2);
        select_moveset(&mut p, None, Some(&others[..count]), arena)?;
    }
    if n % 4 > 1 {
        select_move(&mut p, MoveSlot::ExtraCharged, pair[0], 2, false, arena)?;
    }
    steady.push(calculate_consistency(&p));
    let u = generate_move_usage(&mut p, 1.25, if n % 5 > 2 { arena } else { &battle })?;
    let lists = serde_json::to_string(&[u.fast, u.charged, u.extra])?;
    Ok(Some(format!("{steady:?} {lists}")))
}

fn main() -> Result<(), Box<dyn Error>> {
    let raw = std::fs::read(std::env::args().nth(1).unwrap())?;
    let g = GameMaster::parse(&raw, Rules::PvPoke)?;
    for cp in [500, 1500, 2500, 10000] {
        let arena = Arena::new(cp, 50.);
        for (i, s) in g.pokemon.iter().enumerate() {
            let mut p = Pokemon::new(&g, &s.species_id, 0, &arena)?;
            p.initialize_at_cp(&arena)?;
            let j = (i * 53 + 110) % g.pokemon.len();
            let mut other = Pokemon::new(&g, &g.pokemon[j].species_id, 1, &arena)?;
            other.initialize_at_cp(&arena)?;
            for scenario in 0..3 {
                let mut attacker = p.clone();
                if scenario == 2 {
                    attacker.stat_buffs[0] = i as i32 % 7 - 3;
                    other.stat_buffs[1] = i as i32 % 5 - 2;
                }
                let battle = if scenario == 0 {
                    arena
                } else {
                    arena.against(other.defender())
                };
                let u = generate_move_usage(&mut attacker, 1.25, &battle)?;
                let lists = serde_json::to_string(&[u.fast, u.charged, u.extra])?;
                println!("{cp} {} {scenario} {lists}", s.species_id);
            }
            for n in 0..30 {
                let Some(line) = marked(&g, i, n, &arena)? else {
                    break;
                };
                println!("{cp} {} marked {n} {line}", s.species_id);
            }
        }
    }
    Ok(())
}
