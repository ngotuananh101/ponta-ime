use unicode_normalization::UnicodeNormalization;

use ponta_core::orthography::{
    SyllableStatus::{CompleteValid, Invalid, PrefixPossible},
    TonePolicy::{A, B},
    ValidationPolicy::{FreeMarking, StrictStructure},
    analyze,
};

#[test]
fn explicit_shape_completion_does_not_make_unshaped_spelling_complete() {
    for (prefix, host) in [
        ("tie", 2),
        ("tiê", 2),
        ("truong", 3),
        ("trưong", 3),
        ("truơng", 3),
        ("trưo", 3),
        ("trươ", 3),
        ("nguyen", 4),
        ("chuyen", 4),
        ("hoac", 2),
    ] {
        let before = analyze(prefix);
        assert_eq!(before.status(), PrefixPossible, "{prefix}");
        assert_eq!(
            before.tone_target(A, StrictStructure),
            Some(host),
            "{prefix}"
        );
    }
    for text in ["tiếng", "trương", "nguyễn", "chuyển", "hoặc"] {
        assert_eq!(analyze(text).status(), CompleteValid, "{text}");
    }
    assert_eq!(analyze("trưông").status(), Invalid);
}

#[test]
fn rime_licenses_its_own_checked_and_unchecked_finals() {
    for (text, host) in [
        ("bếp", 1),
        ("học", 1),
        ("lượt", 2),
        ("khuếch", 3),
        ("múa", 1),
        ("mía", 1),
        ("mửa", 1),
        ("yêu", 1),
        ("xoong", 2),
        ("quốc", 2),
        ("khuỷu", 3),
        ("khuya", 3),
        ("oăm", 1),
    ] {
        let found = analyze(text);
        assert_eq!(found.status(), CompleteValid, "{text}");
        for policy in [A, B] {
            assert_eq!(
                found.tone_target(policy, StrictStructure),
                Some(host),
                "{text}"
            );
        }
    }
    for text in [
        "hoangn", "hoai-ng", "hoaing", "biang", "hoech", "huêm", "uup", "mưan",
    ] {
        let found = analyze(text);
        assert_eq!(found.status(), Invalid, "{text}");
        assert_eq!(found.tone_target(A, StrictStructure), None, "{text}");
    }
}

#[test]
fn onset_spelling_is_validated_against_the_first_written_vowel() {
    for text in [
        "cá", "kê", "kỳ", "gỗ", "ghế", "gìn", "ngô", "nghỉ", "giếng", "gìa",
    ] {
        assert_eq!(analyze(text).status(), CompleteValid, "{text}");
    }
    for text in [
        "cê", "ka", "gê", "gha", "ngê", "ngha", "qa", "qư", "qú", "quoa", "gii", "coa", "cuy",
        "cuê",
    ] {
        let found = analyze(text);
        assert_eq!(found.status(), Invalid, "{text}");
        assert_eq!(found.tone_target(A, StrictStructure), None, "{text}");
    }
    assert_eq!(analyze("gìa").tone_target(A, StrictStructure), Some(2));
    assert_eq!(analyze("q").status(), PrefixPossible);
}

#[test]
fn written_medials_require_compatible_onsets_and_rimes() {
    for text in [
        "buyn", "muy", "phoa", "vuy", "poan", "goe", "guy", "guê", "guya", "gioa", "gioe", "giuy",
        "gioăn", "quia", "quiu", "quiêng", "quiêu",
    ] {
        let found = analyze(text);
        assert_eq!(found.status(), Invalid, "{text}");
        assert_eq!(found.tone_target(A, StrictStructure), None, "{text}");
        assert_eq!(found.tone_target(B, StrictStructure), None, "{text}");
    }
    for (text, host_a, host_b) in [
        ("boa", 1, 2),
        ("buýt", 2, 2),
        ("phuy", 2, 3),
        ("poa", 1, 2),
        ("voan", 2, 2),
        ("góa", 1, 2),
        ("noãn", 2, 2),
        ("qui", 2, 2),
        ("quyên", 3, 3),
        ("giũa", 2, 2),
    ] {
        let found = analyze(text);
        assert_eq!(found.status(), CompleteValid, "{text}");
        assert_eq!(
            found.tone_target(A, StrictStructure),
            Some(host_a),
            "{text}"
        );
        assert_eq!(
            found.tone_target(B, StrictStructure),
            Some(host_b),
            "{text}"
        );
    }
    // The failed medial reading does not rule out a partially shaped ươ.
    for text in ["buy", "buyt", "guơ"] {
        let found = analyze(text);
        assert_eq!(found.status(), PrefixPossible, "{text}");
        assert_eq!(found.tone_target(A, StrictStructure), Some(2), "{text}");
    }
}

