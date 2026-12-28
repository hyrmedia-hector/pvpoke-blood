//! Compare accepted inputs, trimmed output and the first JSON error of each Rust file reader.
use pvpoke_rust::gamemaster::{self, GameMaster, Rules};
use pvpoke_rust::{ranker, teamrules, training};
use serde::Serialize;
use std::collections::BTreeSet;
use std::io::{self, Write};

#[derive(Serialize)]
struct Case<'a> {
    kind: &'a str,
    bytes: &'a [u8],
    error: String,
    output: String,
}

// Compare the first error, including validation after a successful decode.
fn diagnostic(kind: &str, input: &[u8]) -> Option<String> {
    let error = match kind {
        "master" => GameMaster::parse(input, Rules::PvPoke).err()?,
        "rankings" => gamemaster::rankings(input).err()?,
        "overrides" => gamemaster::overrides(input).err()?,
        "group" => gamemaster::group(input).err()?,
        "rows" => ranker::ranking_rows(input).err()?,
        "archetypes" => return Some(training::parse_archetypes(input).err()?.to_string()),
        "rules" => return Some(teamrules::parse_json("all", input).err()?.to_string()),
        _ => unreachable!(),
    };
    Some(error.to_string())
}

fn malformed(kind: &str, complete: &str) -> BTreeSet<String> {
    let mut cases = BTreeSet::new();
    // Truncate at every UTF-8 boundary, including after newlines, in escape
    // sequences, after a multibyte character and between adjacent containers.
    for (end, _) in complete.char_indices() {
        cases.insert(complete[..end].to_owned());
    }
    for text in [
        " \r\n\t",
        "\u{feff}",
        "\u{feff}\u{feff}[]",
        "null",
        "true",
        "false",
        "False",
        "undefined",
        "123",
        "-12.3",
        "-0",
        "1e999",
        "NaN",
        "+1",
        "[]]",
        "{}{}",
        "\u{a0}",
        "{",
        "[",
        "[}",
        "{]",
        "[,",
        "[,]",
        "{,",
        "{}",
        "[{}]",
        "[{]",
        "[null]",
        "[false]",
        "[1]",
        r#"["abc"]"#,
        "[{},]",
        "[{}{}]",
        "[{} 1]",
        "[{,}]",
        "[{no:0}]",
        "[{1:2}]",
        r#"[{"speciesId" 1}]"#,
        r#"[{"speciesId":}]"#,
        r#"[{"speciesId":"a",}]"#,
        r#"[{"speciesId":"a","speciesId":"b"}]"#,
        r#"[{"speciesId":false}]"#,
        r#"[{"speciesId":"a","species\u0049d":null}]"#,
        "[{\n  \"speciesId\": \"é⚡\",\r\n}]",
        r#"{"settings":{},"settings":{}}"#,
        r#"{"settings":{} "moves":[]}"#,
        r#"{"pokémon":,"moves":[]}"#,
        "{\r\n  \"雪\":true,\n  \"foo\": [1,2,]\n}",
    ] {
        cases.insert(text.to_owned());
    }
    for trailing in ["?", " true", "\n{}", "\t// comment", "\r\n\u{feff}"] {
        cases.insert(format!("{complete}{trailing}"));
    }
    malformed_tokens(kind, &mut cases);
    cases
}

