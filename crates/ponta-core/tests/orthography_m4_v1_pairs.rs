//! Product-level paired tests for established V1 restrictions outside the
//! existing F1/F2 pairs: the supported `quơ`/`quốc` anchors, a checked coda
//! after the reserved `qu` glide, and the front-vowel `c/k`, `g/gh`, `ng/ngh`
//! allomorphs at `i`/`y`.
//!
//! Expected values are authored from `docs/ORTHOGRAPHY.md` (tone placement,
//! checked finals, `qu` medial reporting), `docs/DECISIONS.md` D-029 and the
//! frozen corpus scope in `tests/fixtures/corpus/README.md`. They are not
//! derived from `analyze` output, corpus membership or parser internals.
//!
//! The checked-medial contrasts reference the independently enumerated
//! V1-OA, V1-OA-SHORT, V1-UA and V1-UY cells in the finite profile. Other
//! tentative scope boundaries are not inferred from parser observations.
#![forbid(unsafe_code)]

use ponta_core::orthography::{
    SyllableStatus::{CompleteValid, Invalid, PrefixPossible},
    TonePolicy::{self, A, B},
    ValidationPolicy::{self, FreeMarking, StrictStructure},
    analyze,
};
use ponta_core::unicode::Normalization;
use ponta_core::{Decision, Engine, Event, InputMethod, Options};
use unicode_normalization::UnicodeNormalization;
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

fn prefix(spelling: &str, host: usize) {
    let analysis = analyze(spelling);
    assert_eq!(analysis.status(), PrefixPossible, "{spelling}");
    for policy in [A, B] {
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

fn checked_step(engine: &mut Engine, event: Event<'_>, raw: &str, display: &str) {
    let before = engine.snapshot();
    let step = engine.handle(event).unwrap();
    let after = engine.snapshot();
    assert_eq!(step.decision, Decision::Consumed, "{raw:?}");
    assert_eq!(step.committed, None, "{raw:?}");
    assert_eq!(step.previous_revision, before.revision);
    assert_eq!(step.previous_composition, before.composition);
    assert_eq!(step.revision, before.revision + 1);
    assert_eq!(step.revision, after.revision);
    assert_eq!(step.composition, display, "{raw:?}");
    assert_eq!(step.composition, after.composition);
    assert_eq!(after.raw, raw);
}

#[test]
fn checked_medial_shape_commands_follow_ascii_key_order() {
    for (method, raw, prefixes, spelling) in [
        (
            InputMethod::Telex,
            "hoawps",
            ["h", "ho", "hoa", "hoă", "hoăp", "hoắp"],
            "hoắp",
        ),
        (
            InputMethod::Telex,
            "hoawsp",
            ["h", "ho", "hoa", "hoă", "hoắ", "hoắp"],
            "hoắp",
        ),
        (
            InputMethod::Vni,
            "hoa8p1",
            ["h", "ho", "hoa", "hoă", "hoăp", "hoắp"],
            "hoắp",
        ),
        (
            InputMethod::Vni,
            "hoa81p",
            ["h", "ho", "hoa", "hoă", "hoắ", "hoắp"],
            "hoắp",
        ),
        (
            InputMethod::Telex,
            "huaacs",
            ["h", "hu", "hua", "huâ", "huâc", "huấc"],
            "huấc",
        ),
        (
            InputMethod::Telex,
            "huaasc",
            ["h", "hu", "hua", "huâ", "huấ", "huấc"],
            "huấc",
        ),
        (
            InputMethod::Vni,
            "hua6c1",
            ["h", "hu", "hua", "huâ", "huâc", "huấc"],
            "huấc",
        ),
        (
            InputMethod::Vni,
            "hua61c",
            ["h", "hu", "hua", "huâ", "huấ", "huấc"],
            "huấc",
        ),
    ] {
        for policy in [A, B] {
            for mode in MODES {
                let fresh = || {
                    let mut engine = feed("", method, mode, policy);
                    for (i, expected) in prefixes.into_iter().enumerate() {
                        checked_step(
                            &mut engine,
                            Event::Text(&raw[i..i + 1]),
                            &raw[..i + 1],
                            expected,
                        );
                    }
                    engine
                };
                resolution(fresh(), Event::Commit, spelling, Decision::Consumed);
                resolution(fresh(), Event::Text(" "), spelling, Decision::PassThrough);
                resolution(fresh(), Event::RestoreRaw, raw, Decision::Consumed);
            }
        }
    }
}

#[test]
fn p_compatibility_uses_ordinary_rows_and_only_the_named_medial_exception() {
    for (spelling, hosts, telex, vni) in [
        ("pin", [1, 1], "pin", "pin"),
        ("pa", [1, 1], "pa", "pa"),
        ("păng", [1, 1], "pawng", "pa8ng"),
        ("pê", [1, 1], "pee", "pe6"),
        ("píp", [1, 1], "pips", "pip1"),
        ("poa", [1, 2], "poa", "poa"),
    ] {
        complete(spelling, hosts);
        for (method, raw) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)] {
            for policy in [A, B] {
                for mode in MODES {
                    typed(raw, method, mode, policy, spelling, spelling);
                }
            }
        }
    }
    prefix("pip", 1);
    invalid("pứp");
    for spelling in ["poan", "puê", "pếc"] {
        assert_ne!(analyze(spelling).status(), CompleteValid, "{spelling}");
    }
}

