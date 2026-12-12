//! Independently authored key orders supplement the structural corpus.
#![forbid(unsafe_code)]

use ponta_core::orthography::{TonePolicy, ValidationPolicy};
use ponta_core::unicode::Normalization;
use ponta_core::{Decision, Engine, Event, InputMethod, Options};

#[test]
fn double_o_is_a_shape_command_and_repeat_escape_locks_telex() {
    let mut engine = Engine::new(Options {
        input_method: InputMethod::Telex,
        validation: ValidationPolicy::FreeMarking,
        ..Options::default()
    });
    for (revision, (key, preedit, raw)) in [
        ("x", "x", "x"),
        ("o", "xo", "xo"),
        ("o", "xô", "xoo"),
        ("o", "xoo", "xooo"),
        ("n", "xoon", "xooon"),
        ("g", "xoong", "xooong"),
        ("s", "xoongs", "xooongs"),
    ]
    .into_iter()
    .enumerate()
    {
        let step = engine.handle(Event::Text(key)).unwrap();
        assert_eq!(step.decision, Decision::Consumed);
        assert_eq!(step.committed, None);
        assert_eq!(step.revision, revision as u64 + 1);
        assert_eq!(step.composition, preedit);
        assert_eq!(engine.snapshot().raw, raw);
    }
    let commit = engine.handle(Event::RestoreRaw).unwrap();
    assert_eq!(commit.committed.as_deref(), Some("xooongs"));
    assert_eq!(commit.decision, Decision::Consumed);
    assert!(commit.composition.is_empty());
    assert!(engine.snapshot().raw.is_empty());
}

#[test]
fn mixed_case_shape_commands_and_coda_orders_match_in_both_methods() {
    for (telex, vni, nfc, nfd) in [
        ("tiEeSng", "tiE61ng", "tiẾng", "tiE\u{302}\u{301}ng"),
        ("tiEengS", "tiE6ng1", "tiẾng", "tiE\u{302}\u{301}ng"),
        ("DdaWjNg", "D9a85Ng", "ĐặNg", "Đa\u{323}\u{306}Ng"),
        ("DdaWNgj", "D9a8Ng5", "ĐặNg", "Đa\u{323}\u{306}Ng"),
        ("NguYeeNx", "NguYe6N4", "NguYễN", "NguYe\u{302}\u{303}N"),
        ("QUyeEnr", "QUye6n3", "QUyển", "QUye\u{302}\u{309}n"),
        ("GiEeNgs", "GiE6Ng1", "GiẾNg", "GiE\u{302}\u{301}Ng"),
        (
            "ThUwOwNgr",
            "ThU7O7Ng3",
            "ThƯỞNg",
            "ThU\u{31b}O\u{31b}\u{309}Ng",
        ),
    ] {
        for (method, raw) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)] {
            for (normalization, expected) in [(Normalization::Nfc, nfc), (Normalization::Nfd, nfd)]
            {
                let mut engine = Engine::new(Options {
                    input_method: method,
                    output_normalization: normalization,
                    validation: ValidationPolicy::StrictStructure,
                    tone_policy: TonePolicy::A,
                    ..Options::default()
                });
                assert!(raw.is_ascii());
                let mut previous = String::new();
                for i in 0..raw.len() {
                    let step = engine.handle(Event::Text(&raw[i..i + 1])).unwrap();
                    assert_eq!(step.previous_composition, previous);
                    assert_eq!(step.revision, (i + 1) as u64);
                    assert_eq!(step.decision, Decision::Consumed);
                    assert_eq!(step.committed, None);
                    assert_eq!(engine.snapshot().raw, raw[..i + 1]);
                    previous = step.composition;
                }
                assert_eq!(previous, expected, "{method:?} {raw} {normalization:?}");
                let boundary = engine.handle(Event::Text("·")).unwrap();
                assert_eq!(boundary.committed.as_deref(), Some(expected));
                assert_eq!(boundary.decision, Decision::PassThrough);
                assert_eq!(boundary.revision, raw.len() as u64 + 1);
                assert!(boundary.composition.is_empty());
                assert!(engine.snapshot().raw.is_empty());
            }
        }
    }
}
