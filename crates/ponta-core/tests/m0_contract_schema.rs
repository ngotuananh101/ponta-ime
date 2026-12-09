//! M0 golden input-method *contract schema* validation.
//!
//! `tests/fixtures/golden/m0_contract.json` is the typed v1 contract for the
//! future Telex/VNI engine (M3). M1 does not execute it: there is no engine
//! yet, so no case here is a pass claim. This file validates the data
//! invariants the engine will rely on (event EGC shape, revision monotonicity,
//! commit/pass accounting, ordered delivery) and that section 5 outputs are
//! all represented. Per-keystroke state is `null` where it depends on M2/M3.
//!
//! Reproduce:
//!   cargo test -p ponta-core --test m0_contract_schema --locked

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use serde::Deserialize;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    schema_version: u32,
    fixture: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    mode: String,
    input_method: String,
    options: Options,
    events: Vec<Event>,
    expected_steps: Option<Vec<Step>>,
    expected_final: Final,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    validation: String,
    tone_policy: String,
    output_normalization: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Event {
    Text {
        text: String,
    },
    Control {
        control: String,
        /// True iff a real adapter has an original event to forward. The
        /// default is a synthetic logical command, which has no original: a
        /// pass-through disposition then means *unhandled*, never a
        /// re-synthesized key (ENGINE_SPEC).
        #[serde(default)]
        external: bool,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    revision: u64,
    composition: String,
    commit: Option<String>,
    consumed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Final {
    preedit: String,
    delivered: Vec<Delivered>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Delivered {
    Commit {
        text: String,
    },
    Pass {
        text: String,
    },
    /// Forwarding the original event of an *external* control exactly once.
    /// Only an unconsumed external control may yield this; an unconsumed
    /// synthetic control has no original and therefore produces nothing.
    PassControl {
        control: String,
    },
}

fn load() -> Contract {
    let path = format!(
        "{}/../../tests/fixtures/golden/m0_contract.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse {path}: {e}"))
}

/// True iff `text` is exactly one UAX #29 extended grapheme cluster.
fn is_single_egc(text: &str) -> bool {
    let mut clusters = text.graphemes(true);
    clusters.next().is_some() && clusters.next().is_none()
}

#[test]
fn header_and_ids_are_unique() {
    let doc = load();
    assert_eq!(doc.schema_version, 1);
    assert_eq!(doc.fixture, "m0_golden_contract");
    assert!(!doc.cases.is_empty());
    let mut ids = BTreeSet::new();
    for case in &doc.cases {
        assert!(ids.insert(case.id.as_str()), "duplicate id {}", case.id);
    }
}

#[test]
fn egc_checker_accepts_legitimate_clusters() {
    // Guards the checker itself against a "starter + marks" shortcut that
    // would wrongly reject CRLF, emoji ZWJ, flags, or a leading combining mark.
    for ok in [
        "a",
        "a\u{0301}",
        "\r\n",
        "\u{1F9D1}\u{200D}\u{1F4BB}",
        "\u{1F1FB}\u{1F1F3}",
        "\u{0301}",
        " ",
    ] {
        assert!(is_single_egc(ok), "should be one EGC: {ok:?}");
    }
    for bad in ["", "ab", "a\r\nb", "a b"] {
        assert!(!is_single_egc(bad), "should not be one EGC: {bad:?}");
    }
}

#[test]
fn options_use_the_stable_vocabulary() {
    let doc = load();
    for case in &doc.cases {
        assert!(
            matches!(case.mode.as_str(), "Vietnamese" | "English"),
            "unknown mode {:?} in {}",
            case.mode,
            case.id
        );
        assert!(
            matches!(case.input_method.as_str(), "telex" | "vni" | "none"),
            "unknown input_method {:?} in {}",
            case.input_method,
            case.id
        );
        match case.mode.as_str() {
            "English" => assert_eq!(
                case.input_method, "none",
                "English case {} must use input_method none",
                case.id
            ),
            "Vietnamese" => assert!(
                matches!(case.input_method.as_str(), "telex" | "vni"),
                "Vietnamese case {} must name telex/vni",
                case.id
            ),
            _ => unreachable!(),
        }
        assert!(
            matches!(
                case.options.validation.as_str(),
                "FreeMarking" | "StrictStructure"
            ),
            "unknown validation {:?} in {}",
            case.options.validation,
            case.id
        );
        assert!(
            matches!(
                case.options.tone_policy.as_str(),
                "first_on_open_oa_oe_uy" | "second_on_open_oa_oe_uy"
            ),
            "unknown tone_policy {:?} in {}",
            case.options.tone_policy,
            case.id
        );
        assert!(
            matches!(case.options.output_normalization.as_str(), "nfc" | "nfd"),
            "unknown normalization {:?} in {}",
            case.options.output_normalization,
            case.id
        );
    }
}

#[test]
fn text_events_are_single_extended_grapheme_clusters() {
    let doc = load();
    for case in &doc.cases {
        assert!(!case.events.is_empty(), "case {} has no events", case.id);
        for event in &case.events {
            match event {
                Event::Text { text } => assert!(
                    is_single_egc(text),
                    "event {text:?} in {} is not one EGC",
                    case.id
                ),
                Event::Control { control, .. } => assert!(
                    matches!(
                        control.as_str(),
                        "backspace" | "undo" | "restore_raw" | "commit" | "cancel"
                    ),
                    "unknown control {control:?} in {}",
                    case.id
                ),
            }
        }
    }
}

#[test]
fn authored_steps_account_for_every_delivered_item() {
    let doc = load();
    let mut authored = 0;
    for case in &doc.cases {
        let Some(steps) = &case.expected_steps else {
            continue;
        };
        authored += 1;
        assert_eq!(
            steps.len(),
            case.events.len(),
            "step/event count mismatch in {}",
            case.id
        );
        for (i, step) in steps.iter().enumerate() {
            assert_eq!(
                step.revision,
                (i + 1) as u64,
                "revision must advance by 1 per event in {} at {i}",
                case.id
            );
            // A committed step must carry nonempty text; empty commits are
            // forbidden (ENGINE_SPEC: no commit is None, never Some("")).
            if let Some(commit) = &step.commit {
                assert!(
                    !commit.is_empty(),
                    "empty commit text in {} at {i}",
                    case.id
                );
            }
            // Consumed events may legitimately produce an empty composition
            // (Backspace/Commit/Cancel/RestoreRaw on empty, literal controls),
            // so no blanket nonempty requirement is imposed here.
            // Only a pass-through step may forward the original Text event;
            // it may also commit the just-resolved composition first
            // (commit-then-pass boundary), so a commit here is allowed.
            if !step.consumed {
                assert_eq!(
                    step.composition, "",
                    "pass-through step left a composition in {} at {i}",
                    case.id
                );
            }
        }
        // The ordered delivered list must equal the per-step commit/pass
        // events, proven by reconstruction (interleaving is preserved).
        let mut rebuilt: Vec<(&str, &str)> = Vec::new();
        for (step, event) in steps.iter().zip(&case.events) {
            if let Some(c) = &step.commit {
                rebuilt.push(("commit", c.as_str()));
            }
            if !step.consumed
                && let Event::Text { text } = event
            {
                rebuilt.push(("pass", text.as_str()));
            }
            if !step.consumed
                && let Event::Control {
                    control,
                    external: true,
                } = event
            {
                rebuilt.push(("pass_control", control.as_str()));
            }
        }
        let delivered: Vec<(&str, &str)> = case
            .expected_final
            .delivered
            .iter()
            .map(|d| match d {
                Delivered::Commit { text } => ("commit", text.as_str()),
                Delivered::Pass { text } => ("pass", text.as_str()),
                Delivered::PassControl { control } => ("pass_control", control.as_str()),
            })
            .collect();
        assert_eq!(
            rebuilt, delivered,
            "delivered order mismatch in {}",
            case.id
        );
        // The end preedit is the last step's composition.
        let last = steps.last().unwrap();
        assert_eq!(
            last.composition, case.expected_final.preedit,
            "preedit in {}",
            case.id
        );
    }
    // Only cases whose per-key state depends on unspecified M2 structure may
    // leave steps null; name them explicitly so a newly-deferred row is visible.
    let deferred: Vec<&str> = doc
        .cases
        .iter()
        .filter(|c| c.expected_steps.is_none())
        .map(|c| c.id.as_str())
        .collect();
    let expected_deferred = ["telex_nguyeenx", "telex_chuyeenr", "telex_dd_strict_raw"];
    for id in &deferred {
        assert!(
            expected_deferred.contains(id),
            "{id} unexpectedly defers intermediates"
        );
    }
    for id in expected_deferred {
        assert!(
            deferred.contains(&id),
            "{id} should defer intermediates but has steps"
        );
    }
    assert_eq!(authored + deferred.len(), doc.cases.len());
}

#[test]
fn english_mode_passes_every_event_without_preedit_or_commit() {
    let doc = load();
    let mut english = 0;
    for case in &doc.cases {
        if case.mode != "English" {
            continue;
        }
        assert_eq!(case.input_method, "none");
        english += 1;
        assert_eq!(case.expected_final.preedit, "");
        assert!(
            case.expected_final
                .delivered
                .iter()
                .all(|d| matches!(d, Delivered::Pass { .. }))
        );
        let literal: String = case
            .expected_final
            .delivered
            .iter()
            .map(|d| match d {
                Delivered::Pass { text } => text.as_str(),
                Delivered::Commit { .. } | Delivered::PassControl { .. } => unreachable!(),
            })
            .collect();
        let joined_events: String = case
            .events
            .iter()
            .map(|e| match e {
                Event::Text { text } => text.clone(),
                Event::Control { .. } => panic!("English case {} has a control", case.id),
            })
            .collect();
        assert_eq!(literal, joined_events, "{}", case.id);
        let steps = case.expected_steps.as_ref().expect("English is authored");
        assert!(steps.iter().all(|s| !s.consumed && s.commit.is_none()));
    }
    assert_eq!(english, 4);
}

#[test]
fn mua_space_boundary_commits_then_passes_the_space() {
    let doc = load();
    let case = doc
        .cases
        .iter()
        .find(|c| c.id == "telex_mua_space_boundary")
        .expect("boundary case present");
    let steps = case.expected_steps.as_ref().expect("boundary is authored");
    assert_eq!(steps[0].composition, "m");
    assert_eq!(steps[1].composition, "mu");
    assert_eq!(steps[2].composition, "mua");
    assert_eq!(steps[3].composition, "");
    assert_eq!(steps[3].commit.as_deref(), Some("mua"));
    assert!(!steps[3].consumed);
    assert_eq!(steps[4].composition, "s");
    assert_eq!(case.expected_final.preedit, "s");
    assert_eq!(case.expected_final.delivered.len(), 2, "commit then pass");
    assert!(matches!(
        &case.expected_final.delivered[0],
        Delivered::Commit { text } if text == "mua"
    ));
    assert!(matches!(
        &case.expected_final.delivered[1],
        Delivered::Pass { text } if text == " "
    ));
}

#[test]
fn spec_baseline_is_anchored_by_method_raw_input_and_exact_final() {
    let doc = load();
    // (mode, input_method, raw input, expected app-visible final).
    // Anchoring by full input, not a bag of output tokens, so a wrong mapping
    // to the same glyph is impossible to hide.
    let expected: &[(&str, &str, &str, &str)] = &[
        ("Vietnamese", "telex", "tieengs", "tiếng"),
        ("Vietnamese", "telex", "tieesng", "tiếng"),
        ("Vietnamese", "telex", "vieetj", "việt"),
        ("Vietnamese", "telex", "truowngf", "trường"),
        ("Vietnamese", "telex", "truwowngf", "trường"),
        ("Vietnamese", "telex", "nguyeenx", "nguyễn"),
        ("Vietnamese", "telex", "chuyeenr", "chuyển"),
        ("Vietnamese", "telex", "nghieeng", "nghiêng"),
        ("Vietnamese", "telex", "quas", "quá"),
        ("Vietnamese", "telex", "gias", "giá"),
        ("Vietnamese", "telex", "gif", "gì"),
        ("Vietnamese", "telex", "quys", "quý"),
        ("Vietnamese", "telex", "muas", "múa"),
        ("Vietnamese", "telex", "TIEENGS", "TIẾNG"),
        ("Vietnamese", "telex", "DDaaj", "Đậ"),
        ("Vietnamese", "telex", "asf", "à"),
        ("Vietnamese", "telex", "ass", "as"),
        ("Vietnamese", "telex", "aaa", "aa"),
        ("Vietnamese", "telex", "asz", "a"),
        ("Vietnamese", "telex", "zz", "zz"),
        ("Vietnamese", "vni", "tie6ng1", "tiếng"),
        ("Vietnamese", "vni", "truong72", "trường"),
        ("Vietnamese", "vni", "d9a8ng5", "đặng"),
        ("Vietnamese", "vni", "a11", "a1"),
        ("Vietnamese", "vni", "a10", "a"),
        ("English", "none", "npm install", "npm install"),
        ("English", "none", "https://ponta.dev", "https://ponta.dev"),
        ("English", "none", "user@example.com", "user@example.com"),
        ("English", "none", "127.0.0.1", "127.0.0.1"),
    ];
    for &(mode, method, raw, expected_text) in expected {
        let case = doc
            .cases
            .iter()
            .find(|c| c.mode == mode && c.input_method == method && raw_input(c) == raw)
            .unwrap_or_else(|| panic!("no case for {mode}/{method}/{raw:?}"));
        let mut app = String::new();
        for d in &case.expected_final.delivered {
            match d {
                Delivered::Commit { text } | Delivered::Pass { text } => app.push_str(text),
                // A forwarded control is not appended text; the raw-input
                // lookup below already excludes rows that contain controls.
                Delivered::PassControl { .. } => {}
            }
        }
        // App-visible = preedit still shown + already delivered output.
        let visible = format!("{}{}", app, case.expected_final.preedit);
        assert_eq!(visible, expected_text, "{mode}/{method}/{raw:?}");
    }
}

/// True iff `case` is the strict bare-onset regression vector: validated
/// strictly, raw `D` `D`, then an explicit synthetic `Commit`.
fn is_strict_dd_commit(case: &Case) -> bool {
    let mut events = case.events.iter();
    let mut raw = String::new();
    let mut saw_commit = false;
    for event in events.by_ref() {
        match event {
            Event::Text { text } if !saw_commit => raw.push_str(text),
            Event::Control {
                control,
                external: false,
            } if !saw_commit && control == "commit" => {
                saw_commit = true;
                break;
            }
            _ => return false,
        }
    }
    saw_commit
        && events.next().is_none()
        && raw == "DD"
        && case.mode == "Vietnamese"
        && case.input_method == "telex"
        && case.options.validation == "StrictStructure"
}

#[test]
fn strict_bare_onset_resolves_at_explicit_commit() {
    // ORTHOGRAPHY: StrictStructure resolves a composition only when it is
    // CompleteValid; otherwise it commits the exact retained raw input. A bare
    // `DD` onset is never a complete Vietnamese syllable, so the `Commit` must
    // deliver exactly `DD` and leave no preedit. This assertion fails against
    // the superseded `DDaaj` row, which asserted the undecided raw preedit.
    let doc = load();
    let case = doc
        .cases
        .iter()
        .find(|c| is_strict_dd_commit(c))
        .expect("strict D, D, Commit regression vector present");
    assert_eq!(
        case.expected_final.preedit, "",
        "strict bare onset must not remain in preedit after Commit"
    );
    assert_eq!(
        case.expected_final.delivered.len(),
        1,
        "strict bare onset commits exactly once"
    );
    assert!(matches!(
        &case.expected_final.delivered[0],
        Delivered::Commit { text } if text == "DD"
    ));
    // No stale raw `DDaaj` expectation may survive in any strict case.
    for c in &doc.cases {
        if c.options.validation == "StrictStructure" {
            assert_ne!(c.expected_final.preedit, "DDaaj", "{}", c.id);
        }
    }
}

/// The authored empty-composition Backspace vectors, split by whether a real
/// adapter has an original event to forward.
fn empty_backspace_deliveries(doc: &Contract) -> (Vec<&str>, Vec<&str>) {
    let mut physical = Vec::new();
    let mut synthetic = Vec::new();
    for case in &doc.cases {
        let Some(steps) = &case.expected_steps else {
            continue;
        };
        let is_single_backspace = matches!(
            case.events.as_slice(),
            [Event::Control { control, .. }] if control == "backspace"
        );
        let is_empty_single = steps.len() == 1 && steps[0].composition.is_empty();
        if !is_single_backspace || !is_empty_single {
            continue;
        }
        let tokens: Vec<&str> = case
            .expected_final
            .delivered
            .iter()
            .map(|d| match d {
                Delivered::Commit { .. } => "commit",
                Delivered::Pass { .. } => "pass",
                Delivered::PassControl { .. } => "pass_control",
            })
            .collect();
        match &case.events[0] {
            Event::Control { external: true, .. } => physical.push(case.id.as_str()),
            Event::Control {
                external: false, ..
            } => synthetic.push(case.id.as_str()),
            Event::Text { .. } => unreachable!(),
        }
        match &case.events[0] {
            Event::Control { external: true, .. } => {
                assert_eq!(tokens, ["pass_control"], "{}", case.id)
            }
            Event::Control {
                external: false, ..
            } => assert!(tokens.is_empty(), "{}", case.id),
            Event::Text { .. } => unreachable!(),
        }
    }
    (physical, synthetic)
}

#[test]
fn physical_backspace_on_empty_passes_once() {
    // ENGINE_SPEC: on an empty composition the original external Backspace is
    // forwarded through unchanged, exactly once.
    let doc = load();
    let (physical, _) = empty_backspace_deliveries(&doc);
    assert_eq!(physical.len(), 1, "expected one physical empty Backspace");
    let case = doc
        .cases
        .iter()
        .find(|c| c.id == physical[0])
        .expect("physical Backspace case present");
    let steps = case.expected_steps.as_ref().expect("steps authored");
    assert_eq!(steps[0].revision, 1);
    assert_eq!(steps[0].commit, None);
    assert!(!steps[0].consumed, "pass-through is not consumed");
    assert_eq!(case.expected_final.preedit, "");
    assert!(matches!(
        &case.expected_final.delivered[0],
        Delivered::PassControl { control } if control == "backspace"
    ));
}

#[test]
fn synthetic_backspace_on_empty_has_no_original_to_forward() {
    // ENGINE_SPEC: a synthetic logical event has no external original, so a
    // pass-through disposition means unhandled, not a re-synthesized key.
    let doc = load();
    let (_, synthetic) = empty_backspace_deliveries(&doc);
    assert_eq!(synthetic.len(), 1, "expected one synthetic empty Backspace");
    let case = doc
        .cases
        .iter()
        .find(|c| c.id == synthetic[0])
        .expect("synthetic Backspace case present");
    let steps = case.expected_steps.as_ref().expect("steps authored");
    assert_eq!(steps[0].revision, 1);
    assert_eq!(steps[0].commit, None);
    assert!(!steps[0].consumed);
    assert_eq!(case.expected_final.preedit, "");
    assert!(
        case.expected_final.delivered.is_empty(),
        "synthetic control must not be forwarded as a concrete delivery"
    );
}

/// Reconstruct the raw keystroke text of a case from its `Text` events.
fn raw_input(case: &Case) -> String {
    let mut s = String::new();
    for e in &case.events {
        match e {
            Event::Text { text } => s.push_str(text),
            Event::Control { .. } => return String::new(),
        }
    }
    s
}
