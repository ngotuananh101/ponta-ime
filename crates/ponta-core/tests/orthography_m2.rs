//! M2 orthography integration goldens for `ponta-core`.
//!
//! Every expected value here is hand-authored from `docs/ORTHOGRAPHY.md`,
//! `docs/ENGINE_SPEC.md` and the Vietnamese orthography described there. None is
//! produced by the crate under test; there is no generated fixture and no oracle
//! call. The suite was first run against the M2 API scaffold to check that
//! the goldens failed before the parser was implemented.
//!
//! Only *finalized or unambiguous* segment structure is asserted. Provisional
//! parses (`PrefixPossible`) are checked only for status and tone target, never
//! for concrete onset/nucleus/coda ranges.
//!
//! Reproduce:
//!   cargo test -p ponta-core --test orthography_m2 --locked
//!
//! Synthetic data only: no real typed input, surrounding text or user content.

#![forbid(unsafe_code)]

use std::ops::Range;

use ponta_core::orthography::{SyllableStatus, TonePolicy, ValidationPolicy, analyze};

/// Status of `text` as one owned syllable-sized unit.
fn status(text: &str) -> SyllableStatus {
    analyze(text).status()
}

/// Structural tone target under free marking, as an EGC index.
fn target_free(text: &str, policy: TonePolicy) -> Option<usize> {
    analyze(text).tone_target(policy, ValidationPolicy::FreeMarking)
}

/// Structural tone target under strict structure, as an EGC index.
fn target_strict(text: &str, policy: TonePolicy) -> Option<usize> {
    analyze(text).tone_target(policy, ValidationPolicy::StrictStructure)
}

/// Assert the finalized segment ranges of a complete syllable.
fn assert_segments(
    text: &str,
    onset: Range<usize>,
    medial: Option<usize>,
    nucleus: Range<usize>,
    coda: Range<usize>,
) {
    let analysis = analyze(text);
    let syllable = analysis
        .structure()
        .unwrap_or_else(|| panic!("expected a finalized structure for {text:?}"));
    assert_eq!(syllable.onset, onset, "onset of {text:?}");
    assert_eq!(syllable.medial, medial, "medial of {text:?}");
    assert_eq!(syllable.nucleus, nucleus, "nucleus of {text:?}");
    assert_eq!(syllable.coda, coda, "coda of {text:?}");
}

// ---------------------------------------------------------------------------
// gi / qu: the glide letters are not ordinary nucleus vowels.
// ---------------------------------------------------------------------------

#[test]
fn qu_u_is_a_glide_not_the_tone_host() {
    // `u` after `q` is the glide; the tone lands on the following nucleus.
    // Segment ranges for `qu` are covered in orthography_invariants.rs.
    for text in ["qua", "quy", "quá", "quý", "quan", "quang", "quà"] {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(2),
            "A target of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::B),
            Some(2),
            "B target of {text:?}"
        );
    }

    // Bare `qu` is a prefix and the glide u is never a tone target.
    assert_eq!(status("qu"), SyllableStatus::PrefixPossible);
    assert_eq!(target_free("qu", TonePolicy::A), None);
    assert_eq!(target_strict("qu", TonePolicy::A), None);

    // A checked coda after `qu` is a recoverable prefix from raw, and is
    // complete once an acute or dot-below tone is present.
    assert_eq!(status("quyt"), SyllableStatus::PrefixPossible);
    assert_eq!(target_free("quyt", TonePolicy::A), Some(2));
    // Strict structure permits a tone on a recoverable-prefix candidate,
    // otherwise an explicit acute could never complete `quyt` → `quýt`.
    assert_eq!(target_strict("quyt", TonePolicy::A), Some(2));
    assert_eq!(status("quýt"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("quýt", TonePolicy::A), Some(2));
    assert_eq!(target_free("quýt", TonePolicy::B), Some(2));
}

