use pvpoke_rust::{
    battle::{Mulberry32, Value},
    gamemaster::{GameMaster, GroupEntry, RankingEntry, Rules, group},
    pokemon::{Arena, Pokemon, auto_select_moves, select_moveset},
    teamranker::{
        Context, League, MatrixDirection, RankResult, Ranker, Settings, ShieldMode, Similarity,
        Traits, generate_traits, moveset_string,
    },
};
use std::{
    error::Error,
    fmt::Write as _,
    io::{BufWriter, Write},
};

const FORMS: [&str; 7] = [
    "mimikyu",
    "morpeko_full_belly",
    "morpeko_hangry",
    "aegislash_shield",
    "minior_core",
    "cramorant",
    "melmetal",
];
const LIMITS: [i32; 5] = [1500, 1500, 2500, 500, 10000];
const CUPS: [&str; 4] = ["all", "all", "premier", "fantasy"];
const CONTEXTS: [Context; 6] = [
    Context::None,
    Context::TeamBuilder,
    Context::TeamCounters,
    Context::TeamAlternatives,
    Context::Matrix,
    Context::Battle,
];

struct Choices(Mulberry32);

impl Choices {
    fn below(&mut self, n: usize) -> usize {
        (self.0.next_f64() * n as f64) as usize
    }
}

fn pick_moves(c: &mut Choices, p: &Pokemon) -> Vec<String> {
    let n = c.below(p.fast_move_pool.len());
    let mut ids = vec![p.mv(p.fast_move_pool[n]).id().to_string()];
    for _ in 0..1 + c.below(2) {
        let n = c.below(p.charged_move_pool.len());
        ids.push(p.mv(p.charged_move_pool[n]).id().to_string());
    }
    if ids.len() == 3 && ids[1] == ids[2] {
        ids.truncate(2);
    }
    ids
}

fn pick<'g>(
    g: &'g GameMaster,
    c: &mut Choices,
    id: &str,
    a: &Arena,
) -> Result<Pokemon<'g>, Box<dyn Error>> {
    let auto = c.below(3) > 0;
    let mut p = Pokemon::new(g, id, 0, a)?;
    p.initialize_at_cp(a)?;
    if auto {
        auto_select_moves(&mut p, 2, a)?;
    }
    if auto && c.below(2) == 0 && !p.charged_move_pool.is_empty() {
        let ids = pick_moves(c, &p);
        select_moveset(&mut p, Some(&ids[0]), Some(&ids[1..]), a)?;
    }
    Ok(p)
}

fn settings(c: &mut Choices) -> Settings {
    if c.below(3) == 0 {
        return Settings::default();
    }
    Settings {
        shields: c.below(3) as i32,
        bait: c.below(3) as i32,
        start_hp: [1.0, 1.0, 0.5, 0.05][c.below(4)],
        start_energy: c.below(14) as i32,
        start_cooldown: c.below(3) as i32 * 500,
        optimize_move_timing: c.below(4) > 0,
        start_stat_buffs: [c.below(5) as i32 - 2, c.below(5) as i32 - 2],
    }
}

fn show_result(r: &RankResult, pk: &[Pokemon]) -> String {
    let mut s = String::new();
    for c in &r.rankings {
        write!(
            s,
            "\n {} {} {} {} {} {} ~{} ~{} {} {} {}/{}",
            c.pokemon,
            c.species_id,
            c.species_name,
            c.index,
            c.rating,
            c.op_rating,
            c.score.to_bits(),
            c.matchup_alt_score.to_bits(),
            c.overall.to_bits(),
            pk[c.pokemon].mv(c.moveset.fast_move).id(),
            c.types[0].as_str(),
            c.types[1].as_str(),
        )
        .unwrap();
        for m in c.moveset.charged_moves.iter() {
            write!(s, "+{}", m.map_or("-", |m| pk[c.pokemon].mv(m).id())).unwrap();
        }
        for m in &c.matchups {
            write!(
                s,
                " | {} {} ~{} ~{} {}",
                m.opponent,
                m.rating,
                m.score.to_bits(),
                m.alternative_score.to_bits(),
                m.time
            )
            .unwrap();
            if let Some(x) = &m.matrix {
                write!(
                    s,
                    " {} {} {}",
                    x.breakpoint,
                    x.bulkpoint,
                    x.atk_differential.to_bits()
                )
                .unwrap();
                for v in [
                    x.breakpoint_cm1,
                    x.breakpoint_cm2,
                    x.bulkpoint_cm1,
                    x.bulkpoint_cm2,
                ] {
                    write!(s, " {}", v.unwrap_or(-1)).unwrap();
                }
            }
            for e in &m.timeline {
                write!(
                    s,
                    " [{},{},{},{},{},{},{},{}",
                    e.kind.type_name(),
                    e.name,
                    e.actor,
                    e.time,
                    e.turn,
                    e.editable,
                    e.forms[0],
                    e.forms[1]
                )
                .unwrap();
                for v in &e.values {
                    match v {
                        Value::Int(n) => write!(s, ",{n}").unwrap(),
                        Value::Float(n) => write!(s, ",f{}", n.to_bits()).unwrap(),
                        Value::Text(t) => write!(s, ",{t}").unwrap(),
                    }
                }
                s.push(']');
            }
        }
    }
    write!(s, "\n {:?} {}", r.team_ratings, r.csv.replace('\n', "\\n")).unwrap();
    s
}

