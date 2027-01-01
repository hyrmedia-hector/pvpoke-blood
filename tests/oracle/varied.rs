use pvpoke_rust::{
    battle::{Battle, DecisionMethod, Mulberry32},
    gamemaster::{GameMaster, Rules},
    pokemon::{Arena, Play, Pokemon},
};
use std::error::Error;
fn run(
    g: &GameMaster,
    i: usize,
    cp: i32,
    mode: usize,
    offset: usize,
    mirror: bool,
) -> Result<String, Box<dyn Error>> {
    let a = Arena::new(cp, 50.);
    let mut p = vec![Pokemon::new(g, &g.pokemon[i].species_id, 0, &a)?];
    if !mirror {
        let j = (i * 53 + mode * 119 + 17 + offset * 197) % g.pokemon.len();
        p.push(Pokemon::new(g, &g.pokemon[j].species_id, 1, &a)?);
    }
    let mut b = Battle::new();
    b.cp = cp;
    for k in 0..2 {
        let key = (i * 17 + mode * 73 + 43 * k + offset * 31) as i32;
        let member = if mirror { 0 } else { k };
        if member == k {
            p[member].initialize_at_cp(&a)?;
        }
        b.set_new_pokemon(&mut p, member, k)?;
        p[member].starting_shields = key % 3;
        p[member].start_energy = key % 101;
        p[member].start_cooldown = (key % 4) * 500;
        p[member].start_stat_buffs = [(key % 5) - 2, (key % 7) - 3];
        p[member].bait_shields = key % 3;
        p[member].optimize_move_timing = key % 4 != 0;
        if mode == 2 {
            p[member].play = Some(Play {
                shielded: key as usize % 3,
                open: key as usize / 3 % 2,
            });
        }
    }
    b.rng = Some(Mulberry32::new(i as u32 + 777 + offset as u32 * 13457));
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
    let mut args = std::env::args().skip(1);
    let input = std::fs::read(args.next().ok_or("missing game master")?)?;
    let mirror = match args.next().as_deref() {
        Some("mirror") => true,
        Some("varied") | None => false,
        _ => return Err("expected varied or mirror".into()),
    };
    let offset = usize::from(args.next().as_deref().unwrap_or("0").parse::<u16>()?);
    let rules = match args.next().as_deref() {
        Some("pvprank") => Rules::PvPRank,
        Some("pvpoke") | None => Rules::PvPoke,
        _ => return Err("expected pvpoke or pvprank".into()),
    };
    let g = GameMaster::parse(&input, rules)?;
    for cp in [500, 1500, 2500, 10000] {
        for mode in 0..3 {
            for i in 0..g.pokemon.len() {
                println!(
                    "{} {} {} {}",
                    cp,
                    mode,
                    g.pokemon[i].species_id,
                    run(&g, i, cp, mode, offset, mirror)
                        .unwrap_or_else(|err| format!("error: {err}"))
                );
            }
        }
    }
    Ok(())
}
