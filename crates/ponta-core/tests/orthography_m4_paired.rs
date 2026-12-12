//! Product-level contrasts. Expected outcomes are authored from the written
//! rules and the frozen positive examples, not from candidate membership.
#![forbid(unsafe_code)]

use ponta_core::orthography::{
    SyllableStatus::{CompleteValid, Invalid, PrefixPossible},
    TonePolicy::{self, A, B},
    ValidationPolicy::{self, FreeMarking, StrictStructure},
    analyze,
};
use ponta_core::{Decision, Engine, Event, InputMethod, Options};
use unicode_segmentation::UnicodeSegmentation;

const MODES: [ValidationPolicy; 2] = [StrictStructure, FreeMarking];

fn complete(spelling: &str, hosts: [usize; 2]) {
    let analysis = analyze(spelling);
    assert_eq!(analysis.status(), CompleteValid, "{spelling}");
    for (policy, host) in [A, B].into_iter().zip(hosts) {
        assert_eq!(
            analysis.tone_target(policy, StrictStructure),
            Some(host),
            "{spelling}"
        );
    }
}

fn invalid(spelling: &str) {
    let analysis = analyze(spelling);
    assert_eq!(analysis.status(), Invalid, "{spelling}");
    assert_eq!(analysis.structure(), None, "{spelling}");
    for policy in [A, B] {
        assert_eq!(
            analysis.tone_target(policy, StrictStructure),
            None,
            "{spelling}"
        );
    }
}

fn feed(raw: &str, method: InputMethod, mode: ValidationPolicy, policy: TonePolicy) -> Engine {
    let mut engine = Engine::new(Options {
        input_method: method,
        validation: mode,
        tone_policy: policy,
        ..Options::default()
    });
    for (offset, glyph) in raw.grapheme_indices(true) {
        let before = engine.snapshot();
        let step = engine.handle(Event::Text(glyph)).unwrap();
        let after = engine.snapshot();
        assert_eq!(step.decision, Decision::Consumed, "{raw:?}, {method:?}");
        assert_eq!(step.committed, None, "{raw:?}, {method:?}");
        assert_eq!(step.previous_revision, before.revision, "{raw:?}");
        assert_eq!(step.previous_composition, before.composition, "{raw:?}");
        assert_eq!(step.revision, before.revision + 1, "{raw:?}");
        assert_eq!(step.revision, after.revision, "{raw:?}");
        assert_eq!(step.composition, after.composition, "{raw:?}");
        assert_eq!(after.raw, raw[..offset + glyph.len()], "{raw:?}");
    }
    engine
}

fn resolution(mut engine: Engine, event: Event<'_>, text: &str, decision: Decision) {
    let before = engine.snapshot();
    let step = engine.handle(event).unwrap();
    assert_eq!(step.decision, decision, "{before:?}");
    assert_eq!(step.committed.as_deref(), Some(text), "{before:?}");
    assert_eq!(step.previous_revision, before.revision, "{before:?}");
    assert_eq!(step.previous_composition, before.composition, "{before:?}");
    assert_eq!(step.revision, before.revision + 1, "{before:?}");
    assert!(step.composition.is_empty(), "{before:?}");
    let after = engine.snapshot();
    assert_eq!(after.revision, step.revision, "{before:?}");
    assert!(
        after.raw.is_empty() && after.composition.is_empty(),
        "{before:?}"
    );
    assert_eq!(
        engine.handle(Event::Commit).unwrap().committed,
        None,
        "{before:?}"
    );
}

fn typed(
    raw: &str,
    method: InputMethod,
    mode: ValidationPolicy,
    policy: TonePolicy,
    display: &str,
    commit: &str,
) {
    let fresh = || {
        let engine = feed(raw, method, mode, policy);
        assert_eq!(
            engine.snapshot().composition,
            display,
            "{raw:?}, {method:?}, {mode:?}, {policy:?}"
        );
        engine
    };
    resolution(fresh(), Event::RestoreRaw, raw, Decision::Consumed);
    resolution(fresh(), Event::Commit, commit, Decision::Consumed);
    resolution(fresh(), Event::Text(" "), commit, Decision::PassThrough);
}

