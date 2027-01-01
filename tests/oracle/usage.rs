use pvpoke_rust::{
    battle::Battle,
    gamemaster::{GameMaster, Rules},
    pokemon::{
        Arena, MoveSlot, Pokemon, add_new_move, calculate_consistency, generate_move_usage,
        remove_move, select_move, select_moveset,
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
    // Gengar resists Focus Blast, so it can change the mark of a neutral reset.
    let j = match g.pokemon.iter().position(|s| s.species_id == "gengar") {
        Some(j) if n % 5 == 4 => j,
        _ => (i * 53 + 110 + n * 197) % g.pokemon.len(),
    };
    let mut other = Pokemon::new(g, &g.pokemon[j].species_id, 1, arena)?;
    other.initialize_at_cp(arena)?;
    let battle = arena.against(other.defender());
    let mut pk = [p.clone(), other.clone()];
    if n % 2 == 0 {
        select_move(
            &mut pk[0],
            MoveSlot::ExtraCharged,
            "POLTERGEIST",
            2,
            false,
            arena,
        )?;
    }
    select_moveset(&mut pk[0], None, Some(&pair), arena)?;
    select_moveset(&mut p, None, Some(&pair), arena)?;
    // A new CP resets the moves against the opponent.
    let mut b = Battle::new();
    b.cp = arena.cp;
    b.set_new_pokemon(&mut pk, 1, 1)?;
    b.set_new_pokemon(&mut pk, 0, 0)?;
    b.set_cp(&mut pk, [1500, 2500, 10000][n % 3])?;
    let mut steady = vec![calculate_consistency(&pk[0]), calculate_consistency(&p)];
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
    if n % 7 > 3 && n % 3 > 0 {
        // The new copy of a move that is not selected has no mark.
        remove_move(&mut p, pair[0]);
        add_new_move(&mut p, pair[0], MoveSlot::Charged, false, 0, arena)?;
    }
    if n % 7 == 3 && n % 3 > 0 {
        remove_move(&mut p, pair[0]);
        select_move(&mut p, MoveSlot::Charged, pair[0], 0, true, arena)?;
    }
    if n % 4 > 1 {
        select_move(&mut p, MoveSlot::ExtraCharged, pair[0], 2, false, arena)?;
    }
    steady.push(calculate_consistency(&p));
    let u = generate_move_usage(&mut p, 1.25, if n % 5 > 2 { arena } else { &battle })?;
    let lists = serde_json::to_string(&[u.fast, u.charged, u.extra])?;
    // The usage resets the moves, which can change a mark.
    let after = calculate_consistency(&p);
    Ok(Some(format!("{steady:?} {lists} {after:?}")))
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