#[test]
fn oo_grouped_codas_and_telex_escape_preserve_exact_input() {
    for (spelling, host, vni) in [
        ("boong", 2, "boong"),
        ("xoong", 2, "xoong"),
        ("soóc", 2, "sooc1"),
        ("moóc", 2, "mooc1"),
        ("moọc", 2, "mooc5"),
        ("gioòng", 3, "gioong2"),
        ("poóc", 2, "pooc1"),
    ] {
        complete(spelling, [host; 2]);
        for mode in MODES {
            for policy in [A, B] {
                typed(vni, InputMethod::Vni, mode, policy, spelling, spelling);
                let nfd: String = spelling.nfd().collect();
                // Import the marked second glyph, not a bare double-o Telex command.
                if nfd != spelling {
                    typed(&nfd, InputMethod::Telex, mode, policy, spelling, spelling);
                }
            }
        }
    }
    for spelling in ["oong", "oóc", "quoong", "moon"] {
        assert_ne!(analyze(spelling).status(), CompleteValid, "{spelling}");
    }
    invalid("koong");
    for spelling in ["mooc", "moòc", "moỏc", "moõc"] {
        prefix(spelling, 2);
    }
    for mode in MODES {
        let method = InputMethod::Telex;
        typed("xoong", method, mode, B, "xông", "xông");
        typed("xooong", method, mode, B, "xoong", "xoong");
        let commit = if mode == StrictStructure {
            "xooongs"
        } else {
            "xoongs"
        };
        typed("xooongs", method, mode, B, "xoongs", commit);
    }
}

#[test]
fn reserved_qu_eu_keeps_host_and_explicit_tones_across_unicode_and_methods() {
    for (spelling, telex, vni) in [
        ("quêu", "queeu", "que6u"),
        ("quếu", "queeus", "que6u1"),
        ("quều", "queeuf", "que6u2"),
        ("quểu", "queeur", "que6u3"),
        ("quễu", "queeux", "que6u4"),
        ("quệu", "queeuj", "que6u5"),
    ] {
        for (spelling, telex, vni) in [
            (spelling.to_owned(), telex.to_owned(), vni.to_owned()),
            (
                spelling.to_uppercase(),
                telex.to_uppercase(),
                vni.to_uppercase(),
            ),
        ] {
            let nfd: String = spelling.nfd().collect();
            for text in [&spelling, &nfd] {
                complete(text, [2; 2]);
                let analysis = analyze(text);
                let segments = analysis.structure().unwrap();
                assert_eq!(segments.onset, 0..1);
                assert_eq!(segments.medial, Some(1));
                assert_eq!(segments.nucleus, 2..4);
                assert_eq!(segments.coda, 4..4);
            }
            for (method, raw) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)] {
                for mode in MODES {
                    for policy in [A, B] {
                        typed(&raw, method, mode, policy, &spelling, &spelling);
                        typed(&nfd, method, mode, policy, &spelling, &spelling);
                        let mut engine = Engine::new(Options {
                            input_method: method,
                            validation: mode,
                            tone_policy: policy,
                            output_normalization: Normalization::Nfd,
                            ..Options::default()
                        });
                        for glyph in raw.graphemes(true) {
                            engine.handle(Event::Text(glyph)).unwrap();
                        }
                        assert_eq!(engine.snapshot().composition, nfd);
                        resolution(engine, Event::Commit, &nfd, Decision::Consumed);
                    }
                }
            }
        }
    }
    invalid("quêun");
    assert_ne!(analyze("quyêu").status(), CompleteValid);
}