#[test]
fn consonant_coda_after_single_y_requires_qu() {
    for text in ["ynh", "ych", "yt"] {
        let found = analyze(text);
        assert_eq!(found.status(), Invalid, "{text}");
        assert_eq!(found.tone_target(A, StrictStructure), None, "{text}");
    }
    for text in ["y", "yên", "yêu", "quỳnh", "quýt"] {
        assert_eq!(analyze(text).status(), CompleteValid, "{text}");
    }
}

#[test]
fn empty_unit_has_no_syllable_or_target() {
    let found = analyze("");
    assert_eq!(found.status(), Invalid);
    assert!(found.structure().is_none());
    assert_eq!(found.tone_target(A, FreeMarking), None);
    assert_eq!(found.tone_target(A, StrictStructure), None);
}

#[test]
fn medial_is_reported_separately_from_the_nucleus() {
    for (text, onset, medial, nucleus, coda) in [
        ("quá", 0..1, 1, 2..3, 3..3),
        ("quýt", 0..1, 1, 2..3, 3..4),
        ("hòa", 0..1, 1, 2..3, 3..3),
        ("nguyễn", 0..2, 2, 3..5, 5..6),
    ] {
        let found = analyze(text);
        let structure = found.structure().expect(text);
        assert_eq!(structure.onset, onset, "{text}");
        assert_eq!(structure.medial, Some(medial), "{text}");
        assert_eq!(structure.nucleus, nucleus, "{text}");
        assert_eq!(structure.coda, coda, "{text}");
    }
}

#[test]
fn complete_open_spelling_takes_priority_over_future_coda() {
    assert_eq!(analyze("hoa").tone_target(A, StrictStructure), Some(1));
    assert_eq!(analyze("hoan").tone_target(A, StrictStructure), Some(2));
    // A trailing coda may move a host, but a hypothetical shape or coda
    // must not veto an existing complete spelling.
    assert_eq!(analyze("mua").tone_target(A, StrictStructure), Some(1));
    assert_eq!(analyze("tiê").tone_target(A, StrictStructure), Some(2));
    assert_eq!(analyze("tieng").tone_target(A, StrictStructure), Some(2));
}

#[test]
fn competing_structures_can_agree_on_a_provisional_host() {
    // `huo` can acquire ô, ơ, or the pair of horns. `u` is a medial in
    // one reading, but every continuation hosts the tone on EGC 2.
    let provisional = analyze("huo");
    assert_eq!(provisional.status(), PrefixPossible);
    assert!(provisional.structure().is_none());
    for policy in [A, B] {
        assert_eq!(provisional.tone_target(policy, StrictStructure), Some(2));
    }
}

#[test]
fn free_marking_is_not_a_license_to_mark_unsupported_or_ambiguous_input() {
    for text in ["a7", "a🙂", "a🧑‍🚀", "a\u{0304}", "áé", "hóá", "qú", "szou"] {
        let found = analyze(text);
        for policy in [A, B] {
            assert_eq!(found.tone_target(policy, FreeMarking), None, "{text}");
        }
    }
    let found = analyze("DĐâ");
    assert_eq!(found.status(), Invalid);
    assert_eq!(found.tone_target(A, FreeMarking), Some(2));
    assert_eq!(found.tone_target(A, StrictStructure), None);
}

#[test]
fn canonical_variants_and_case_produce_the_same_analysis() {
    for text in [
        "ấ", "hòa", "hoàn", "quýt", "nguyễn", "gìa", "lượt", "trưo", "oăm",
    ] {
        let expected = analyze(text);
        for variant in [
            text.nfd().collect(),
            text.to_uppercase(),
            text.to_uppercase().nfd().collect(),
        ] {
            assert_eq!(analyze(&variant), expected, "{text} → {variant}");
        }
    }
}

#[test]
fn over_bound_owned_unit_cannot_authorize_a_mark() {
    // A decomposed vowel counts as one EGC, not two scalars or three bytes.
    let at_limit = format!("a\u{0300}{}", "z".repeat(255));
    let over_limit = format!("{at_limit}z");
    assert_eq!(analyze(&at_limit).tone_target(A, FreeMarking), Some(0));
    let found = analyze(&over_limit);
    assert_eq!(found.status(), Invalid);
    assert!(found.structure().is_none());
    assert_eq!(found.tone_target(A, FreeMarking), None);
}
