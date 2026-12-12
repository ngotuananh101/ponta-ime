//! Check raw restoration for unresolved inventory candidates, not their validity.
#![forbid(unsafe_code)]

use std::collections::HashSet;

use ponta_core::orthography::ValidationPolicy;
use ponta_core::{Decision, Engine, Event, InputMethod, Options};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const LEDGER: &str =
    include_str!("../../../tests/fixtures/corpus/m4-orthography-classification.tsv");

#[test]
fn classified_forms_match_product() {
    let mut forms = HashSet::new();
    let mut skeletons = HashSet::new();
    let mut held = 0;
    for line in LEDGER.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let [
            text,
            stem,
            family,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            class,
            _,
            parser,
            test,
            _,
            _,
            _,
        ] = row.as_slice()
        else {
            panic!("malformed classification row: {line}");
        };
        assert!(forms.insert(*text), "duplicate classification for {text}");
        assert_eq!(text.nfc().collect::<String>(), *text, "{line}");
        assert_eq!(text.to_lowercase(), *text, "{line}");
        assert_eq!(*class, "AMBIGUOUS", "{line}");
        assert_eq!(*parser, "-", "{line}");
        assert_eq!(
            *test, "orthography_m4_classified::classified_forms_match_product",
            "{line}"
        );
        assert_eq!(
            *family == "HELD",
            matches!(*stem, "oet" | "pa" | "păng"),
            "{line}"
        );
        if *family == "HELD" {
            held += 1;
        } else {
            skeletons.insert(*stem);
        }
        let raw: String = text.nfd().collect();
        for validation in [
            ValidationPolicy::StrictStructure,
            ValidationPolicy::FreeMarking,
        ] {
            assert_restore(&raw, validation);
        }
    }
    // Integrity anchors for the frozen difference, not validity thresholds.
    assert_eq!(forms.len() - held, 729);
    assert_eq!(skeletons.len(), 172);
    assert_eq!(held, 14);
    eprintln!(
        "M4 classification: exact RestoreRaw for 729 unresolved and 14 held forms per validation mode"
    );
}

fn assert_restore(raw: &str, validation: ValidationPolicy) {
    // VNI glyph feeds do not interpret alphabetic input as Telex commands.
    let mut engine = Engine::new(Options {
        input_method: InputMethod::Vni,
        validation,
        ..Options::default()
    });
    for (offset, glyph) in raw.grapheme_indices(true) {
        let before = engine.snapshot();
        let step = engine.handle(Event::Text(glyph)).unwrap();
        let after = engine.snapshot();
        assert_eq!(step.decision, Decision::Consumed, "{raw:?}");
        assert_eq!(step.committed, None, "{raw:?}");
        assert_eq!(step.previous_revision, before.revision, "{raw:?}");
        assert_eq!(step.revision, before.revision + 1, "{raw:?}");
        assert_eq!(step.revision, after.revision, "{raw:?}");
        assert_eq!(step.composition, after.composition, "{raw:?}");
        assert_eq!(after.raw, raw[..offset + glyph.len()], "{raw:?}");
    }
    let before = engine.snapshot();
    let step = engine.handle(Event::RestoreRaw).unwrap();
    assert_eq!(step.previous_revision, before.revision, "{raw:?}");
    assert_eq!(step.revision, before.revision + 1, "{raw:?}");
    assert_eq!(step.previous_composition, before.composition, "{raw:?}");
    assert_eq!(step.committed.as_deref(), Some(raw), "{raw:?}");
    assert_eq!(step.decision, Decision::Consumed, "{raw:?}");
    assert!(step.composition.is_empty(), "{raw:?}");
    let after = engine.snapshot();
    assert_eq!(after.revision, step.revision, "{raw:?}");
    assert!(
        after.raw.is_empty() && after.composition.is_empty(),
        "{raw:?}"
    );
    assert_eq!(
        engine.handle(Event::Commit).unwrap().committed,
        None,
        "{raw:?}"
    );
}
