use pvpoke_rust::{
    battle::{Battle, DecisionMethod, Mulberry32},
    gamemaster::{GameMaster, Rules},
    pokemon::{Arena, Pokemon},
};
use std::error::Error;
fn run(g: &GameMaster, i: usize, cp: i32, mode: usize) -> Result<String, Box<dyn Error>> {
    let j = (i * 53 + mode * 119 + 17) % g.pokemon.len();
    let a = Arena::new(cp, 50.);
    let mut p = [
        Pokemon::new(g, &g.pokemon[i].species_id, 0, &a)?,
        Pokemon::new(g, &g.pokemon[j].species_id, 1, &a)?,
    ];
    let mut b = Battle::new();
    b.cp = cp;
    for k in 0..2 {
        let key = (i * 17 + mode * 73 + 43 * k) as i32;
        p[k].initialize_at_cp(&a)?;
        b.set_new_pokemon(&mut p, k, k)?;
        p[k].starting_shields = key % 3;
        p[k].start_energy = key % 101;
        p[k].start_cooldown = (key % 4) * 500;
        p[k].start_stat_buffs = [(key % 5) - 2, (key % 7) - 3];
        p[k].bait_shields = key % 3;
        p[k].optimize_move_timing = key % 4 != 0;
    }
    b.rng = Some(Mulberry32::new(i as u32 + 777));
    if mode == 1 {
        b.decision_method = DecisionMethod::Random;
    }
    b.simulate(&mut p)?;
    let mut s = format!("{} {} {}", b.turns(), b.duration(), b.rng.unwrap().draws());
    for x in p {
        s.push_str(&format!(
            " {} {} {} {} {} {}",
            x.hp, x.energy, x.shields, x.stat_buffs[0], x.stat_buffs[1], x.active_form_id
        ));
    }
    Ok(s)
}
fn main() -> Result<(), Box<dyn Error>> {
    let g = GameMaster::parse(
        &std::fs::read(std::env::args().nth(1).unwrap())?,
        Rules::PvPoke,
    )?;
    for cp in [500, 1500, 2500, 10000] {
        for mode in 0..2 {
            for i in 0..g.pokemon.len() {
                println!(
                    "{} {} {} {}",
                    cp,
                    mode,
                    g.pokemon[i].species_id,
                    run(&g, i, cp, mode).unwrap_or_else(|err| format!("error: {err}"))
                );
            }
        }
    }
    Ok(())
}