fn show_traits(t: &Traits) -> String {
    format!("{} - {}", t.pros.join("/"), t.cons.join("/"))
}

// A later call keeps the sort order, the CSV text and the changed fighters of the earlier calls.
fn team_case(g: &GameMaster, n: usize, out: &mut String) -> Result<(), Box<dyn Error>> {
    let mut c = Choices(Mulberry32::new(n as u32 * 7919 + 29));
    let cp = LIMITS[c.below(5)];
    let a = Arena::new(cp, 50.);
    let team: Vec<usize> = (0..1 + c.below(3)).collect();
    let count = team.len() + 3 + c.below(6);
    let mut pk = Vec::new();
    while pk.len() < count {
        let id = if c.below(4) == 0 {
            FORMS[c.below(7)]
        } else {
            &g.pokemon[c.below(g.pokemon.len())].species_id
        };
        if let Ok(p) = pick(g, &mut c, id, &a) {
            pk.push(p);
        }
    }
    let mut entries = Vec::new();
    for p in &pk {
        if c.below(3) == 0 || p.charged_move_pool.is_empty() {
            continue;
        }
        let mut moveset = pick_moves(&mut c, p);
        if moveset.len() == 3 && c.below(4) == 0 {
            moveset.push(moveset[1 + c.below(2)].clone());
        }
        entries.push(RankingEntry {
            species_id: p.species_id.clone(),
            species_name: String::new(),
            score: c.below(1000) as f64 / 10.,
            scores: (0..6).map(|_| c.below(1000) as f64 / 10.).collect(),
            moveset,
            moves: Default::default(),
        });
    }
    let meta: Vec<String> = pk
        .iter()
        .filter(|_| c.below(3) == 0)
        .map(|p| format!(r#"{{"speciesId":"{}"}}"#, p.species_id))
        .collect();
    let meta: Vec<GroupEntry> = group(format!("[{}]", meta.join(",")).as_bytes())?;
    let mut r = Ranker::new(g, (c.below(4) > 0).then_some(&entries[..]));
    r.set_meta_group(&meta);
    let league = League {
        cp,
        level_cap: [Some(50.), Some(50.), None, Some(40.)][c.below(4)],
        cup: g.cup_by_name(CUPS[c.below(4)]).ok_or("cup")?,
    };
    for _ in 0..3 {
        r.targets = (team.len()..count).collect();
        if c.below(60) == 0 {
            r.targets.clear();
        }
        r.shield_mode = [ShieldMode::Single, ShieldMode::Average][c.below(2)];
        r.matrix_direction = [MatrixDirection::Row, MatrixDirection::Column][c.below(2)];
        r.recommend_move_usage = c.below(4) > 0;
        r.prioritize_meta = c.below(4) > 0;
        r.keep_timeline = c.below(8) == 0;
        r.overrides = [settings(&mut c), settings(&mut c)];
        let skip = if c.below(4) == 0 {
            vec![pk[count - 1].species_id.clone()]
        } else {
            vec![]
        };
        let context = CONTEXTS[c.below(6)];
        // A failed call can leave other states in the fighters.
        let result = r.rank(&mut pk, &team, &league, &skip, context);
        match result {
            Ok(x) => writeln!(out, "{n} {cp} {}", show_result(&x, &pk))?,
            Err(e) => {
                writeln!(out, "{n} {cp} error: {e}")?;
                return Ok(());
            }
        }
    }
    let mut s = Similarity::new(cp, Some(&entries));
    for i in 0..count {
        let own = c.below(count);
        let known = s.traits(own).cloned();
        let score = s.calculate(&pk[own], &pk, i, known.as_ref(), c.below(2) == 0);
        match score {
            Ok(x) => writeln!(
                out,
                " {i} {own} ~{} {}",
                x.to_bits(),
                s.traits(i).map_or("-".to_string(), show_traits)
            )?,
            Err(e) => writeln!(out, " {i} {own} error: {e}")?,
        }
    }
    Ok(())
}

// Each species at the four CP limits, with other moves in each round.
fn trait_case(g: &GameMaster, i: usize, n: usize) -> Result<String, Box<dyn Error>> {
    let mut c = Choices(Mulberry32::new((i * 31 + n * 7919) as u32));
    let cp = [500, 1500, 2500, 10000][n % 4];
    let a = Arena::new(cp, 50.);
    let p = pick(g, &mut c, &g.pokemon[i].species_id, &a)?;
    let entry = RankingEntry {
        species_id: p.species_id.clone(),
        species_name: String::new(),
        score: 0.,
        scores: (0..6).map(|_| c.below(1000) as f64 / 10.).collect(),
        moveset: vec![],
        moves: Default::default(),
    };
    let t = generate_traits(&p, cp, Some(std::slice::from_ref(&entry)))?;
    Ok(format!("{} {}", moveset_string(&p)?, show_traits(&t)))
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read(std::env::args().nth(1).ok_or("missing game master")?)?;
    let g = GameMaster::parse(&input, Rules::PvPoke)?;
    let mut out = BufWriter::new(std::io::stdout().lock());
    for n in 0..3000 {
        let mut text = String::new();
        team_case(&g, n, &mut text)?;
        out.write_all(text.as_bytes())?;
    }
    for n in 0..16 {
        for i in 0..g.pokemon.len() {
            let line = trait_case(&g, i, n).unwrap_or_else(|e| format!("error: {e}"));
            writeln!(out, "{} {n} {line}", g.pokemon[i].species_id)?;
        }
    }
    Ok(())
}
