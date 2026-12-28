use pvpoke_rust::{
    gamemaster::{GameMaster, Rules},
    pokemon::{Arena, Pokemon, generate_move_usage},
};
use std::error::Error;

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
        }
    }
    Ok(())
}
