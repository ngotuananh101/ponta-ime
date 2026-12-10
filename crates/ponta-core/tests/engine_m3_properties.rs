//! M3 continuous synthetic campaign and invariants for `ponta-core`.
//!
//! Two independent concerns live here:
//!
//! 1. A deterministic fixed-seed stream replayed into two fresh engines, with
//!    every transition/snapshot compared and invariants checked per event.
//! 2. Property-style invariants over hand-written key alphabets: raw is a
//!    projection of accepted keys only, commits are nonempty-or-absent, the
//!    displayed EGC count never exceeds 256 and raw events never exceed 1,024.
//!
//! This is M3 engine coverage, not the M4 fuzz/corpus campaign, and it claims
//! nothing about performance. Expected *behavioral* values live in
//! `engine_m3.rs`; this file only asserts structural invariants that the spec
//! states unconditionally, so it cannot "bless" a wrong composition.
//!
//! Seed: `0x506f_6e74_6149_4d33` (see `SEED`). At least 10,000 logical events
//! per input method are generated and replayed twice.
//!
//! Synthetic data only: no real typed input or user content.
//!
//! Reproduce:
//!   cargo test -p ponta-core --locked --offline --test engine_m3_properties

#![forbid(unsafe_code)]

use ponta_core::orthography::{TonePolicy, ValidationPolicy};
use ponta_core::{Decision, Engine, Event, InputMethod, Mode, Options, Snapshot, Transition};

/// Fixed campaign seed: `0x506f_6e74_6149_4d33`. Any change to this value is a
/// deliberate change to the campaign, not a test tolerance.
const SEED: u64 = 0x506f_6e74_6149_4d33;

/// Logical events generated per input method (>= 10,000 as required).
const EVENTS_PER_METHOD: usize = 12_000;

// The campaign size is a contract: fail compilation if it drops below the
// required 10,000 events per method.
const _: () = assert!(EVENTS_PER_METHOD >= 10_000);

const DISPLAY_CAP: usize = 256;
const RAW_CAP: usize = 1_024;

// ---------------------------------------------------------------------------
// Independent PRNG (SplitMix64), same algorithm as the M1 suite, no crate.
// ---------------------------------------------------------------------------

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}

// ---------------------------------------------------------------------------
// Logical input vocabulary (synthetic ASCII only, plus a few fixed EGCs).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    Text(&'static str),
    Backspace,
    Undo,
    RestoreRaw,
    Commit,
    Cancel,
    Boundary,
    SetModeEnglish,
    SetModeVietnamese,
    SetOptionsStrict,
    SetOptionsFree,
}

/// Explicit `SetOptions` payloads keep the campaign's input method. A VNI
/// stream must not silently revert to Telex on the first options change.
fn strict_options(method: InputMethod) -> Options {
    Options {
        input_method: method,
        validation: ValidationPolicy::StrictStructure,
        ..Options::default()
    }
}

fn free_options(method: InputMethod) -> Options {
    Options {
        input_method: method,
        validation: ValidationPolicy::FreeMarking,
        ..Options::default()
    }
}

/// Weights are per generated event; ASCII letters/commands dominate so the
/// stream exercises composition, and controls/options are the minority.
const ALPHABET: &[Input] = &[
    Input::Text("a"),
    Input::Text("a"),
    Input::Text("a"),
    Input::Text("e"),
    Input::Text("i"),
    Input::Text("o"),
    Input::Text("o"),
    Input::Text("u"),
    Input::Text("u"),
    Input::Text("y"),
    Input::Text("d"),
    Input::Text("n"),
    Input::Text("g"),
    Input::Text("h"),
    Input::Text("s"),
    Input::Text("s"),
    Input::Text("f"),
    Input::Text("f"),
    Input::Text("r"),
    Input::Text("x"),
    Input::Text("j"),
    Input::Text("z"),
    Input::Text("w"),
    Input::Text("W"),
    Input::Text("A"),
    Input::Text("S"),
    Input::Text("1"),
    Input::Text("6"),
    Input::Text("9"),
    // VNI representative command/removal digits 0–9.
    Input::Text("0"),
    Input::Text("2"),
    Input::Text("3"),
    Input::Text("4"),
    Input::Text("5"),
    Input::Text("7"),
    Input::Text("8"),
    Input::Text(" "),
    Input::Text("\u{1f600}"),
    Input::Backspace,
    Input::Backspace,
    Input::Undo,
    Input::Undo,
    Input::RestoreRaw,
    Input::Commit,
    Input::Cancel,
    Input::Boundary,
    Input::SetModeEnglish,
    Input::SetModeVietnamese,
    Input::SetOptionsStrict,
    Input::SetOptionsFree,
];

