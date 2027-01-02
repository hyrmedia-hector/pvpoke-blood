use pvpoke_rust::{
    gamemaster::{GameMaster, OverrideSet, Rules, overrides, rankings},
    ranker::{Config, RunOptions, encode, run},
};
use std::{error::Error, fs, num::NonZeroUsize};

fn show_rankings(g: &GameMaster, line: &str, i: usize) -> Result<String, Box<dyn Error>> {
    let f: Vec<_> = line.split('|').collect();
    let cup = g.cup_by_name("all").ok_or("cup")?;
    let mut cfg = Config::new(f[0].parse()?, cup.clone());
    cfg.species = Some(f[2].split(',').map(String::from).collect());
    if let Some(rows) = f[3].strip_prefix('!') {
        cfg.ranking_data = Some(vec![]);
        cfg.overrides = vec![OverrideSet {
            league: cfg.cp,
            cup: "all".into(),
            pokemon: overrides(rows.as_bytes())?,
        }];
    } else {
        cfg.ranking_data = Some(rankings(f[3].as_bytes())?);
    }
    if f[1] != "*" {
        let scenario = g.ranking_scenarios.iter().find(|s| s.slug == f[1]);
        cfg.scenarios = Some(vec![scenario.ok_or("scenario")?.clone()]);
    }
    let options = RunOptions {
        matrix: true,
        workers: NonZeroUsize::new(1),
    };
    let mut s = String::new();
    for x in &run(g, &cfg, options)?.scenarios {
        let entries = String::from_utf8(encode(&x.entries))?;
        s.push_str(&format!("{i} {} {entries}\n", x.slug));
    }
    Ok(s)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let input = fs::read(args.next().ok_or("missing game master")?)?;
    let g = GameMaster::parse(&input, Rules::PvPoke)?;
    let cases = fs::read_to_string(args.next().ok_or("missing cases")?)?;
    for (i, line) in cases.lines().enumerate() {
        match show_rankings(&g, line, i) {
            Ok(s) => print!("{s}"),
            Err(e) => println!("{i} error: {e}"),
        }
    }
    Ok(())
}