fn malformed_tokens(kind: &str, cases: &mut BTreeSet<String>) {
    let context = match kind {
        "master" => r#"{"settings":{"buffDivisor":"#,
        "rankings" | "rows" | "trim" => r#"[{"speciesId":"é","score":"#,
        "archetypes" => r#"[{"level":"#,
        _ => r#"[{"speciesId":"é","weight":"#,
    };
    let end = if kind == "master" { "}}" } else { "}]" };
    let string_key = if kind == "archetypes" {
        "name"
    } else {
        "speciesId"
    };
    for token in [
        "",
        "nul",
        "nux",
        "NAN",
        "trUe",
        "fals",
        "falsee",
        "??",
        "+3",
        "01",
        "-00",
        "-",
        "-.",
        "1.",
        "1.2.3",
        "1e",
        "1E+",
        "4e-",
        "1e4096",
        "184467440737095516160",
        "-2147483649",
        "true",
        "null",
        "[]",
        "{}",
        "[1 2]",
        "[1,]",
        "[1,",
        r#"{"a":1,}"#,
        r#"{"x":1 "y":2}"#,
        r#""bad\q""#,
        r#""\u12zz""#,
        r#""\uD800""#,
        r#""\uDC00""#,
        r#""\uD800\u0041""#,
        r#""\uD800\t""#,
        r#""\u000""#,
        r#""\u""#,
        r#""\"#,
        "\"a\nb\"",
        "\"é\u{1f}\"",
    ] {
        cases.insert(format!("{context}{token}{end}"));
        if kind == "master" {
            cases.insert(format!(r#"{{"unknown":{token}}}"#));
            cases.insert(format!(r#"{{"formats":[{{"title":{token}}}]}}"#));
        } else {
            cases.insert(format!(r#"[{{"{string_key}":{token}}}]"#));
        }
    }
}

fn fields(kind: &str) -> &'static [&'static str] {
    match kind {
        "rules" => &[
            "teamRules",
            "teamRules.maxMegas",
            "teamRules.uniqueTypes",
            "teamRules.factions[].name",
            "teamRules.limits[].pool[].values",
            "teamRules.points.budget",
            "teamRules.extra",
        ],
        "master" => &[
            "settings.maxBuffStages",
            "settings.buffDivisor",
            "pokemon[].dex",
            "pokemon[].types",
            "pokemon[].types[]",
            "pokemon[].formChange.type",
            "pokemon[].family.parent",
            "pokemon[].defaultIVs.cp1500",
            "pokemon[].thirdMoveCost",
            "pokemon[].released",
            "moves[].type",
            "moves[].category",
            "moves[].damageMethod",
            "moves[].buffTarget",
            "moves[].energyGain",
            "moves[].buffs",
            "moves[].tags[]",
            "cups[].filterTargets",
            "cups[].include[].values[]",
            "rankingScenarios[].shields",
            "formats[].cp",
            "greatLeagueIneligible[]",
        ],
        "rankings" => &[
            "speciesName",
            "score",
            "scores[]",
            "moveset[]",
            "moves.fastMoves[].uses",
            "moves.chargedMoves[].moveId",
        ],
        "overrides" => &[
            "fastMove",
            "chargedMoves[]",
            "extraChargedMoves",
            "editorNotes",
            "editorScore",
        ],
        "group" => &[
            "fastMove",
            "fastMoves",
            "ivs[]",
            "level",
            "shadowType",
            "chargedMoves",
        ],
        "trim" => &[
            "moveset",
            "moves.fastMoves",
            "moves.extraChargedMoves[].moveId",
        ],
        "rows" => &[
            "rating",
            "moveset[]",
            "matchups[].rating",
            "counters[].opponent",
            "scores[]",
            "stats.atk",
        ],
        "archetypes" => &[
            "level",
            "reactionTime",
            "strategies",
            "strategies[]",
            "unknown",
        ],
        _ => unreachable!(),
    }
}

fn field_cases(kind: &str, cases: &mut BTreeSet<String>) {
    for field in fields(kind) {
        for value in [
            "null",
            "false",
            "1.5",
            "2147483648",
            r#""?""#,
            "[]",
            "[1]",
            "[1,2,3]",
            "{}",
        ] {
            let mut text = value.to_owned();
            for key in field.rsplit('.') {
                if let Some(name) = key.strip_suffix("[]") {
                    text = format!(r#"{{"{name}":[{text}]}}"#);
                } else {
                    text = format!(r#"{{"{key}":{text}}}"#);
                }
            }
            if kind != "master" && kind != "rules" {
                text = format!("[{text}]");
            }
            cases.insert(text);
        }
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let ranking = r#"[{"speciesId":"azumarill","score":12.5,"moveset":["A",["B"]],"moves":{"fastMoves":[{"moveId":"A"}]}}]"#;
    for (kind, complete) in [
        (
            "master",
            "\u{feff}{\r\n  \"settings\":{\"maxBuffStages\":4,\"buffDivisor\":4.0},\n  \"formats\":[{\"title\":\"Pokémon ⚡ \\uD83D\\uDE00\"}],\"moves\":[],\"pokemon\":[]}",
        ),
        (
            "rules",
            r#"{"teamRules":{"maxMegas":1,"points":{"budget":5,"floor":1},"uniqueTypes":true}}"#,
        ),
        ("rankings", ranking),
        (
            "overrides",
            r#"[{"speciesId":"a","fastMove":["A"],"editorNotes":"x\ny","weight":0.01e+2}]"#,
        ),
        (
            "group",
            r#"[{"speciesId":"a","ivs":[0,15,15],"chargedMoves":["A","B"]}]"#,
        ),
        ("trim", ranking),
        (
            "rows",
            r#"[{"speciesId":"é","rating":1,"scores":[null,2],"matchups":[{"opponent":"b","rating":4}]}]"#,
        ),
        (
            "archetypes",
            r#"[{"level":1,"name":"Débutant","strategies":["DEFAULT","SHIELD"]}]"#,
        ),
    ] {
        let mut cases = malformed(kind, complete);
        field_cases(kind, &mut cases);
        if kind == "master" {
            for entry in [
                r#"{"pokemon":[{"speciesId":"a","speciesName":"A","types":["fire","none"],"thirdMoveCost":true}]}"#,
                r#"{"moves":[{"moveId":"A","type":"water","buffs":[1,0]}]}"#,
                r#"{"moves":[{"moveId":"A","type":"water","buffs":[1,0],"buffTarget":"self","buffApplyChance":"oops"}]}"#,
                r#"{"rankingScenarios":[{"slug":"a","shields":[1,1],"energy":[0,0,0]}]}"#,
            ] {
                cases.insert(entry.to_owned());
            }
        }
        if kind == "trim" {
            // Arbitrary JSON fields round-trip through serde_json::Value.
            for value in [
                r#"{"z":2,"a":[{"z":3,"a":4}],"\u007a":1}"#,
                r#"{"雪":1,"\ud83d\ude00":2,"é":3,"e\u0301":4,"\n":5,"\u0000":false}"#,
                r#""\b\t\n\f\r\/\\\"\u0001\u001f\u007f\u0080\u2028\u2029""#,
                r#"[0,-0,0.0,-0.0,2.00,1E+0,1.2e-5,1e-6,1e15,1e16,1.0e308]"#,
                r#"[18446744073709551615,18446744073709551616,-9223372036854775808,-9223372036854775809]"#,
                r#"[1.7976931348623157e308,5e-324,-1e-400,-0e99999999999999,1e-99999999999999]"#,
                r#"[true,null,[],{}]"#,
            ] {
                cases.insert(format!(
                    r#"[{{"speciesId":"a","score":{value},"moveset":[{value}]}}]"#
                ));
            }
            let numbers = (-324..=308)
                .map(|e| format!("1.2345678901234567e{e}"))
                .collect::<Vec<_>>()
                .join(",");
            cases.insert(format!(r#"[{{"speciesId":"a","score":[{numbers}]}}]"#));
            for depth in [125, 126, 127, 128, 256] {
                let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
                cases.insert(format!(r#"[{{"speciesId":"a","score":{nested}}}]"#));
            }
        }
        cases.insert(complete.to_owned());
        for text in [
            "1e-5",
            "-1.23e-5",
            "1e16",
            "1.0e-6",
            "1e308",
            r#""\u3000\uFE0F\u0000""#,
            "[[]]",
            r#"[["a"]]"#,
            r#"[["a",null]]"#,
            r#"[{"unknown":"\ud800"}]"#,
            r#"{"moves":[{"type":{zero}}]}"#,
            r#"{"moves":[{"type":{"fire":null}}]}"#,
            r#"{"moves":[{"moveId":"A","type":"water","buffs":[1,0],"buffTarget":"self"}]}"#,
        ] {
            cases.insert(text.to_owned());
        }
        // Replace one character in a real document. Include errors which
        // precede another malformed token and valid changes to ignored fields.
        for (i, ch) in complete.char_indices() {
            for replacement in ["", "{", "]", ":", ",", "\"", "1e-", "☃", "\\", "\n", "null"] {
                let mut value = complete.to_owned();
                value.replace_range(i..i + ch.len_utf8(), replacement);
                cases.insert(value);
            }
        }
        for text in cases {
            write_case(&mut out, kind, text.as_bytes())?;
        }
        for (i, _) in complete.char_indices() {
            let mut bytes = complete.as_bytes().to_owned();
            bytes[i] = 0xff;
            write_case(&mut out, kind, &bytes)?;
        }
        for bytes in [
            b"[\xff]".as_slice(),
            b"[{\"speciesId\":\"\xed\xa0\x80\"}]",
            b"[{\"name\":\"\xf0\x9f\"}]",
            b"{\"bad\":\"\xc0\x80\"}",
            b"{\"settings\":\"\xff\"}",
            b"{\"formats\":[{\"title\":\"\xff\"}]}",
            b"{\"formats\":[{\"title\":\"\xff",
            b"{\"formats\":[{\"title\":\"\xff\\q\"}]}",
        ] {
            write_case(&mut out, kind, bytes)?;
        }
    }
    out.flush()
}

fn write_case(out: &mut impl Write, kind: &str, bytes: &[u8]) -> io::Result<()> {
    let (error, output) = if kind == "trim" {
        match gamemaster::trim_rankings(bytes) {
            Ok(v) => (String::new(), String::from_utf8(v).expect("JSON is UTF-8")),
            Err(e) => (e.to_string(), String::new()),
        }
    } else {
        (diagnostic(kind, bytes).unwrap_or_default(), String::new())
    };
    serde_json::to_writer(
        &mut *out,
        &Case {
            kind,
            bytes,
            error,
            output,
        },
    )?;
    writeln!(out)
}