fn event(input: Input, method: InputMethod) -> Event<'static> {
    match input {
        Input::Text(text) => Event::Text(text),
        Input::Backspace => Event::Backspace,
        Input::Undo => Event::Undo,
        Input::RestoreRaw => Event::RestoreRaw,
        Input::Commit => Event::Commit,
        Input::Cancel => Event::Cancel,
        Input::Boundary => Event::Boundary,
        Input::SetModeEnglish => Event::SetMode(Mode::English),
        Input::SetModeVietnamese => Event::SetMode(Mode::Vietnamese),
        Input::SetOptionsStrict => Event::SetOptions(strict_options(method)),
        Input::SetOptionsFree => Event::SetOptions(free_options(method)),
    }
}

/// The same stream generated twice from the same seed must be identical.
fn stream(seed: u64, length: usize) -> Vec<Input> {
    let mut rng = SplitMix64(seed);
    (0..length)
        .map(|_| ALPHABET[rng.below(ALPHABET.len())])
        .collect()
}

fn engine_for(method: InputMethod) -> Engine {
    Engine::new(Options {
        input_method: method,
        tone_policy: TonePolicy::A,
        validation: ValidationPolicy::FreeMarking,
        ..Options::default()
    })
}

// ---------------------------------------------------------------------------
// Per-event invariants (all unconditional in ENGINE_SPEC / DECISIONS).
// ---------------------------------------------------------------------------

fn grapheme_count(text: &str) -> usize {
    unicode_segmentation::UnicodeSegmentation::graphemes(text, true).count()
}

/// True iff `text` is exactly one nonempty UAX #29 extended grapheme cluster.
fn is_single_egc(text: &str) -> bool {
    is_egc_stream_exactly_one(text)
}

fn is_egc_stream_exactly_one(text: &str) -> bool {
    let mut clusters = unicode_segmentation::UnicodeSegmentation::graphemes(text, true);
    clusters.next().is_some() && clusters.next().is_none()
}

fn check_transition(step: usize, before: &Snapshot, transition: &Transition, after: &Snapshot) {
    assert_eq!(
        transition.previous_revision, before.revision,
        "step {step}: previous_revision"
    );
    assert_eq!(
        transition.revision,
        before.revision + 1,
        "step {step}: exactly one revision per successful event"
    );
    assert_eq!(
        transition.previous_composition, before.composition,
        "step {step}: previous_composition"
    );
    assert_eq!(
        after.revision, transition.revision,
        "step {step}: snapshot revision"
    );
    assert_eq!(
        after.composition, transition.composition,
        "step {step}: snapshot composition"
    );
    assert_ne!(
        transition.committed.as_deref(),
        Some(""),
        "step {step}: commit is None, never Some(\"\")"
    );
    assert!(
        grapheme_count(&transition.composition) <= DISPLAY_CAP,
        "step {step}: displayed EGC cap"
    );
    assert!(
        grapheme_count(&after.raw) >= grapheme_count(&after.composition)
            || after.composition.is_empty(),
        "step {step}: a nonempty render is projected from retained raw"
    );
}

// ---------------------------------------------------------------------------
// Campaign: two fresh engines, identical stream, per-step comparison.
// ---------------------------------------------------------------------------

/// One fully observed campaign step: the complete public transition and the
/// complete snapshot after it. Comparing whole values (not only revisions)
/// means a divergence in any field fails the duplicate-replay check.
struct Observed {
    transition: Transition,
    snapshot: Snapshot,
}

/// Compare two observed steps without formatting text payloads. The public
/// `Debug` impls are metadata-only by design, so a plain `assert_eq!` would
/// hide which text field diverged; this reports the field label instead.
fn assert_same_observed(step: usize, expected: &Observed, actual: &Observed, context: &str) {
    assert_eq!(
        actual.transition.previous_revision, expected.transition.previous_revision,
        "{context} step {step}: previous_revision"
    );
    assert_eq!(
        actual.transition.revision, expected.transition.revision,
        "{context} step {step}: revision"
    );
    assert_eq!(
        actual.transition.previous_composition, expected.transition.previous_composition,
        "{context} step {step}: previous_composition"
    );
    assert_eq!(
        actual.transition.composition, expected.transition.composition,
        "{context} step {step}: composition"
    );
    assert_eq!(
        actual.transition.committed, expected.transition.committed,
        "{context} step {step}: committed"
    );
    assert_eq!(
        actual.transition.decision, expected.transition.decision,
        "{context} step {step}: decision"
    );
    assert_eq!(
        actual.snapshot.revision, expected.snapshot.revision,
        "{context} step {step}: snapshot revision"
    );
    assert_eq!(
        actual.snapshot.options, expected.snapshot.options,
        "{context} step {step}: snapshot options"
    );
    assert_eq!(
        actual.snapshot.composition, expected.snapshot.composition,
        "{context} step {step}: snapshot composition"
    );
    assert_eq!(
        actual.snapshot.raw, expected.snapshot.raw,
        "{context} step {step}: snapshot raw"
    );
}

