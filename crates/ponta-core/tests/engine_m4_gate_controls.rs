//! Authored preservation and control traces. Never counted as positive corpus inputs.
#![forbid(unsafe_code)]

use ponta_core::orthography::ValidationPolicy::StrictStructure;
use ponta_core::{Decision, Engine, Event, InputMethod, Options};

struct Step<'a> {
    event: Event<'a>,
    visible: &'a str,
    raw: &'a str,
    commit: Option<&'a str>,
    decision: Decision,
}

fn kept<'a>(event: Event<'a>, visible: &'a str, raw: &'a str) -> Step<'a> {
    Step {
        event,
        visible,
        raw,
        commit: None,
        decision: Decision::Consumed,
    }
}

fn text<'a>(key: &'a str, visible: &'a str, raw: &'a str) -> Step<'a> {
    kept(Event::Text(key), visible, raw)
}

fn resolved<'a>(event: Event<'a>, commit: &'a str, decision: Decision) -> Step<'a> {
    Step {
        event,
        visible: "",
        raw: "",
        commit: Some(commit),
        decision,
    }
}

fn run(options: Options, steps: &[Step<'_>]) {
    let mut engine = Engine::new(options);
    let mut previous = "";
    for (index, step) in steps.iter().enumerate() {
        let revision = index as u64;
        let transition = engine.handle(step.event).unwrap();
        let snapshot = engine.snapshot();
        let diagnostic = (options, index, step.raw);
        assert_eq!(transition.previous_revision, revision, "{diagnostic:?}");
        assert_eq!(transition.revision, revision + 1, "{diagnostic:?}");
        assert_eq!(transition.previous_composition, previous, "{diagnostic:?}");
        assert_eq!(transition.composition, step.visible, "{diagnostic:?}");
        assert_eq!(
            transition.committed.as_deref(),
            step.commit,
            "{diagnostic:?}"
        );
        assert_eq!(transition.decision, step.decision, "{diagnostic:?}");
        assert_eq!(snapshot.composition, step.visible, "{diagnostic:?}");
        assert_eq!(snapshot.raw, step.raw, "{diagnostic:?}");
        assert_eq!(snapshot.revision, revision + 1, "{diagnostic:?}");
        assert_eq!(snapshot.options, options, "{diagnostic:?}");
        previous = step.visible;
    }
}

fn strict(input_method: InputMethod) -> Options {
    Options {
        input_method,
        validation: StrictStructure,
        ..Options::default()
    }
}

#[test]
fn checked_final_does_not_infer_a_permitted_tone_on_boundary() {
    use Decision::PassThrough;
    // A tone legal in the open syllable does not make the checked coda complete.
    // Passing the boundary resolves to retained raw, including the invisible key.
    run(
        strict(InputMethod::Telex),
        &[
            text("b", "b", "b"),
            text("a", "ba", "ba"),
            text("f", "bà", "baf"),
            text("c", "bàc", "bafc"),
            text("h", "bàch", "bafch"),
            resolved(Event::Text(" "), "bafch", PassThrough),
            text("a", "a", "a"),
        ],
    );
    run(
        strict(InputMethod::Vni),
        &[
            text("b", "b", "b"),
            text("a", "ba", "ba"),
            text("3", "bả", "ba3"),
            text("p", "bảp", "ba3p"),
            resolved(Event::Boundary, "ba3p", PassThrough),
            text("a", "a", "a"),
        ],
    );
}

#[test]
fn reserved_qu_cannot_consume_a_tone_key_before_a_nucleus() {
    for (method, key, bare_raw, final_raw) in [
        (InputMethod::Telex, "s", "qus", "qusa"),
        (InputMethod::Vni, "1", "qu1", "qu1a"),
    ] {
        run(
            strict(method),
            &[
                text("q", "q", "q"),
                text("u", "qu", "qu"),
                text(key, bare_raw, bare_raw),
                text("a", final_raw, final_raw),
                resolved(Event::Commit, final_raw, Decision::Consumed),
            ],
        );
    }
}

#[test]
fn gi_relocates_but_backspace_does_not_resurrect_its_removed_tone() {
    for (method, tone, marked_raw, closed_raw) in [
        (InputMethod::Telex, "f", "gif", "gifa"),
        (InputMethod::Vni, "2", "gi2", "gi2a"),
    ] {
        run(
            strict(method),
            &[
                text("g", "g", "g"),
                text("i", "gi", "gi"),
                text(tone, "gì", marked_raw),
                text("a", "già", closed_raw),
                kept(Event::Backspace, "gi", "gi"),
                kept(Event::Undo, "gi", "gi"),
                resolved(Event::RestoreRaw, "gi", Decision::Consumed),
            ],
        );
    }
}

#[test]
fn conflicting_imported_tones_leave_commands_literal_and_restore_exact_bytes() {
    let raw = "a\u{0301}e\u{0300}";
    // D-018 preserves each unchanged glyph's original spelling once ambiguous.
    for (method, key, full_raw) in [
        (InputMethod::Telex, "s", "a\u{0301}e\u{0300}s"),
        (InputMethod::Vni, "1", "a\u{0301}e\u{0300}1"),
    ] {
        run(
            strict(method),
            &[
                text("a\u{0301}", "á", "a\u{0301}"),
                text("e\u{0300}", raw, raw),
                text(key, full_raw, full_raw),
                kept(Event::Undo, full_raw, full_raw),
                resolved(Event::RestoreRaw, full_raw, Decision::Consumed),
            ],
        );
    }
}

#[test]
fn undo_escape_then_remove_marks_keeps_a_distinct_tone_command_available() {
    for (method, tone, repeat, remove, other, raw) in [
        (
            InputMethod::Telex,
            "s",
            "S",
            "z",
            "f",
            ["as", "asS", "asz", "aszf"],
        ),
        (
            InputMethod::Vni,
            "1",
            "1",
            "0",
            "2",
            ["a1", "a11", "a10", "a102"],
        ),
    ] {
        // Undo first restores the tone, then removes the tone command itself.
        // Reapply and remove it to test that removal is not an escape lock.
        let escape = format!("a{repeat}");
        run(
            Options {
                input_method: method,
                ..Options::default()
            },
            &[
                text("a", "a", "a"),
                text(tone, "á", raw[0]),
                text(repeat, &escape, raw[1]),
                kept(Event::Undo, "á", raw[0]),
                kept(Event::Undo, "a", "a"),
                text(tone, "á", raw[0]),
                text(remove, "a", raw[2]),
                text(other, "à", raw[3]),
                resolved(Event::RestoreRaw, raw[3], Decision::Consumed),
            ],
        );
    }
}