#[test]
fn f1_single_horn_coda_licensing_and_raw_resolution() {
    // D-029/U-HORN: lexical attestation is irrelevant. Match the legal
    // checked tone across negative/positive pairs, not just no-tone bưp.
    complete("ừm", [0, 0]);
    for text in [
        "hừm", "bư", "bưm", "bưn", "bưng", "bưi", "bưu", "bứt", "bực", "búp",
    ] {
        complete(text, [1, 1]);
    }
    complete("cướp", [2, 2]);
    for text in [
        "bưp",
        "bứp",
        "bựp",
        "bu\u{031b}\u{0301}p",
        "bu\u{031b}\u{0323}p",
    ] {
        invalid(text);
    }
    for text in ["bup", "bưt", "bưc", "cươp"] {
        assert_eq!(analyze(text).status(), PrefixPossible, "{text}");
    }

    for (method, horn, acute, dot, pair, acute_up) in [
        (InputMethod::Telex, "buw", 's', 'j', "cuowps", "bups"),
        (InputMethod::Vni, "bu7", '1', '5', "cuo7p1", "bup1"),
    ] {
        for policy in [A, B] {
            for mode in MODES {
                for (raw, display) in [
                    (horn.to_owned(), "bư"),
                    (format!("{horn}m"), "bưm"),
                    (format!("{horn}n"), "bưn"),
                    (format!("{horn}ng"), "bưng"),
                    (format!("{horn}i"), "bưi"),
                    (format!("{horn}u"), "bưu"),
                    (format!("{horn}{acute}t"), "bứt"),
                    (format!("{horn}{dot}c"), "bực"),
                    (pair.to_owned(), "cướp"),
                    (acute_up.to_owned(), "búp"),
                    ("bup".to_owned(), "bup"),
                    ("hu\u{031b}\u{0300}m".to_owned(), "hừm"),
                ] {
                    typed(&raw, method, mode, policy, display, display);
                }
                for (raw, display) in [
                    (format!("{horn}p"), "bưp"),
                    (format!("{horn}{acute}p"), "bứp"),
                    (format!("{horn}{dot}p"), "bựp"),
                    ("bu\u{031b}\u{0301}p".to_owned(), "bứp"),
                    ("bu\u{031b}\u{0323}p".to_owned(), "bựp"),
                ] {
                    let commit = if mode == StrictStructure {
                        &raw
                    } else {
                        display
                    };
                    typed(&raw, method, mode, policy, display, commit);
                }
            }
        }
    }
}

#[test]
fn f2_open_diphthongs_do_not_take_the_closed_rime_coda() {
    // Keep onset, intended tone, and consonant coda fixed: for the closed
    // spelling the rime is iê/uô/ươ, not the open ia/ua/ưa. Use an ordinary
    // n coda so rejection cannot be explained by a missing checked tone.
    for (open, blocked, closed) in [
        ("mía", "mían", "miến"),
        ("múa", "múan", "muốn"),
        ("mứa", "mứan", "mướn"),
    ] {
        complete(open, [1, 1]);
        invalid(blocked);
        complete(closed, [2, 2]);
    }
    for (method, open_keys, closed_keys) in [
        (
            InputMethod::Telex,
            ["mias", "muas", "muwas"],
            ["mieens", "muoons", "muowns"],
        ),
        (
            InputMethod::Vni,
            ["mia1", "mua1", "mu7a1"],
            ["mie6n1", "muo6n1", "muo7n1"],
        ),
    ] {
        for ((raw, display), (closed_raw, closed)) in open_keys
            .into_iter()
            .zip(["mía", "múa", "mứa"])
            .zip(closed_keys.into_iter().zip(["miến", "muốn", "mướn"]))
        {
            for policy in [A, B] {
                for mode in MODES {
                    typed(raw, method, mode, policy, display, display);
                    typed(closed_raw, method, mode, policy, closed, closed);
                    let blocked_raw = format!("{raw}n");
                    let blocked_display = format!("{display}n");
                    let commit = if mode == StrictStructure {
                        &blocked_raw
                    } else {
                        &blocked_display
                    };
                    typed(&blocked_raw, method, mode, policy, &blocked_display, commit);
                }
            }
        }
    }
}

#[test]
fn checked_coda_tone_is_tested_with_the_same_skeleton() {
    // A tone-free skeleton and all three other marks are incomplete but
    // recoverable; each rime becomes complete with acute or dot below.
    for (acute, dot, other) in [
        ("báp", "bạp", ["bap", "bàp", "bảp", "bãp"]),
        ("bát", "bạt", ["bat", "bàt", "bảt", "bãt"]),
        ("bác", "bạc", ["bac", "bàc", "bảc", "bãc"]),
        ("bách", "bạch", ["bach", "bàch", "bảch", "bãch"]),
    ] {
        complete(acute, [1, 1]);
        complete(dot, [1, 1]);
        for spelling in other {
            let analysis = analyze(spelling);
            assert_eq!(analysis.status(), PrefixPossible, "{spelling}");
            for policy in [A, B] {
                assert_eq!(
                    analysis.tone_target(policy, StrictStructure),
                    Some(1),
                    "{spelling}"
                );
            }
        }
    }
}