#[test]
fn reserved_qu_eu_edits_keep_exact_provenance() {
    for (method, acute, grave, replaced, without_offglide) in [
        (InputMethod::Telex, "queeus", "f", "queeusf", "quees"),
        (InputMethod::Vni, "que6u1", "2", "que6u12", "que61"),
    ] {
        for mode in MODES {
            for policy in [A, B] {
                let mut engine = feed(acute, method, mode, policy);
                assert_eq!(engine.snapshot().composition, "quếu");
                checked_step(&mut engine, Event::Text(grave), replaced, "quều");
                checked_step(&mut engine, Event::Undo, acute, "quếu");
                checked_step(&mut engine, Event::Backspace, without_offglide, "quế");
                resolution(
                    engine,
                    Event::RestoreRaw,
                    without_offglide,
                    Decision::Consumed,
                );
            }
        }
    }
}

#[test]
fn gi_single_i_recovers_a_partial_ch_coda() {
    for spelling in ["gíc", "gịc"] {
        prefix(spelling, 1);
    }
    for spelling in ["gích", "gịch"] {
        complete(spelling, [1; 2]);
    }
    invalid("ngíc");
    invalid("gii");
    for (method, raw) in [(InputMethod::Telex, "gics"), (InputMethod::Vni, "gic1")] {
        for policy in [A, B] {
            typed(raw, method, StrictStructure, policy, "gíc", raw);
            let mut engine = feed(raw, method, StrictStructure, policy);
            checked_step(&mut engine, Event::Text("h"), &format!("{raw}h"), "gích");
            resolution(engine, Event::Commit, "gích", Decision::Consumed);
        }
    }
}

#[test]
fn written_name_and_loan_variants_preserve_explicit_marks() {
    // Independent written anchors: Pác Bó, Pù Luông, Bình Quới, and soong.
    // The finite structural cells allow lawful tones, not lexical matching.
    for (spelling, host, telex, vni) in [
        ("pác", 1, "pacs", "pac1"),
        ("pù", 1, "puf", "pu2"),
        ("quới", 2, "quowsi", "quo71i"),
    ] {
        complete(spelling, [host, host]);
        for (method, raw) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)] {
            for policy in [A, B] {
                for mode in MODES {
                    typed(raw, method, mode, policy, spelling, spelling);
                }
            }
        }
    }
    complete("soong", [2, 2]);
    for (method, raw) in [(InputMethod::Telex, "soòng"), (InputMethod::Vni, "soong2")] {
        for policy in [A, B] {
            for mode in MODES {
                typed(raw, method, mode, policy, "soòng", "soòng");
            }
        }
    }
}

