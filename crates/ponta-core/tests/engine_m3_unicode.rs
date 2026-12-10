//! Exercise both command decoders and both output forms against the independent M1 oracle.

#![forbid(unsafe_code)]

use ponta_core::{Decision, Engine, Event, InputMethod, Options, unicode::Normalization};
use serde::Deserialize;

#[derive(Deserialize)]
struct Oracle {
    glyphs: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    base: String,
    diacritic: String,
    tone: String,
    case: String,
    nfc: String,
    nfd: String,
}

#[test]
fn both_methods_generate_every_vietnamese_vowel_in_nfc_and_nfd() {
    let oracle: Oracle =
        serde_json::from_str(include_str!("../../../tests/fixtures/unicode/glyphs.json")).unwrap();
    assert_eq!(oracle.glyphs.len(), 144);

    for row in oracle.glyphs {
        let base = match row.case.as_str() {
            "Lower" => row.base.to_ascii_lowercase(),
            "Upper" => row.base,
            _ => panic!("unknown oracle case"),
        };
        for input_method in [InputMethod::Telex, InputMethod::Vni] {
            let shape = match (input_method, row.diacritic.as_str()) {
                (_, "None") => "",
                (InputMethod::Telex, "Circumflex") => &base,
                (InputMethod::Telex, "Breve" | "Horn") => "w",
                (InputMethod::Vni, "Circumflex") => "6",
                (InputMethod::Vni, "Horn") => "7",
                (InputMethod::Vni, "Breve") => "8",
                _ => panic!("unknown oracle shape"),
            };
            let tone = match (input_method, row.tone.as_str()) {
                (_, "None") => "",
                (InputMethod::Telex, "Acute") => "s",
                (InputMethod::Telex, "Grave") => "f",
                (InputMethod::Telex, "HookAbove") => "r",
                (InputMethod::Telex, "Tilde") => "x",
                (InputMethod::Telex, "DotBelow") => "j",
                (InputMethod::Vni, "Acute") => "1",
                (InputMethod::Vni, "Grave") => "2",
                (InputMethod::Vni, "HookAbove") => "3",
                (InputMethod::Vni, "Tilde") => "4",
                (InputMethod::Vni, "DotBelow") => "5",
                _ => panic!("unknown oracle tone"),
            };
            let raw = format!("{base}{shape}{tone}");
            for (output_normalization, expected) in [
                (Normalization::Nfc, &row.nfc),
                (Normalization::Nfd, &row.nfd),
            ] {
                let mut engine = Engine::new(Options {
                    input_method,
                    output_normalization,
                    ..Options::default()
                });
                for index in 0..raw.len() {
                    let step = engine.handle(Event::Text(&raw[index..=index])).unwrap();
                    assert_eq!(step.decision, Decision::Consumed);
                    assert_eq!(step.committed, None);
                    assert_eq!(step.revision, index as u64 + 1);
                }
                let snapshot = engine.snapshot();
                assert_eq!(&snapshot.composition, expected, "{input_method:?} {raw}");
                assert_eq!(snapshot.raw, raw);
                let commit = engine.handle(Event::Commit).unwrap();
                assert_eq!(commit.committed.as_ref(), Some(expected));
                assert_eq!(commit.decision, Decision::Consumed);
                assert!(commit.composition.is_empty());
            }
        }
    }
}
