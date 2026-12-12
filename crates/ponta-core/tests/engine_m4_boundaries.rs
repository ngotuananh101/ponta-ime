//! Synthetic edge oracles without an implementation-derived expected projection.
#![forbid(unsafe_code)]

use ponta_core::orthography::TonePolicy;
use ponta_core::{CoreError, Decision, Engine, Event, InputMethod, Options};

fn text(engine: &mut Engine, keys: &str) {
    assert!(keys.is_ascii());
    for i in 0..keys.len() {
        let step = engine.handle(Event::Text(&keys[i..i + 1])).unwrap();
        assert_eq!(step.decision, Decision::Consumed);
        assert_eq!(step.committed, None);
    }
}

#[test]
fn cross_event_join_uses_raw_even_at_both_caps() {
    for (method, tones) in [(InputMethod::Telex, "sf"), (InputMethod::Vni, "12")] {
        let raw = format!("a{}{}", tones.repeat(384), "b".repeat(255));
        let rendered = format!("à{}", "b".repeat(255));
        assert_eq!(raw.len(), 1024);
        for (trigger, expected) in [("\u{301}", &raw), ("b", &rendered)] {
            let mut engine = Engine::new(Options {
                input_method: method,
                ..Options::default()
            });
            text(&mut engine, &raw);
            let before = engine.snapshot();
            assert_eq!(before.composition, rendered);
            assert_eq!(before.raw, raw);
            let step = engine.handle(Event::Text(trigger)).unwrap();
            assert_eq!(step.revision, 1025);
            assert_eq!(step.committed.as_ref(), Some(expected));
            assert_eq!(step.decision, Decision::PassThrough);
            assert!(step.composition.is_empty());
            assert!(engine.snapshot().raw.is_empty());
            assert_eq!(
                engine.handle(Event::Undo).unwrap().decision,
                Decision::PassThrough
            );
            text(&mut engine, "a");
            assert_eq!(engine.snapshot().composition, "a");
        }
    }
}

#[test]
fn a_tone_cohort_moves_but_does_not_revive_when_its_host_is_removed() {
    for (policy, after_coda, after_host) in [
        (TonePolicy::A, "hóa", ("hó", "hofs")),
        (TonePolicy::B, "hoá", ("ho", "ho")),
    ] {
        let mut engine = Engine::new(Options {
            tone_policy: policy,
            ..Options::default()
        });
        text(&mut engine, "hoafsn");
        assert_eq!(engine.snapshot().composition, "hoán");
        engine.handle(Event::Backspace).unwrap();
        assert_eq!(engine.snapshot().composition, after_coda);
        assert_eq!(engine.snapshot().raw, "hoafs");
        engine.handle(Event::Backspace).unwrap();
        let snapshot = engine.snapshot();
        assert_eq!(
            (snapshot.composition.as_str(), snapshot.raw.as_str()),
            after_host
        );
        assert_eq!(
            engine
                .handle(Event::RestoreRaw)
                .unwrap()
                .committed
                .as_deref(),
            Some(after_host.1)
        );
    }
}

#[test]
fn rejected_text_leaves_the_later_history_projection_intact() {
    let mut engine = Engine::new(Options::default());
    text(&mut engine, "asSf");
    let before = engine.snapshot();
    assert_eq!(
        engine.handle(Event::Text("a\u{301}b")),
        Err(CoreError::InvalidText)
    );
    assert_eq!(engine.snapshot(), before);
    assert_eq!(engine.handle(Event::Undo).unwrap().composition, "áf");
    assert_eq!(engine.snapshot().raw, "asf");
    assert_eq!(engine.handle(Event::Backspace).unwrap().composition, "á");
    assert_eq!(
        engine
            .handle(Event::RestoreRaw)
            .unwrap()
            .committed
            .as_deref(),
        Some("as")
    );
}

#[test]
fn oversized_unsupported_grapheme_passes_without_becoming_owned() {
    for count in [16, 257, 16_384] {
        let mut engine = Engine::new(Options::default());
        text(&mut engine, "as");
        let cluster = format!("a{}", "\u{301}".repeat(count));
        let step = engine.handle(Event::Text(&cluster)).unwrap();
        assert_eq!(step.committed.as_deref(), Some("á"));
        assert_eq!(step.decision, Decision::PassThrough);
        assert!(step.composition.is_empty());
        assert!(engine.snapshot().raw.is_empty());
        assert_eq!(engine.handle(Event::RestoreRaw).unwrap().committed, None);
    }
}