#[test]
fn qu_open_horn_and_checked_supported_anchors_do_not_regress() {
    // ORTHOGRAPHY: tighten the table "without regressing supported forms such
    // as `quốc`, `quơ`, `quyên` and `giếng`". `quyên`/`giếng` are already
    // paired; the two checked/open `qu` anchors here are not.
    complete("quơ", [2, 2]);
    let open = analyze("quơ");
    let structure = open.structure().unwrap();
    assert_eq!(structure.onset, 0..1);
    assert_eq!(structure.medial, Some(1)); // `q` + reserved `u` glide.
    assert_eq!(structure.nucleus, 2..3);
    assert_eq!(structure.coda, 3..3);

    complete("quốc", [2, 2]);
    let checked = analyze("quốc");
    let structure = checked.structure().unwrap();
    assert_eq!(structure.onset, 0..1);
    assert_eq!(structure.medial, Some(1));
    assert_eq!(structure.nucleus, 2..3);
    assert_eq!(structure.coda, 3..4);

    // `w`/VNI `7` horn the nucleus only; the reserved `u` is a glide outside
    // it, so this is a single horn target, not the `uo` pair.
    for (method, raw) in [(InputMethod::Telex, "quow"), (InputMethod::Vni, "quo7")] {
        for policy in [A, B] {
            for mode in MODES {
                typed(raw, method, mode, policy, "quơ", "quơ");
            }
        }
    }
}

#[test]
fn reserved_qu_glide_takes_a_checked_coda_after_single_i() {
    // Frozen scope: `quít` stands for the reserved `u` with an `i` nucleus
    // and a checked ending. A checked final is complete only with acute or
    // dot below; no tone or another mark is a recoverable prefix.
    complete("quít", [2, 2]);
    complete("quịt", [2, 2]);
    let analysis = analyze("quít");
    let structure = analysis.structure().unwrap();
    assert_eq!(structure.onset, 0..1);
    assert_eq!(structure.medial, Some(1));
    assert_eq!(structure.nucleus, 2..3);
    assert_eq!(structure.coda, 3..4);

    for spelling in ["quit", "quìt", "quỉt", "quĩt"] {
        prefix(spelling, 2);
    }

    for (method, acute, dot) in [
        (InputMethod::Telex, "quits", "quitj"),
        (InputMethod::Vni, "quit1", "quit5"),
    ] {
        for policy in [A, B] {
            for mode in MODES {
                typed(acute, method, mode, policy, "quít", "quít");
                typed(dot, method, mode, policy, "quịt", "quịt");
                // Strict resolves only CompleteValid; an untoned checked
                // skeleton commits its exact raw bytes.
                typed("quit", method, mode, policy, "quit", "quit");
            }
        }
    }
}

#[test]
fn front_vowel_i_and_y_take_the_k_gh_ngh_allomorphs() {
    // Frozen scope: `c` before non-front vowels, `k` before front vowels;
    // `g`/`gh` and `ng`/`ngh` are spelling-conditioned. The existing paired
    // control covers `a`/`ê`; `i` and `y` are the remaining documented front
    // spellings (`ky` is a frozen envelope example).
    for (good, hosts, bad) in [
        ("ki", [1, 1], "ci"),
        ("ky", [1, 1], "cy"),
        ("kí", [1, 1], "cí"),
        ("ký", [1, 1], "cý"),
        ("ghe", [2, 2], "ge"),
        ("nghe", [3, 3], "nge"),
        ("nghi", [3, 3], "ngi"),
        ("nghí", [3, 3], "ngí"),
    ] {
        complete(good, hosts);
        invalid(bad);
    }

    for (method, k_acute, k_y_acute, ngh_acute) in [
        (InputMethod::Telex, "kis", "kys", "nghis"),
        (InputMethod::Vni, "ki1", "ky1", "nghi1"),
    ] {
        for policy in [A, B] {
            for mode in MODES {
                typed(k_acute, method, mode, policy, "kí", "kí");
                typed(k_y_acute, method, mode, policy, "ký", "ký");
                typed(ngh_acute, method, mode, policy, "nghí", "nghí");
            }
        }
    }

    // Strict has no fallback host on the wrong allomorph, so the tone key is
    // literal and the exact raw bytes are retained.
    for (method, raw) in [
        (InputMethod::Telex, "cis"),
        (InputMethod::Vni, "ci1"),
        (InputMethod::Telex, "ngis"),
        (InputMethod::Vni, "ngi1"),
    ] {
        for policy in [A, B] {
            typed(raw, method, StrictStructure, policy, raw, raw);
        }
    }
}