#[test]
fn gi_i_moves_between_onset_and_nucleus() {
    // `gi` before another vowel: i is onset, the following vowel hosts the tone.
    for text in ["gia", "giá", "già"] {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(2),
            "A target of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::B),
            Some(2),
            "B target of {text:?}"
        );
    }
    // Agreed finalized layout: `gi` is one onset.
    assert_segments("giá", 0..2, None, 2..3, 3..3);

    // No following vowel: `g` is the onset and `i` the nucleus (`gì`).
    assert_eq!(status("gì"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("gì", TonePolicy::A), Some(1));
    assert_eq!(target_free("gì", TonePolicy::B), Some(1));
    assert_eq!(target_strict("gì", TonePolicy::A), Some(1));
    assert_segments("gì", 0..1, None, 1..2, 2..2);
}

// ---------------------------------------------------------------------------
// Tone policy A/B: they differ only for open oa/oe/uy nuclei.
// ---------------------------------------------------------------------------

#[test]
fn open_oa_oe_uy_follow_the_tone_policy() {
    // (input, A target, B target); every input is a complete open syllable.
    let cases: [(&str, usize, usize); 12] = [
        ("hoa", 1, 2),
        ("hoe", 1, 2),
        ("khoe", 2, 3),
        ("thuy", 2, 3),
        ("hòa", 1, 2),
        ("hoà", 1, 2),
        ("hóa", 1, 2),
        ("hoá", 1, 2),
        ("khỏe", 2, 3),
        ("khoẻ", 2, 3),
        ("thủy", 2, 3),
        ("thuỷ", 2, 3),
    ];
    for (text, a, b) in cases {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(a),
            "A target of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::B),
            Some(b),
            "B target of {text:?}"
        );
    }

    // Placement is structural and independent of where a supplied tone mark
    // currently sits (tone migration): a mark on the other vowel does not
    // change the host the policy names, and it does not make the syllable
    // invalid on its own.
    assert_eq!(target_free("hoá", TonePolicy::A), Some(1));
    assert_eq!(target_free("hòa", TonePolicy::B), Some(2));
    assert_eq!(target_free("thuỷ", TonePolicy::A), Some(2));
    assert_eq!(target_free("thủy", TonePolicy::B), Some(3));

    // Strict structure does not change a complete syllable's target.
    assert_eq!(target_strict("hoà", TonePolicy::A), Some(1));
    assert_eq!(target_strict("hoà", TonePolicy::B), Some(2));
}

#[test]
fn closed_nuclei_share_one_structural_target() {
    // With an applicable coda, A and B agree on the same structural host.
    let cases: [(&str, usize); 5] = [
        ("hoan", 2),
        ("hoàn", 2),
        ("toán", 2),
        ("khoét", 3),
        ("hoạch", 2),
    ];
    for (text, expected) in cases {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(expected),
            "A target of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::B),
            Some(expected),
            "B target of {text:?}"
        );
    }

    // The u of `quy` is still a glide here, not the first vowel of `uy`.
    assert_eq!(target_free("quýt", TonePolicy::A), Some(2));
    assert_eq!(target_free("quýt", TonePolicy::B), Some(2));
}

// ---------------------------------------------------------------------------
// Checked codas p/t/c/ch require acute or dot below.
// ---------------------------------------------------------------------------