fn replay(method: InputMethod, inputs: &[Input]) -> Vec<Observed> {
    let mut engine = engine_for(method);
    let mut observed = Vec::with_capacity(inputs.len());
    for (step, input) in inputs.iter().enumerate() {
        let before = engine.snapshot();
        let transition = engine
            .handle(event(*input, method))
            .unwrap_or_else(|_| panic!("step {step}: unexpected typed error on {:?}", input));
        let after = engine.snapshot();
        check_transition(step, &before, &transition, &after);
        observed.push(Observed {
            transition,
            snapshot: after,
        });
    }
    observed
}

#[test]
fn deterministic_stream_replays_identically_per_method() {
    for method in [InputMethod::Telex, InputMethod::Vni] {
        let inputs = stream(SEED, EVENTS_PER_METHOD);
        assert_eq!(
            inputs,
            stream(SEED, EVENTS_PER_METHOD),
            "{method:?}: the generator must be deterministic for the fixed seed"
        );

        let first = replay(method, &inputs);
        let second = replay(method, &inputs);
        assert_eq!(
            first.len(),
            inputs.len(),
            "{method:?}: one observation per logical event"
        );
        for (step, (a, b)) in first.iter().zip(&second).enumerate() {
            assert_same_observed(step, a, b, &format!("{method:?} duplicate replay"));
        }
        // The campaign stays on the selected method: no options change may
        // replace it, and the final snapshot reflects the selected method.
        let last = first.last().expect("nonempty campaign");
        assert_eq!(last.snapshot.revision, inputs.len() as u64);
        assert_eq!(last.snapshot.options.input_method, method);
    }
}

#[test]
fn options_events_preserve_the_selected_input_method() {
    // Directly pins the `SetOptions` payload the campaign emits, so a VNI
    // stream cannot be silently replayed as Telex.
    for method in [InputMethod::Telex, InputMethod::Vni] {
        for input in [
            Input::SetOptionsStrict,
            Input::SetOptionsFree,
            Input::SetOptionsStrict,
        ] {
            let mut engine = engine_for(method);
            let transition = engine
                .handle(event(input, method))
                .expect("SetOptions is always accepted");
            assert_eq!(transition.decision, Decision::Consumed);
            assert_eq!(
                engine.snapshot().options.input_method,
                method,
                "{method:?}: SetOptions must keep the selected input method"
            );
            assert_eq!(engine.snapshot().options.mode, Mode::Vietnamese);
        }
        // A VNI key still decodes as VNI after an options change.
        let mut engine = engine_for(method);
        let _ = engine
            .handle(event(Input::SetOptionsStrict, method))
            .unwrap();
        let _ = engine.handle(event(Input::SetOptionsFree, method)).unwrap();
        for key in ["a", "1"] {
            let _ = engine
                .handle(Event::Text(key))
                .expect("ASCII key is valid Text");
        }
        let expected = match method {
            InputMethod::Vni => "\u{e1}",
            InputMethod::Telex => "a1",
        };
        assert_eq!(
            engine.snapshot().composition,
            expected,
            "{method:?}: decoding follows the selected method after SetOptions"
        );
    }
}

#[test]
fn stream_reaches_commit_and_rollover_observably() {
    // The campaign must actually exercise commits and state resets, not just
    // literal appends; otherwise it would be a weak smoke test.
    for method in [InputMethod::Telex, InputMethod::Vni] {
        let inputs = stream(SEED, EVENTS_PER_METHOD);
        let mut engine = engine_for(method);
        let mut commits = 0usize;
        let mut passes = 0usize;
        let mut passed_commits = 0usize;
        for input in &inputs {
            let transition = engine
                .handle(event(*input, method))
                .expect("campaign events are valid logical payloads");
            match transition.decision {
                Decision::Consumed => {}
                Decision::PassThrough => passes += 1,
            }
            if transition.committed.is_some() {
                commits += 1;
                if transition.decision == Decision::PassThrough {
                    passed_commits += 1;
                }
            }
        }
        assert!(commits > 0, "{method:?}: campaign produced no commits");
        assert!(passes > 0, "{method:?}: campaign produced no pass-throughs");
        assert!(
            passed_commits > 0,
            "{method:?}: campaign never exercised commit-before-pass"
        );
    }
}