#[test]
fn written_medial_anchors_survive_editorial_scope_limits() {
    // V1-UE and V1-QU: independently attested written anchors, not a
    // license for a forbidden medial onset or an offglide plus extra coda.
    for (spelling, host, telex, vni) in [
        ("tuệ", 2, "tueej", "tue65"),
        ("nhuệ", 3, "nhueej", "nhue65"),
        ("nguệch", 3, "ngueechj", "ngue6ch5"),
        ("quắm", 2, "quawms", "qua8m1"),
        ("quạu", 2, "quauj", "quau5"),
        ("quào", 2, "quaof", "quao2"),
    ] {
        complete(spelling, [host; 2]);
        for (method, raw) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)] {
            for policy in [A, B] {
                for mode in MODES {
                    typed(raw, method, mode, policy, spelling, spelling);
                }
            }
        }
    }
    invalid("cuệ");
    invalid("quạut");
}

#[test]
fn written_loan_anchors_keep_their_hosts_and_raw_input() {
    // V1-OO: VNI can type both o's literally. An imported marked glyph
    // is not a Telex key command, and must survive without retargeting.
    for (spelling, host, nfd, vni) in [
        ("choòng", 3, "choo\u{0300}ng", "choong2"),
        ("goòng", 2, "goo\u{0300}ng", "goong2"),
        ("soóc", 2, "soo\u{0301}c", "sooc1"),
        ("voọc", 2, "voo\u{0323}c", "vooc5"),
    ] {
        complete(spelling, [host; 2]);
        complete(nfd, [host; 2]);
        for policy in [A, B] {
            for mode in MODES {
                typed(nfd, InputMethod::Telex, mode, policy, spelling, spelling);
                typed(vni, InputMethod::Vni, mode, policy, spelling, spelling);
            }
        }
    }
    prefix("vooc", 2);
    prefix("voòc", 2);
    // V1-P: the letter name and the first syllable of pi-a-nô.
    for (spelling, telex, vni) in [("pê", "pee", "pe6"), ("pi", "pi", "pi")] {
        complete(spelling, [1; 2]);
        for (method, raw) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)] {
            for mode in MODES {
                typed(raw, method, mode, B, spelling, spelling);
            }
        }
    }
}

#[test]
fn checked_medial_cells_require_both_a_licensed_coda_and_tone() {
    // Hold the onset, coda and acute mark fixed in each positive/boundary
    // pair, and use a different forbidden allomorph as a negative control.
    // The finite profile licenses the written rimes separately from tone.
    for (acute, dot, grave, wrong_onset) in [
        ("hoáp", "hoạp", "hoàp", "coáp"),
        ("hoắp", "hoặp", "hoằp", "coắp"),
        ("huýp", "huỵp", "huỳp", "cuýp"),
        ("huấc", "huậc", "huầc", "cuấc"),
    ] {
        complete(acute, [2, 2]);
        complete(dot, [2, 2]);
        prefix(grave, 2);
        invalid(wrong_onset);
    }

    for (method, acute, grave) in [(InputMethod::Telex, 's', 'f'), (InputMethod::Vni, '1', '2')] {
        for (head, coda, good, incomplete) in [
            ("hoa", 'p', "hoáp", "hoàp"),
            ("hoa\u{0306}", 'p', "hoắp", "hoằp"),
            ("huy", 'p', "huýp", "huỳp"),
            ("hua\u{0302}", 'c', "huấc", "huầc"),
        ] {
            for policy in [A, B] {
                for mode in MODES {
                    let raw = format!("{head}{coda}{acute}");
                    typed(&raw, method, mode, policy, good, good);
                    let raw = format!("{head}{coda}{grave}");
                    let commit = if mode == StrictStructure {
                        &raw
                    } else {
                        incomplete
                    };
                    typed(&raw, method, mode, policy, incomplete, commit);
                }
            }
        }
    }
}