#[test]
fn checked_codas_require_acute_or_dot_below() {
    // Ngang or another tone on a checked coda is not complete, but a legal
    // explicit tone change can complete it, so it stays a recoverable prefix.
    for text in ["bat", "bap", "bac", "bach", "bàt"] {
        assert_eq!(
            status(text),
            SyllableStatus::PrefixPossible,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(1),
            "A target of {text:?}"
        );
    }
    assert_eq!(target_strict("bat", TonePolicy::A), Some(1));

    // Acute or dot below completes a checked coda.
    for text in ["bát", "bạt", "báp", "bạp", "bác", "bạc", "bách", "bạch"] {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(1),
            "A target of {text:?}"
        );
    }

    // Non-checked codas accept the ngang tone.
    for text in ["ban", "bam", "bang", "banh"] {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(1),
            "A target of {text:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Onset / nucleus / coda legality and prefix-vs-invalid.
// ---------------------------------------------------------------------------

#[test]
fn onset_nucleus_and_coda_legality() {
    // Legal multi-letter onsets with a single-vowel nucleus.
    assert_eq!(status("nghĩ"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("nghĩ", TonePolicy::A), Some(3));
    assert_eq!(status("nghe"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("nghe", TonePolicy::A), Some(3));

    // A bare onset is a recoverable prefix, not invalid, and not a tone host.
    for text in ["n", "ng", "ngh", "tr", "th", "đ"] {
        assert_eq!(
            status(text),
            SyllableStatus::PrefixPossible,
            "status of {text:?}"
        );
        assert_eq!(target_free(text, TonePolicy::A), None, "target of {text:?}");
        assert_eq!(
            target_strict(text, TonePolicy::A),
            None,
            "strict target of {text:?}"
        );
    }

    // Letters that are not Vietnamese onsets and cannot start a syllable.
    for text in ["f", "j"] {
        assert_eq!(status(text), SyllableStatus::Invalid, "status of {text:?}");
        assert_eq!(target_free(text, TonePolicy::A), None, "target of {text:?}");
    }

    // Neither unit has a structural target. Only `ab` has the sole vowel
    // required by the explicitly separate free-marking fallback.
    for (text, free) in [("ae", None), ("ab", Some(0))] {
        assert_eq!(status(text), SyllableStatus::Invalid, "status of {text:?}");
        assert_eq!(
            target_strict(text, TonePolicy::A),
            None,
            "strict target of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            free,
            "free target of {text:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Case and canonical decomposition (NFD) preserve EGC indices.
// ---------------------------------------------------------------------------

#[test]
fn case_and_nfd_keep_egc_indices() {
    assert_eq!(status("BA"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("BA", TonePolicy::A), Some(1));

    assert_eq!(status("HOA"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("HOA", TonePolicy::A), Some(1));
    assert_eq!(target_free("HOA", TonePolicy::B), Some(2));

    assert_eq!(status("HOÀ"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("HOÀ", TonePolicy::A), Some(1));
    assert_eq!(target_free("HOÀ", TonePolicy::B), Some(2));

    assert_eq!(status("QUY"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("QUY", TonePolicy::A), Some(2));
    assert_eq!(target_free("QUY", TonePolicy::B), Some(2));

    assert_eq!(status("QUÝT"), SyllableStatus::CompleteValid);
    assert_eq!(target_free("QUÝT", TonePolicy::A), Some(2));

    // Canonically decomposed spelling: base + combining mark is one EGC, so the
    // target index is identical to the precomposed form.
    let hoa_nfd = "ho\u{0300}a"; // h + o + grave + a
    assert_eq!(status(hoa_nfd), SyllableStatus::CompleteValid);
    assert_eq!(target_free(hoa_nfd, TonePolicy::A), Some(1));
    assert_eq!(target_free(hoa_nfd, TonePolicy::B), Some(2));
    assert_eq!(
        target_free(hoa_nfd, TonePolicy::A),
        target_free("hòa", TonePolicy::A)
    );
    assert_eq!(
        target_free(hoa_nfd, TonePolicy::B),
        target_free("hòa", TonePolicy::B)
    );

    let hoa_upper_nfd = "HO\u{0300}A";
    assert_eq!(status(hoa_upper_nfd), SyllableStatus::CompleteValid);
    assert_eq!(target_free(hoa_upper_nfd, TonePolicy::A), Some(1));
    assert_eq!(target_free(hoa_upper_nfd, TonePolicy::B), Some(2));

    // A canonically ordered multi-mark cluster is still one EGC and is valid.
    let a_circumflex_acute = "a\u{0302}\u{0301}"; // ấ
    assert_eq!(status(a_circumflex_acute), SyllableStatus::CompleteValid);
    assert_eq!(target_free(a_circumflex_acute, TonePolicy::A), Some(0));
}

// ---------------------------------------------------------------------------
// Unsupported EGCs and ambiguous tones are never guessed at.
// ---------------------------------------------------------------------------

#[test]
fn unsupported_egc_is_invalid_and_has_no_host() {
    // No eligible Vietnamese vowel base exists in these units, so they can
    // neither be completed nor host a tone.
    for text in ["😀", "a\u{0301}\u{0302}", "\u{0301}", "bü"] {
        assert_eq!(status(text), SyllableStatus::Invalid, "status of {text:?}");
        assert_eq!(
            target_free(text, TonePolicy::A),
            None,
            "free target of {text:?}"
        );
        assert_eq!(
            target_strict(text, TonePolicy::A),
            None,
            "strict target of {text:?}"
        );
        assert!(analyze(text).structure().is_none(), "structure of {text:?}");
    }

    // An unsupported EGC anywhere makes the whole owned unit invalid, even
    // beside a recognizable vowel.
    for text in ["a😀", "ba😀"] {
        assert_eq!(status(text), SyllableStatus::Invalid, "status of {text:?}");
        assert!(analyze(text).structure().is_none(), "structure of {text:?}");
    }
}

#[test]
fn supplied_tone_on_a_non_canonical_host_is_migratable() {
    // A single supplied tone does not invalidate the syllable merely because
    // it currently sits on the other eligible vowel; the structural target
    // remains the policy's host so a command can migrate it.
    for (text, a) in [("hóa", 1), ("hoá", 1), ("hòa", 1), ("thủy", 2)] {
        assert_eq!(
            status(text),
            SyllableStatus::CompleteValid,
            "status of {text:?}"
        );
        assert_eq!(
            target_free(text, TonePolicy::A),
            Some(a),
            "A target of {text:?}"
        );
    }
    assert_eq!(target_free("hoá", TonePolicy::B), Some(2));
    assert_eq!(target_free("thuỷ", TonePolicy::B), Some(3));

    // Strict structure still resolves a complete syllable, migrating only.
    assert_eq!(target_strict("hoá", TonePolicy::A), Some(1));
    assert_eq!(target_strict("hoá", TonePolicy::B), Some(2));
}

#[test]
fn distinct_multiple_tones_are_not_a_safe_target() {
    // Two different tone sources in one owned unit cannot form a single
    // Vietnamese tone, so any target is ambiguous: fail closed. Never add a
    // second tone to repair it.
    assert_eq!(status("hóà"), SyllableStatus::Invalid);
    assert_eq!(target_free("hóà", TonePolicy::A), None);
    assert_eq!(target_free("hóà", TonePolicy::B), None);
    assert_eq!(target_strict("hóà", TonePolicy::A), None);
    assert!(analyze("hóà").structure().is_none());
}

// ---------------------------------------------------------------------------
// ValidationPolicy: free marking falls back to a sole eligible vowel; strict
// structure does not.
// ---------------------------------------------------------------------------

#[test]
fn free_marking_can_use_a_sole_vowel_where_strict_refuses() {
    // Invalid structure with exactly one eligible vowel: free marking may host
    // a tone on it; strict structure requires complete or recoverable-prefix.
    assert_eq!(status("bna"), SyllableStatus::Invalid);
    assert_eq!(target_free("bna", TonePolicy::A), Some(2));
    assert_eq!(target_strict("bna", TonePolicy::A), None);

    // Two eligible vowels with no rule: free marking refuses to guess.
    assert_eq!(status("bnae"), SyllableStatus::Invalid);
    assert_eq!(target_free("bnae", TonePolicy::A), None);
    assert_eq!(target_strict("bnae", TonePolicy::A), None);

    // Bare `qu` excludes its glide u even from the free-marking fallback.
    assert_eq!(status("qu"), SyllableStatus::PrefixPossible);
    assert_eq!(target_free("qu", TonePolicy::A), None);
    assert_eq!(target_strict("qu", TonePolicy::A), None);
}

// ---------------------------------------------------------------------------
// Finalized segment ranges (only unambiguous structures are asserted).
// ---------------------------------------------------------------------------

#[test]
fn structure_reports_finalized_segments() {
    assert_segments("a", 0..0, None, 0..1, 1..1);
    assert_segments("ba", 0..1, None, 1..2, 2..2);
    assert_segments("am", 0..0, None, 0..1, 1..2);
    assert_segments("an", 0..0, None, 0..1, 1..2);
    assert_segments("anh", 0..0, None, 0..1, 1..3);
    assert_segments("đi", 0..1, None, 1..2, 2..2);
    assert_segments("nghĩ", 0..3, None, 3..4, 4..4);
    assert_segments("tiếng", 0..1, None, 1..3, 3..5);
    assert_segments("trường", 0..2, None, 2..4, 4..6);

    // Invalid units expose no finalized structure.
    assert!(analyze("f").structure().is_none());
    assert!(analyze("😀").structure().is_none());
}