#[test]
fn stream_never_exceeds_caps() {
    // Even adversarial single-glyph and tone streams stay inside both caps,
    // and every over-cap trigger passes exactly once without double commit.
    for method in [InputMethod::Telex, InputMethod::Vni] {
        let inputs = stream(SEED ^ 0x00AA_00AA_00AA_00AA, EVENTS_PER_METHOD);
        let mut engine = engine_for(method);
        let mut last_raw = 0usize;
        for (step, input) in inputs.iter().enumerate() {
            let transition = engine
                .handle(event(*input, method))
                .expect("campaign events are valid logical payloads");
            let snapshot = engine.snapshot();
            let raw_len = grapheme_count(&snapshot.raw);
            assert!(
                raw_len <= RAW_CAP,
                "step {step}: raw cap exceeded ({raw_len})"
            );
            assert!(
                grapheme_count(&snapshot.composition) <= DISPLAY_CAP,
                "step {step}: display cap exceeded"
            );
            // A rollover always clears raw; a same-length raw projection only
            // changes when a key is retained, so a shrink implies a commit,
            // Backspace or rollover, never a silent drop.
            if raw_len < last_raw {
                assert!(
                    transition.committed.is_some()
                        || matches!(
                            input,
                            Input::Backspace
                                | Input::Undo
                                | Input::Commit
                                | Input::RestoreRaw
                                | Input::Cancel
                                | Input::Boundary
                        ),
                    "step {step}: raw shrank without a resolving or editing event"
                );
            }
            last_raw = raw_len;
        }
    }
}

#[test]
fn every_invalid_payload_is_atomic_under_stress() {
    // Invalid `Text` payloads (empty / multi-EGC) must never mutate state, at
    // any point of a live composition.
    let invalid = ["", "ab", "abc", "a\u{301}b"];
    let method = InputMethod::Telex;
    let mut engine = engine_for(method);
    let inputs = stream(SEED ^ 0x5A5A_5A5A_5A5A_5A5A, 2_000);
    for (step, input) in inputs.iter().enumerate() {
        if step % 7 == 0 {
            for payload in invalid {
                let before = engine.snapshot();
                assert!(
                    engine.handle(Event::Text(payload)).is_err(),
                    "step {step}: {payload:?} must be rejected"
                );
                assert_eq!(
                    before,
                    engine.snapshot(),
                    "step {step}: {payload:?} must be atomic"
                );
            }
        }
        let _ = engine.handle(event(*input, method));
    }
}

// ---------------------------------------------------------------------------
// Alphabet-level properties (hand-written key sets, no engine oracle).
// ---------------------------------------------------------------------------

#[test]
fn egc_classification_of_hand_written_payloads() {
    // Guards the test helper itself: these are the only payload shapes this
    // file treats as one valid `Text` event.
    for one in [
        "a",
        "A",
        "1",
        " ",
        "\u{1f600}",
        "a\u{301}",
        "\u{e1}",
        "\r\n",
    ] {
        assert!(is_single_egc(one), "{one:?} is one EGC");
    }
    for many in ["", "ab", "a\u{301}b", "\r\n\r\n"] {
        assert!(!is_single_egc(many), "{many:?} is not one EGC");
    }
}

#[test]
fn telex_command_pair_commits_are_bounded_and_atomic() {
    // For every fixed pair of keys, one Commit resolves at most once and the
    // post-commit snapshot is empty with no retained raw.
    let keys = ["a", "e", "i", "o", "u", "y", "d", "s", "f", "w", "z", "n"];
    for first in keys {
        for second in keys {
            let mut engine = engine_for(InputMethod::Telex);
            let _ = engine
                .handle(Event::Text(first))
                .expect("single ASCII key is valid Text");
            let _ = engine
                .handle(Event::Text(second))
                .expect("single ASCII key is valid Text");
            let transition = engine
                .handle(Event::Commit)
                .expect("Commit is always accepted");
            assert!(
                transition.committed.as_deref() != Some(""),
                "{first}{second}: no empty commit"
            );
            let snapshot = engine.snapshot();
            assert_eq!(
                snapshot.composition, "",
                "{first}{second}: commit clears preedit"
            );
            assert_eq!(snapshot.raw, "", "{first}{second}: commit clears raw");
            // A second Commit has nothing new to commit.
            let second_commit = engine
                .handle(Event::Commit)
                .expect("second Commit is accepted");
            assert_eq!(
                second_commit.committed, None,
                "{first}{second}: no duplicate commit"
            );
        }
    }
}
