use pvpoke_rust::{
    battle::Battle,
    gamemaster::{self, GameMaster, Rules},
    pokemon::{Arena, IvOrder, IvStat, Pokemon, generate_iv_combinations, select_moveset},
    ranker::{self, Config, RunOptions},
};
use std::{hint::black_box, num::NonZeroUsize, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let mode = args[1].as_str();
    assert!(matches!(
        mode,
        "parse" | "battle" | "ivs" | "fantasy" | "fantasy1" | "full" | "pair"
    ));
    let raw = std::fs::read("data/gamemaster.json")?;
    let gm = GameMaster::parse(&raw, Rules::PvPoke)?;
    let arena = Arena::new(1500, 50.);
    let entries = gamemaster::rankings(&std::fs::read("tests/battle-input.json")?)?;
    let mut team = Vec::new();
    for e in entries.into_iter().take(80) {
        let mut p = Pokemon::new(&gm, &e.species_id, 0, &arena)?;
        p.initialize_at_cp(&arena)?;
        select_moveset(
            &mut p,
            Some(&e.moveset[0]),
            Some(&e.moveset[1..e.moveset.len().min(3)]),
            &arena,
        )?;
        team.push(p);
    }
    let mut cfg = Config::new(
        1500,
        gm.cup_by_name(if mode.starts_with("fantasy") {
            "fantasy"
        } else {
            "all"
        })
        .unwrap()
        .clone(),
    );
    cfg.ranking_data = Some(vec![]);
    if mode == "pair" {
        cfg.species = Some(vec!["venusaur".into(), "charizard".into()]);
        cfg.scenarios = Some(vec![
            gm.ranking_scenarios
                .iter()
                .find(|s| s.slug == "closers")
                .unwrap()
                .clone(),
        ]);
    }
    let opt = RunOptions {
        matrix: true,
        workers: NonZeroUsize::new(if mode == "fantasy1" { 1 } else { 0 }),
    };
    let loops = match mode {
        "parse" => 10,
        "pair" => 1000,
        _ => 1,
    };
    for _ in 0..args[2].parse::<usize>()? {
        let mut sum = 0i64;
        let start = Instant::now();
        for _ in 0..loops {
            match mode {
                "parse" => {
                    let g = GameMaster::parse(black_box(&raw), Rules::PvPoke)?;
                    sum += black_box(g.pokemon.len() + g.moves.len()) as i64;
                }
                "battle" => {
                    let mut b = Battle::new();
                    for a in &team {
                        for d in &team {
                            for n in 0..3 {
                                let mut pk = [a.clone(), d.clone()];
                                for k in 0..2 {
                                    pk[k].index = k;
                                    pk[k].set_shields(n);
                                    b.set_new_pokemon(&mut pk, k, k)?;
                                }
                                b.simulate(&mut pk)?;
                                sum += i64::from(
                                    b.battle_ratings()[0] + pk[0].hp + pk[1].hp + b.turns(),
                                );
                            }
                        }
                    }
                }
                "ivs" => {
                    for s in &gm.pokemon {
                        let mut p = Pokemon::new(&gm, &s.species_id, 0, &arena)?;
                        p.initialize_at_cp(&arena)?;
                        for v in generate_iv_combinations(
                            &p,
                            &arena,
                            IvStat::Overall,
                            IvOrder::Descending,
                            3,
                            &[],
                            0,
                        ) {
                            sum += i64::from(v.cp + v.ivs.atk + v.ivs.def + v.ivs.hp);
                        }
                    }
                }
                _ => {
                    let res = black_box(ranker::run(&gm, &cfg, opt)?);
                    sum += res.real_cells as i64;
                    for sc in &res.scenarios {
                        sum += sc.entries.len() as i64
                            + sc.entries[0].rating as i64
                            + sc.matrix.as_ref().unwrap().ratings.len() as i64;
                    }
                }
            }
        }
        println!("{} {}", start.elapsed().as_nanos() / loops, sum);
    }
    Ok(())
}
