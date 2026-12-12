//! Fixed V1 scope controls, authored from D-029 rather than parser output.
#![forbid(unsafe_code)]
use ponta_core::orthography::ValidationPolicy::{FreeMarking, StrictStructure};
use ponta_core::orthography::{SyllableStatus::CompleteValid, analyze};
use ponta_core::{Decision, Engine, Event, InputMethod, Options};
use unicode_segmentation::UnicodeSegmentation;

#[test]
fn finite_v1_bounds_do_not_license_unrelated_complete_shapes() {
    for spelling in [
        "bâ", "pâ", "uốp", "buốp", "by", "đy", "giy", "giyêu", "duya", "duyu", "uya", "chuyêm",
        "chuyếc", "quyêm", "quyêng", "quyêu", "quo", "quó", "quoi", "quôi", "quoong", "oong",
        "oóc",
    ] {
        assert_ne!(analyze(spelling).status(), CompleteValid, "{spelling}");
    }
    for spelling in [
        "â", "ấ", "quâ", "bâm", "pâm", "uốt", "buộc", "hy", "khuya", "khuỷu", "chuyên", "chuyết",
        "quyên", "quyết", "quêu", "quều", "quới", "giêu", "moóc", "poóc", "gioong", "boong",
    ] {
        assert_eq!(analyze(spelling).status(), CompleteValid, "{spelling}");
    }
}

#[test]
fn outside_profile_ascii_marks_have_fixed_strict_and_free_resolution() {
    for (method, raw, states) in [
        (InputMethod::Telex, "baax", ["b", "ba", "bâ", "bẫ"]),
        (InputMethod::Vni, "ba64", ["b", "ba", "bâ", "bẫ"]),
    ] {
        for validation in [StrictStructure, FreeMarking] {
            for restore in [false, true] {
                let mut engine = Engine::new(Options {
                    input_method: method,
                    validation,
                    ..Options::default()
                });
                for (index, (key, visible)) in raw.chars().zip(states).enumerate() {
                    let mut buffer = [0; 4];
                    let step = engine
                        .handle(Event::Text(key.encode_utf8(&mut buffer)))
                        .unwrap();
                    assert_eq!(step.decision, Decision::Consumed);
                    assert_eq!(step.committed, None);
                    let snapshot = engine.snapshot();
                    assert_eq!(snapshot.raw, &raw[..=index]);
                    assert_eq!(snapshot.composition, visible);
                }
                assert_ne!(analyze("bẫ").status(), CompleteValid);
                let expected = if restore || validation == StrictStructure {
                    raw
                } else {
                    "bẫ"
                };
                let step = engine
                    .handle(if restore {
                        Event::RestoreRaw
                    } else {
                        Event::Commit
                    })
                    .unwrap();
                assert_eq!(step.committed.as_deref(), Some(expected));
                assert!(engine.snapshot().raw.is_empty());
                assert_eq!(engine.handle(Event::Commit).unwrap().committed, None);
            }
        }
    }
}

#[test]
fn outside_profile_imports_keep_raw_and_free_rendered_resolution() {
    for raw in ["bâ", "uốp", "đy", "duya", "quyêm", "quyêu", "quôi", "oóc"] {
        for method in [InputMethod::Telex, InputMethod::Vni] {
            for validation in [StrictStructure, FreeMarking] {
                for restore in [false, true] {
                    let mut engine = Engine::new(Options {
                        input_method: method,
                        validation,
                        ..Options::default()
                    });
                    for glyph in raw.graphemes(true) {
                        engine.handle(Event::Text(glyph)).unwrap();
                    }
                    let snapshot = engine.snapshot();
                    assert_eq!(snapshot.raw, raw);
                    let expected = if restore || validation == StrictStructure {
                        raw
                    } else {
                        &snapshot.composition
                    };
                    let step = engine
                        .handle(if restore {
                            Event::RestoreRaw
                        } else {
                            Event::Commit
                        })
                        .unwrap();
                    assert_eq!(step.decision, Decision::Consumed);
                    assert_eq!(step.committed.as_deref(), Some(expected), "{raw}");
                    assert!(engine.snapshot().raw.is_empty());
                    assert_eq!(engine.handle(Event::Commit).unwrap().committed, None);
                }
            }
        }
    }
}
