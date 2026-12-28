use pvpoke_rust::{
    gamemaster::{GameMaster, Rules},
    pokemon::{Arena, IvOrder, IvStat, Pokemon, generate_iv_combinations},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use IvStat::*;
    let gm = GameMaster::parse(
        &std::fs::read(std::env::args().nth(1).expect("game master path"))?,
        Rules::PvPoke,
    )?;
    for (i, s) in gm.pokemon.iter().enumerate() {
        let cp = [500, 1500, 2500, 10000][i % 4];
        let cap = [40., 41., 50., 51.][i / 4 % 4];
        let a = Arena::new(cp, cap);
        let mut p = Pokemon::new(&gm, &s.species_id, 0, &a)?;
        p.initialize_at_cp(&a)?;
        let mut string = s.species_id.clone();
        for j in 0..6 {
            let order = if (i + j) % 2 == 0 {
                IvOrder::Ascending
            } else {
                IvOrder::Descending
            };
            let count = [1, 2, 3, 10, 32, 33][(i + j) % 6];
            let filters = if (i / 7 + j) % 3 == 0 {
                vec![(Hp, 65.), (Def, 75.)]
            } else {
                vec![]
            };
            let sort = [Overall, Level, Atk, Def, Hp, Cp][j];
            let floor = ((i + j * 3) % 16) as i32;
            let rows = generate_iv_combinations(&p, &a, sort, order, count, &filters, floor);
            string.push_str(&format!(" {}", rows.len()));
            for r in rows {
                string.push_str(&format!(
                    " {}/{}/{}/{}/{}/{}/{}/{}/{}",
                    r.ivs.atk,
                    r.ivs.def,
                    r.ivs.hp,
                    r.level.to_bits(),
                    r.atk.to_bits(),
                    r.def.to_bits(),
                    r.hp,
                    r.cp,
                    r.overall.to_bits()
                ));
            }
        }
        println!("{string}");
    }
    Ok(())
}