#[test]
fn front_vowel_and_medial_constraints_have_paired_controls() {
    // README frozen allomorphs. Change only the relevant onset spelling.
    for (good, hosts, bad) in [
        ("ca", [1, 1], "ka"),
        ("kê", [1, 1], "cê"),
        ("ga", [1, 1], "gha"),
        ("ghê", [2, 2], "gê"),
        ("nga", [2, 2], "ngha"),
        ("nghê", [3, 3], "ngê"),
        ("hoa", [1, 2], "coa"),
        ("khoe", [2, 3], "goe"),
        ("hoa", [1, 2], "koa"),
    ] {
        complete(good, hosts);
        invalid(bad);
    }
}

#[test]
fn gi_and_qu_glide_boundaries_are_structural() {
    complete("gì", [1, 1]);
    complete("già", [2, 2]);
    complete("giếng", [2, 2]);
    assert_eq!(analyze("gì").structure().unwrap().onset, 0..1);
    assert_eq!(analyze("già").structure().unwrap().onset, 0..2);
    assert_eq!(analyze("giếng").structure().unwrap().onset, 0..2);
    invalid("gii");
    assert_eq!(analyze("qu").status(), PrefixPossible);
    for policy in [A, B] {
        for mode in MODES {
            assert_eq!(analyze("qu").tone_target(policy, mode), None);
        }
    }
    complete("quí", [2, 2]);
    invalid("quía");
    invalid("quíu");
    invalid("quiếng");
    invalid("quiếu");
    complete("quyên", [3, 3]);
    complete("quýt", [2, 2]);
    assert_eq!(analyze("quýt").structure().unwrap().medial, Some(1));
    invalid("hýt"); // A consonant coda after sole y is licensed only after qu.
}

#[test]
fn onglide_policies_converge_only_on_licensed_closure() {
    for (open, a, b, closed, shared) in [
        ("hoa", 1, 2, "hoàn", 2),
        ("khoe", 2, 3, "khoẻn", 3),
        ("uy", 0, 1, "uỳnh", 1),
    ] {
        complete(open, [a, b]);
        complete(closed, [shared, shared]);
    }
    complete("quy", [2, 2]);
    for (method, open, closed) in [
        (InputMethod::Telex, "hoaf", "hoafn"),
        (InputMethod::Vni, "hoa2", "hoa2n"),
    ] {
        for (policy, display) in [(A, "hòa"), (B, "hoà")] {
            for mode in MODES {
                typed(open, method, mode, policy, display, display);
                typed(closed, method, mode, policy, "hoàn", "hoàn");
            }
        }
    }
}

#[test]
fn unsupported_shape_and_coda_boundaries_do_not_guess_a_repair() {
    // These positives are frozen examples. Same-skeleton checked boundaries
    // exercise the written tone restriction, not the full coda inventories.
    for (complete_form, prefix, host) in [
        ("hoắt", "hoăt", 2),
        ("tuất", "tuât", 2),
        ("tuếch", "tuêch", 2),
        ("tuyết", "tuyêt", 3),
    ] {
        complete(complete_form, [host, host]);
        assert_eq!(analyze(prefix).status(), PrefixPossible, "{prefix}");
    }
    // Vary the coda or onset while retaining the written rime, and use a
    // licensed checked tone where necessary. These are local contrasts, not
    // closed inventories. The finite uyê coda list is still undetermined.
    for (good, hosts, bad) in [
        ("hoắt", [2, 2], "hoắcht"),
        ("ngoắt", [3, 3], "gioắt"),
        ("khoeo", [3, 3], "khoeon"),
        ("tuất", [2, 2], "tuấch"),
        ("huênh", [2, 2], "huêm"),
        ("uyên", [2, 2], "uyênm"),
        ("buýt", [2, 2], "buýn"),
        ("yên", [1, 1], "byên"),
    ] {
        complete(good, hosts);
        invalid(bad);
    }
    complete("tiếng", [2, 2]);
    invalid("tưếng"); // An existing horn cannot be changed to supply iê.
    complete("khuya", [3, 3]);
    complete("khuyu", [3, 3]);
    invalid("khyu"); // Missing written medial; no claim about other onsets.
    complete("boong", [2, 2]);
    complete("xoong", [2, 2]);
    invalid("boongn"); // A second trailing coda, not a loan-onset policy.
    assert!(analyze(&"a".repeat(257)).structure().is_none());
    invalid(&"a".repeat(257));
}

#[test]
fn free_fallback_requires_one_eligible_vowel() {
    for (method, single, multiple) in [
        (InputMethod::Telex, "baks", "baoks"),
        (InputMethod::Vni, "bak1", "baok1"),
    ] {
        invalid("bak");
        invalid("baok");
        for policy in [A, B] {
            assert_eq!(analyze("bak").tone_target(policy, FreeMarking), Some(1));
            assert_eq!(analyze("baok").tone_target(policy, FreeMarking), None);
            typed(single, method, FreeMarking, policy, "bák", "bák");
            typed(single, method, StrictStructure, policy, single, single);
            for mode in MODES {
                typed(multiple, method, mode, policy, multiple, multiple);
            }
        }
    }
}
