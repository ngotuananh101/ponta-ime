//! M4 orthography coverage: an executable, analyzer-independent rule oracle.
//!
//! This file does **not** import production tables, the vendor rime inventory,
//! or any analyzer/engine output to decide what is valid. It carries a small
//! authored model of the reviewed written-Vietnamese rules:
//!
//! - onset spellings and their front/non-front allomorphs,
//! - the reviewed rime rows (nucleus, permitted codas, host offset),
//! - the written onglide (medial) family and its licensing restrictions,
//! - `gi` and `qu` special paths, the reserved `u`, and checked-final tones.
//!
//! The model enumerates a **rule envelope**: every spelling the documented
//! rules licence. The envelope is proved to be a strict superset of the frozen
//! reviewed corpus (`m4.tsv` + `m4-supplement.tsv`): every reviewed row is in
//! the envelope, with identical tone hosts. It is not claimed to be an exact
//! lexicon inventory. 172 envelope spellings have no reviewed corpus row; those
//! are reported as an explicit, classified gap ledger instead of being silently
//! accepted or dropped. A second comparison records production over-acceptances
//! in a bounded candidate space as *observed facts*, never as the oracle.
//!
//! The analyzer is only ever called to compare against the authored
//! expectation. It can never add a spelling to the expected universe.
#![forbid(unsafe_code)]

use ponta_core::orthography::{
    SyllableStatus::{CompleteValid, Invalid, PrefixPossible},
    TonePolicy::{A, B},
    ValidationPolicy::{FreeMarking, StrictStructure},
    analyze,
};
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::UnicodeNormalization;

// ---------------------------------------------------------------------------
// Authored model
// ---------------------------------------------------------------------------

const NATIVE_ONSETS: &[&str] = &[
    "b", "c", "ch", "d", "đ", "g", "gh", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh", "ph",
    "r", "s", "t", "th", "tr", "v", "x",
];

/// Onsets conventionally labial: they do not take a general written onglide.
const LABIAL_ONSETS: &[&str] = &["b", "g", "m", "ph", "v"];

/// Reviewed labial + onglide loan exceptions: (onset, written rime, coda).
const MEDIAL_EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("b", "oa", ""),
    ("b", "uy", "t"),
    ("g", "oa", ""),
    ("p", "oa", ""),
    ("ph", "uy", ""),
    ("v", "oa", "n"),
];

/// Explicit borrowed `p` spellings: (medial, written rime, coda).
const P_LOANS: &[(Option<&str>, &str, &str)] = &[
    (None, "a", ""),
    (None, "i", "n"),
    (None, "ô", ""),
    (None, "ă", "ng"),
    (Some("o"), "a", ""),
];

/// Reserved-`u` nuclei licensed after `qu` (the `u` is never a tone host).
const QU_NUCLEI: &[&str] = &[
    "a", "ai", "ay", "ă", "â", "ây", "e", "eo", "ê", "i", "ô", "ơ", "y", "yê",
];

#[derive(Clone, Copy)]
enum Scope {
    Any,
    /// No onset, or `q` (reserved `u`) only. Used for the `yê` family.
    InitialOrQu,
    /// Only after `qu` (single `y` plus a consonant coda).
    QuOnly,
    /// A real consonant onset is required (no bare, no `q`). Used for `iê`.
    Consonant,
    /// Only after `gi` (the `ê`/`êu` rows that follow a `gi` onset).
    Gi,
}
use Scope::{Any, Consonant, Gi, InitialOrQu, QuOnly};

#[derive(Clone, Copy)]
struct Row {
    /// Written onglide before the nucleus (`o`/`u`), if this is an onglide row.
    medial: Option<&'static str>,
    /// Written rime cluster after any medial (the nucleus text when no medial).
    cluster: &'static str,
    codas: &'static [&'static str],
    /// Host offset inside the cluster (0-based).
    host: usize,
    scope: Scope,
    /// Additional onset whitelist for this row, if any.
    onsets: Option<&'static [&'static str]>,
    /// Open `oa/oe/uy`: policy A targets the medial, policy B the nucleus.
    split: bool,
    /// Whether a bare (no-coda) spelling is licensed.
    open_ok: bool,
    family: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn row(
    medial: Option<&'static str>,
    cluster: &'static str,
    codas: &'static [&'static str],
    host: usize,
    scope: Scope,
    onsets: Option<&'static [&'static str]>,
    split: bool,
    open_ok: bool,
    family: &'static str,
) -> Row {
    Row {
        medial,
        cluster,
        codas,
        host,
        scope,
        onsets,
        split,
        open_ok,
        family,
    }
}

/// The authored rime table. Provenance: the reviewed rules in
/// `docs/ORTHOGRAPHY.md` and the frozen corpus scope in
/// `tests/fixtures/corpus/README.md`, restated here by hand. No engine or
/// production table is consulted.
const ROWS: &[Row] = &[
    // --- F1 monophthongs -------------------------------------------------
    row(
        None,
        "a",
        &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "ă",
        &["c", "m", "n", "ng", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "â",
        &["c", "m", "n", "ng", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    // Open `â` is otherwise unlicensed; `quâ` is the one reviewed exception.
    row(None, "â", &[""], 0, QuOnly, None, false, true, "F4-qu"),
    row(
        None,
        "e",
        &["", "c", "m", "n", "ng", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "ê",
        &["", "ch", "m", "n", "nh", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    // The `gi`+`ê` rows: `giêng`, `giêc`.
    row(None, "ê", &["c", "ng"], 0, Gi, None, false, true, "F3-gi"),
    row(None, "êu", &[""], 0, Gi, None, false, true, "F3-gi"),
    row(
        None,
        "i",
        &["", "ch", "m", "n", "nh", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "o",
        &["", "c", "m", "n", "ng", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "ô",
        &["", "c", "m", "n", "ng", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "ơ",
        &["", "m", "n", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "u",
        &["", "c", "m", "n", "ng", "p", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "ư",
        &["", "c", "ng", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F1-mono",
    ),
    row(
        None,
        "y",
        &[""],
        0,
        Any,
        Some(&["", "h", "k", "l", "m", "s", "t"]),
        false,
        true,
        "F5-y",
    ),
    // --- F2 open diphthongs ---------------------------------------------
    row(None, "ai", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ao", &[""], 0, Any, None, false, true, "F2"),
    row(None, "au", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ay", &[""], 0, Any, None, false, true, "F2"),
    row(None, "âu", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ây", &[""], 0, Any, None, false, true, "F2"),
    row(None, "eo", &[""], 0, Any, None, false, true, "F2"),
    row(None, "êu", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ia", &[""], 0, Any, None, false, true, "F2"),
    row(None, "iu", &[""], 0, Any, None, false, true, "F2"),
    row(None, "oi", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ôi", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ơi", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ua", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ui", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ưa", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ưi", &[""], 0, Any, None, false, true, "F2"),
    row(None, "ưu", &[""], 0, Any, None, false, true, "F2"),
    row(None, "uôi", &[""], 1, Any, None, false, true, "F2"),
    row(None, "ươi", &[""], 1, Any, None, false, true, "F2"),
    row(None, "ươu", &[""], 1, Any, None, false, true, "F2"),
    // --- F6 closed diphthongs / triphthongs -----------------------------
    row(
        None,
        "iê",
        &["c", "m", "n", "ng", "p", "t"],
        1,
        Consonant,
        None,
        false,
        true,
        "F6-closed",
    ),
    row(
        None,
        "iêu",
        &[""],
        1,
        Consonant,
        None,
        false,
        true,
        "F6-closed",
    ),
    row(
        None,
        "uô",
        &["c", "m", "n", "ng", "t"],
        1,
        Any,
        None,
        false,
        true,
        "F6-closed",
    ),
    row(
        None,
        "ươ",
        &["c", "m", "n", "ng", "p", "t"],
        1,
        Any,
        None,
        false,
        true,
        "F6-closed",
    ),
    // --- F5 explicit loans ----------------------------------------------
    row(
        None,
        "oo",
        &["ng"],
        1,
        Any,
        Some(&["b", "x"]),
        false,
        true,
        "F5-oo",
    ),
    // Single `y` plus a consonant coda is licensed only after `qu`.
    row(
        None,
        "y",
        &["ch", "nh", "t"],
        0,
        QuOnly,
        None,
        false,
        true,
        "F5-y",
    ),
    // --- F7 initial `yê` family -----------------------------------------
    row(
        None,
        "yê",
        &["c", "m", "n", "ng", "p", "t"],
        1,
        InitialOrQu,
        None,
        false,
        true,
        "F7-yê",
    ),
    row(
        None,
        "yêu",
        &[""],
        1,
        InitialOrQu,
        None,
        false,
        true,
        "F7-yê",
    ),
    // --- F8 oa family ----------------------------------------------------
    row(
        Some("o"),
        "a",
        &["", "c", "ch", "m", "n", "ng", "nh", "t"],
        0,
        Any,
        None,
        true,
        true,
        "F8-oa",
    ),
    row(Some("o"), "ai", &[""], 0, Any, None, false, true, "F8-oa"),
    row(Some("o"), "ao", &[""], 0, Any, None, false, true, "F8-oa"),
    row(Some("o"), "ay", &[""], 0, Any, None, false, true, "F8-oa"),
    // --- F9 oă -----------------------------------------------------------
    row(
        Some("o"),
        "ă",
        &["c", "m", "n", "ng", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F9-oă",
    ),
    // --- F10 oe family ---------------------------------------------------
    row(
        Some("o"),
        "e",
        &["", "n", "t"],
        0,
        Any,
        None,
        true,
        true,
        "F10-oe",
    ),
    row(Some("o"), "eo", &[""], 0, Any, None, false, true, "F10-oeo"),
    // --- F11 uâ family ---------------------------------------------------
    row(
        Some("u"),
        "â",
        &["n", "ng", "t"],
        0,
        Any,
        None,
        false,
        true,
        "F11-uâ",
    ),
    row(Some("u"), "ây", &[""], 0, Any, None, false, true, "F11-uâ"),
    // --- F12 uê / uơ -----------------------------------------------------
    row(
        Some("u"),
        "ê",
        &[""],
        0,
        Any,
        Some(&["", "h", "kh", "th"]),
        false,
        true,
        "F12-uê",
    ),
    row(
        Some("u"),
        "ê",
        &["ch"],
        0,
        Any,
        Some(&["ch", "h", "kh", "t"]),
        false,
        true,
        "F12-uê",
    ),
    row(
        Some("u"),
        "ê",
        &["nh"],
        0,
        Any,
        Some(&["h"]),
        false,
        true,
        "F12-uê",
    ),
    row(Some("u"), "ơ", &[""], 0, Any, None, false, true, "F12-uê"),
    // --- F14 uy / uyê ----------------------------------------------------
    row(
        Some("u"),
        "y",
        &["", "ch", "nh", "t"],
        0,
        Any,
        None,
        true,
        true,
        "F14-uy",
    ),
    row(
        Some("u"),
        "yê",
        &["n", "t"],
        1,
        Any,
        None,
        false,
        true,
        "F14-uyê",
    ),
    // --- F13 uya / uyu (only after kh) ----------------------------------
    row(
        Some("u"),
        "ya",
        &[""],
        0,
        Any,
        Some(&["kh"]),
        false,
        true,
        "F13-uya-uyu",
    ),
    row(
        Some("u"),
        "yu",
        &[""],
        0,
        Any,
        Some(&["kh"]),
        false,
        true,
        "F13-uya-uyu",
    ),
];

/// Base letter used to decide front/non-front allomorphy.
fn base_of(c: char) -> char {
    match c {
        'ă' | 'â' => 'a',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        other => other,
    }
}

fn is_front(c: char) -> bool {
    matches!(base_of(c), 'e' | 'i' | 'y')
}

/// The written vowel that conditions the onset spelling.
fn first_conditioning_vowel(r: &Row) -> char {
    r.medial
        .and_then(|m| m.chars().next())
        .or_else(|| r.cluster.chars().next())
        .expect("row has a cluster")
}

/// Check one onset against one row's spelling rules.
fn onset_licensed(onset: &str, r: &Row) -> bool {
    if r.onsets.is_some_and(|list| !list.contains(&onset)) {
        return false;
    }
    let first = first_conditioning_vowel(r);
    let front = is_front(first);
    let scope_ok = match r.scope {
        InitialOrQu => matches!(onset, "" | "q"),
        QuOnly => onset == "q",
        Consonant => !matches!(onset, "" | "q"),
        Gi => onset == "gi",
        Any => true,
    };
    if !scope_ok {
        return false;
    }
    match onset {
        // `c` before non-front vowels only, and never before an onglide.
        "c" => !(front || r.medial.is_some()),
        "ng" => !front,
        // Do not duplicate `gi` before an `i`-initial cluster (`ia`, `iê`, ...).
        "g" if r.cluster.starts_with('i') && r.cluster != "i" => false,
        // `g` before non-front vowels, or before a literal `i`.
        "g" => !front || first == 'i',
        "k" => front,
        "gh" | "ngh" => matches!(base_of(first), 'e' | 'i'),
        // `gi` + vowel handles the `i`; a bare `i` cluster is `g` + nucleus.
        "gi" => first != 'i',
        _ => true,
    }
}

fn written_rime(r: &Row) -> String {
    match r.medial {
        Some(m) => format!("{m}{}", r.cluster),
        None => r.cluster.to_string(),
    }
}

/// Expected tone hosts and family for one spelling in the rule envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Expected {
    host_a: usize,
    host_b: usize,
    family: &'static str,
}

/// Enumerate the rule envelope. A spelling with more than one derivation must
/// agree on both hosts and on its family; disagreement is a modelling error and
/// is asserted, never silently smoothed.
fn envelope() -> BTreeMap<String, Expected> {
    let mut candidates: BTreeMap<String, Vec<Expected>> = BTreeMap::new();
    let mut record = |spelling: String, host_a: usize, host_b: usize, family: &'static str| {
        candidates.entry(spelling).or_default().push(Expected {
            host_a,
            host_b,
            family,
        });
    };

    for r in ROWS {
        for &coda in r.codas {
            if coda.is_empty() && !r.open_ok {
                continue;
            }
            let onsets = std::iter::once("")
                .chain(NATIVE_ONSETS.iter().copied())
                .chain(std::iter::once("p"));
            for onset in onsets {
                if onset == "p"
                    && !P_LOANS
                        .iter()
                        .any(|&(m, rime, co)| m == r.medial && rime == r.cluster && co == coda)
                {
                    continue;
                }
                if !onset_licensed(onset, r) {
                    continue;
                }
                if let Some(medial) = r.medial {
                    if matches!(onset, "c" | "k" | "gi") {
                        continue;
                    }
                    let full = format!("{medial}{}", r.cluster);
                    if LABIAL_ONSETS.contains(&onset)
                        && !MEDIAL_EXCEPTIONS
                            .iter()
                            .any(|&(o, rime, co)| o == onset && rime == full && co == coda)
                    {
                        continue;
                    }
                }
                let spelling = format!("{onset}{}{coda}", written_rime(r));
                let onset_len = onset.chars().count();
                let host = onset_len + usize::from(r.medial.is_some()) + r.host;
                let (host_a, host_b) = if r.split && coda.is_empty() {
                    // Open oa/oe/uy: A targets the medial, B the nucleus.
                    (onset_len, onset_len + 1)
                } else {
                    (host, host)
                };
                record(spelling, host_a, host_b, r.family);
            }

            // `gi` onset before a following vowel: `gia`, `giêng`, `giương`.
            if r.medial.is_none()
                && !r.cluster.starts_with('i')
                && matches!(r.scope, Any | Gi)
                && onset_licensed("gi", r)
            {
                record(
                    format!("gi{}{coda}", r.cluster),
                    2 + r.host,
                    2 + r.host,
                    "F3-gi",
                );
            }

            // `qu`: `q` onset + reserved `u` before an eligible nucleus.
            if r.medial.is_none()
                && matches!(r.scope, Any | InitialOrQu | QuOnly)
                && QU_NUCLEI.contains(&r.cluster)
                && !(r.cluster == "ă" && matches!(coda, "" | "m"))
                && !(r.cluster == "yê" && !matches!(coda, "n" | "t"))
            {
                record(
                    format!("qu{}{coda}", r.cluster),
                    2 + r.host,
                    2 + r.host,
                    "F4-qu",
                );
            }
        }
    }

    let mut out = BTreeMap::new();
    for (spelling, derivations) in candidates {
        let first = &derivations[0];
        assert!(
            derivations
                .iter()
                .all(|d| d.host_a == first.host_a && d.host_b == first.host_b),
            "derivations disagree on hosts for {spelling}: {derivations:?}"
        );
        let families: BTreeSet<&str> = derivations.iter().map(|d| d.family).collect();
        assert_eq!(
            families.len(),
            1,
            "derivations disagree on family for {spelling}: {families:?}"
        );
        out.insert(
            spelling,
            Expected {
                host_a: first.host_a,
                host_b: first.host_b,
                family: families.into_iter().next().unwrap(),
            },
        );
    }
    out
}

// ---------------------------------------------------------------------------
// Corpus and fixture loading
// ---------------------------------------------------------------------------

const TABLE: &str = include_str!("../../../tests/fixtures/corpus/m4.tsv");
const SUPPLEMENT: &str = include_str!("../../../tests/fixtures/corpus/m4-supplement.tsv");
const ENVELOPE: &str = include_str!("../../../tests/fixtures/corpus/m4-orthography-envelope.tsv");

const TABLE_BYTES: usize = 51_939;
const TABLE_FNV1A64: u64 = 0x64e6_e863_5880_14be;
const SUPPLEMENT_BYTES: usize = 379;
const SUPPLEMENT_FNV1A64: u64 = 0x5ca7_bb47_e149_f261;
const ENVELOPE_BYTES: usize = 58_382;
const ENVELOPE_FNV1A64: u64 = 0xee71_e76d_aa3a_19bd;

#[derive(Clone, Copy)]
struct CorpusRow<'a> {
    spelling: &'a str,
    host_a: usize,
    host_b: usize,
    source: &'static str,
}

fn parse_rows<'a>(table: &'a str, source: &'static str) -> Vec<CorpusRow<'a>> {
    table
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 7, "{source}: {line}");
            let num = |s: &str| s.parse::<usize>().unwrap();
            CorpusRow {
                spelling: fields[0],
                host_a: num(fields[1]),
                host_b: num(fields[2]),
                source,
            }
        })
        .collect()
}

fn corpus() -> Vec<CorpusRow<'static>> {
    let mut rows = parse_rows(TABLE, "m4.tsv");
    rows.extend(parse_rows(SUPPLEMENT, "m4-supplement.tsv"));
    rows
}

fn is_checked_final(coda: &str) -> bool {
    matches!(coda, "p" | "t" | "c" | "ch")
}

/// Trailing consonant run, which is the written coda for these fixtures.
fn written_coda(spelling: &str) -> &str {
    let start = spelling
        .char_indices()
        .rev()
        .find(|(_, c)| !matches!(c, 'c' | 'h' | 'g' | 'm' | 'n' | 'p' | 't'))
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    &spelling[start..]
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn status_is_valid(status: ponta_core::orthography::SyllableStatus) -> bool {
    matches!(status, CompleteValid | PrefixPossible)
}

/// Canonical tone-free form, used because the rule envelope lists spellings
/// without tone marks. Removing exactly the five Vietnamese tone marks must
/// never disturb any other character (notably `ă â ê ô ơ ư đ`).
fn tone_free(text: &str) -> String {
    text.nfd()
        .filter(|c| {
            !matches!(
                c,
                '\u{0300}' | '\u{0301}' | '\u{0303}' | '\u{0309}' | '\u{0323}'
            )
        })
        .nfc()
        .collect()
}

// ---------------------------------------------------------------------------
// Fixtures: frozen corpus pins and the committed envelope pin
// ---------------------------------------------------------------------------

#[test]
fn frozen_fixtures_are_byte_identical() {
    assert_eq!(TABLE.len(), TABLE_BYTES);
    assert_eq!(fnv1a64(TABLE.as_bytes()), TABLE_FNV1A64);
    assert_eq!(SUPPLEMENT.len(), SUPPLEMENT_BYTES);
    assert_eq!(fnv1a64(SUPPLEMENT.as_bytes()), SUPPLEMENT_FNV1A64);

    let supplement_rows = parse_rows(SUPPLEMENT, "m4-supplement.tsv");
    assert_eq!(supplement_rows.len(), 18);
    // The three reviewed-held rows stay in the regression fixture.
    for held in ["oet", "pa", "păng"] {
        assert!(
            supplement_rows.iter().any(|r| r.spelling == held),
            "held row {held} must remain in the regression fixture"
        );
    }
}

#[test]
fn committed_envelope_matches_generated_model() {
    let generated = envelope();
    assert_eq!(ENVELOPE.len(), ENVELOPE_BYTES);
    assert_eq!(fnv1a64(ENVELOPE.as_bytes()), ENVELOPE_FNV1A64);

    let committed: BTreeMap<String, Expected> = ENVELOPE
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 5, "{line}");
            // The committed status column must agree with the authored rule:
            // a checked final is a prefix skeleton, everything else is complete.
            let want = if is_checked_final(written_coda(fields[0])) {
                "P"
            } else {
                "C"
            };
            assert_eq!(fields[3], want, "{} status", fields[0]);
            let family: &'static str = match fields[4] {
                "F1-mono" => "F1-mono",
                "F2" => "F2",
                "F3-gi" => "F3-gi",
                "F4-qu" => "F4-qu",
                "F5-y" => "F5-y",
                "F5-oo" => "F5-oo",
                "F6-closed" => "F6-closed",
                "F7-yê" => "F7-yê",
                "F8-oa" => "F8-oa",
                "F9-oă" => "F9-oă",
                "F10-oe" => "F10-oe",
                "F10-oeo" => "F10-oeo",
                "F11-uâ" => "F11-uâ",
                "F12-uê" => "F12-uê",
                "F13-uya-uyu" => "F13-uya-uyu",
                "F14-uy" => "F14-uy",
                "F14-uyê" => "F14-uyê",
                other => panic!("unknown family {other}"),
            };
            (
                fields[0].to_string(),
                Expected {
                    host_a: fields[1].parse().unwrap(),
                    host_b: fields[2].parse().unwrap(),
                    family,
                },
            )
        })
        .collect();

    assert_eq!(
        committed.len(),
        generated.len(),
        "the committed envelope is stale; regenerate only from the authored model"
    );
    assert_eq!(committed, generated);
}

// ---------------------------------------------------------------------------
// Oracle vs reviewed corpus: containment and explicit gap ledger
// ---------------------------------------------------------------------------

#[test]
fn reviewed_corpus_is_a_subset_of_the_rule_envelope() {
    let expected = envelope();
    let rows = corpus();
    for row in &rows {
        let found = expected.get(row.spelling).unwrap_or_else(|| {
            panic!(
                "{}:{} is absent from the rule envelope",
                row.source, row.spelling
            )
        });
        assert_eq!(found.host_a, row.host_a, "{} host A", row.spelling);
        assert_eq!(found.host_b, row.host_b, "{} host B", row.spelling);
    }
    assert!(expected.len() > rows.len());
}

#[test]
fn envelope_has_no_orphaned_derived_special_paths() {
    let expected = envelope();
    // The borrowed `qu` row is `quyt` once the tone mark is removed.
    for (spelling, host_a, host_b) in [
        ("gia", 2, 2),
        ("giêng", 2, 2),
        ("giương", 3, 3),
        ("quyên", 3, 3),
        ("quýt", 2, 2),
        ("quâ", 2, 2),
        ("quăn", 2, 2),
    ] {
        let key = tone_free(spelling);
        let found = expected
            .get(&key)
            .unwrap_or_else(|| panic!("missing {spelling}"));
        assert_eq!((found.host_a, found.host_b), (host_a, host_b), "{spelling}");
    }
    for spelling in ["quyêu", "quyêng", "quyêm", "giy", "khyu", "quă"] {
        assert!(
            !expected.contains_key(spelling),
            "{spelling} must be outside the documented envelope"
        );
    }
}

/// The exact envelope-minus-corpus gap, grouped by authored family. This is a
/// reviewed, explicit ledger: changing it requires a decision record, not a
/// silent fixture edit.
#[test]
fn unreviewed_envelope_gaps_stay_explicit_and_classified() {
    let expected = envelope();
    let reviewed: BTreeSet<&str> = corpus().iter().map(|r| r.spelling).collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (spelling, exp) in &expected {
        if !reviewed.contains(spelling.as_str()) {
            *counts.entry(exp.family).or_default() += 1;
        }
    }
    let total: usize = counts.values().sum();
    assert_eq!(total, 172, "gap ledger drift: {counts:?}");
    assert_eq!(counts.get("F14-uy"), Some(&45), "{counts:?}");
    assert_eq!(counts.get("F3-gi"), Some(&38), "{counts:?}");
    assert_eq!(counts.get("F4-qu"), Some(&25), "{counts:?}");
    assert_eq!(counts.get("F1-mono"), Some(&22), "{counts:?}");
    assert_eq!(counts.get("F14-uyê"), Some(&15), "{counts:?}");
    assert_eq!(counts.get("F2"), Some(&7), "{counts:?}");
    assert_eq!(counts.get("F9-oă"), Some(&4), "{counts:?}");
    assert_eq!(counts.get("F11-uâ"), Some(&4), "{counts:?}");
    assert_eq!(counts.get("F6-closed"), Some(&4), "{counts:?}");
    assert_eq!(counts.get("F7-yê"), Some(&3), "{counts:?}");
    assert_eq!(counts.get("F8-oa"), Some(&2), "{counts:?}");
    assert_eq!(counts.get("F10-oe"), Some(&1), "{counts:?}");
    assert_eq!(counts.get("F10-oeo"), Some(&1), "{counts:?}");
    assert_eq!(counts.get("F12-uê"), Some(&1), "{counts:?}");
}

#[test]
fn every_envelope_spelling_is_structurally_accepted_by_the_analyzer() {
    // Comparison against the authored expectation only; the analyzer cannot
    // add to it. It must recognize every envelope spelling, preserve the
    // checked-final prefix/complete distinction, and agree on both hosts.
    let expected = envelope();
    let mut mismatches = Vec::new();
    for (spelling, exp) in &expected {
        let analysis = analyze(spelling);
        let status = analysis.status();
        if !status_is_valid(status) {
            mismatches.push((spelling.clone(), format!("status {status:?}")));
            continue;
        }
        let want_complete = !is_checked_final(written_coda(spelling));
        if want_complete != (status == CompleteValid) {
            mismatches.push((spelling.clone(), format!("status {status:?}")));
        }
        if analysis.tone_target(A, StrictStructure) != Some(exp.host_a)
            || analysis.tone_target(B, StrictStructure) != Some(exp.host_b)
        {
            mismatches.push((
                spelling.clone(),
                format!(
                    "hosts {:?}/{:?} want {}/{}",
                    analysis.tone_target(A, StrictStructure),
                    analysis.tone_target(B, StrictStructure),
                    exp.host_a,
                    exp.host_b
                ),
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} analyzer/envelope mismatches, first 10: {:?}",
        mismatches.len(),
        &mismatches[..mismatches.len().min(10)]
    );
}

// ---------------------------------------------------------------------------
// Production divergence, observed only (never an oracle)
// ---------------------------------------------------------------------------

/// Historical envelope omissions do not define current V1 membership. Keep
/// their frozen scope visible and assert the independently decided V1 outcome.
#[test]
fn historical_omissions_follow_explicit_v1_decisions() {
    let expected = envelope();
    for spelling in [
        "quoi", "quôi", "quơi", "quoong", "quyêu", "quyêng", "quyêm", "giy",
    ] {
        assert!(!expected.contains_key(spelling), "{spelling}");
        if spelling == "quơi" {
            assert_eq!(
                analyze(spelling).status(),
                CompleteValid,
                "V1-QU: {spelling}"
            );
        } else {
            assert_ne!(
                analyze(spelling).status(),
                CompleteValid,
                "V1 scope: {spelling}"
            );
        }
    }
}

/// The reviewed corpus README records specific exclusions. Several are also
/// rejected by the current analyzer; a few are over-accepted today. Both
/// outcomes are recorded so a future fix must update this test deliberately.
#[test]
fn historical_envelope_exclusions_and_current_v1_controls() {
    let expected = envelope();
    for spelling in [
        "hoap", "muy", "vuy", "buyn", "phoa", "quă", "chuê", "nguê", "huên", "chuên", "nguên",
        "thuên", "duya", "duyu", "đy", "coong", "goong", "loong", "moong", "noong", "toong",
        "voong", "oong",
    ] {
        assert!(
            !expected.contains_key(spelling),
            "{spelling} is not licensed by the authored rules"
        );
    }
    // D-029/V1-OA adds oa+p to the current validator, not to the old
    // envelope above. The unmarked checked final is recoverable, not complete.
    let hoap = analyze("hoap");
    assert_eq!(hoap.status(), PrefixPossible);
    assert_eq!(hoap.tone_target(A, StrictStructure), Some(2));
    assert_eq!(hoap.tone_target(B, StrictStructure), Some(2));
    for spelling in ["muy", "vuy", "buyn", "phoa"] {
        assert_eq!(
            analyze(spelling).status(),
            Invalid,
            "{spelling} should be rejected"
        );
    }
    for spelling in ["chuê", "nguê", "huên", "chuên", "nguên", "thuên"] {
        // Licensed uê rows and recoverable prefixes; no lexical lookup.
        assert!(status_is_valid(analyze(spelling).status()), "{spelling}");
    }
    for spelling in ["duya", "duyu", "đy"] {
        assert_ne!(analyze(spelling).status(), CompleteValid, "{spelling}");
    }
}

/// A bounded sensitivity probe: the authored onsets, authored written rimes
/// and the nine written codas, cross-producted with no licensing filters. This
/// is deliberately looser than the envelope, so it can expose production
/// acceptances the authored rules do not license. The counts are observations
/// of current behavior, not expected validity; the test fails if that observed
/// behavior drifts.
#[test]
fn bounded_candidate_space_observation_is_stable() {
    let expected = envelope();
    let reviewed: BTreeSet<&str> = corpus().iter().map(|r| r.spelling).collect();
    let onsets: Vec<&str> = std::iter::once("")
        .chain(NATIVE_ONSETS.iter().copied())
        .chain(["p", "gi", "qu"])
        .collect();
    let mut rimes: BTreeSet<String> = BTreeSet::new();
    for r in ROWS {
        rimes.insert(written_rime(r));
    }
    let codas = ["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

    let mut accepted_outside_envelope = BTreeSet::new();
    let mut complete_outside_corpus = BTreeSet::new();
    let mut candidates = BTreeSet::new();
    for onset in &onsets {
        for rime in &rimes {
            for coda in codas {
                let spelling = format!("{onset}{rime}{coda}");
                if !candidates.insert(spelling.clone()) {
                    // Two derivations (`gi`+`a` and `g`+`ia`) yield one spelling.
                    continue;
                }
                let analysis = analyze(&spelling);
                if !status_is_valid(analysis.status()) {
                    continue;
                }
                if analysis.status() == CompleteValid && !reviewed.contains(spelling.as_str()) {
                    complete_outside_corpus.insert(spelling.clone());
                }
                if !expected.contains_key(&spelling) {
                    accepted_outside_envelope.insert(spelling);
                }
            }
        }
    }
    eprintln!(
        "historical sensitivity probe: candidates={} recoverable_outside_envelope={} complete_outside_frozen_corpus={}",
        candidates.len(),
        accepted_outside_envelope.len(),
        complete_outside_corpus.len()
    );
    assert_eq!(candidates.len(), 13_824);
    // Observation after approved V1 alignment. The original 981/387 and
    // checked-medial 1061/387 receipts are historical, not an oracle.
    assert_eq!(
        accepted_outside_envelope.len(),
        913,
        "accepted-outside-envelope drift; first 20: {:?}",
        accepted_outside_envelope
            .iter()
            .take(20)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        complete_outside_corpus.len(),
        275,
        "CompleteValid-outside-reviewed-corpus drift"
    );
    // Every envelope spelling must appear in this looser space, otherwise the
    // space was assembled wrong and the observation is meaningless.
    assert!(
        expected
            .keys()
            .all(|spelling| candidates.contains(spelling)),
        "the bounded space omits envelope spellings: {:?}",
        expected
            .keys()
            .filter(|spelling| !candidates.contains(*spelling))
            .take(20)
            .collect::<Vec<_>>()
    );
}

/// The three held rows: authored into the rule envelope and kept in the
/// regression fixture, yet withheld from the proposed accepted inventory by the
/// orthography review. Whether to admit them is a lead decision, not a silent
/// normalization.
#[test]
fn held_rows_are_envelope_members_and_regressions_not_accepted_inventory() {
    let expected = envelope();
    let reviewed: BTreeSet<&str> = corpus().iter().map(|r| r.spelling).collect();
    for spelling in ["oet", "pa", "păng"] {
        assert!(
            reviewed.contains(spelling),
            "{spelling} kept in regression fixture"
        );
        assert!(
            expected.contains_key(spelling),
            "{spelling} is produced by the rules but held from the accepted inventory"
        );
    }
    // Observed status of the held skeletons: `oet` is an untoned checked
    // skeleton (prefix); the borrowed `p` rows are complete.
    assert_eq!(analyze("oet").status(), PrefixPossible);
    assert_eq!(analyze("pa").status(), CompleteValid);
    assert_eq!(analyze("păng").status(), CompleteValid);
}

// ---------------------------------------------------------------------------
// Rule-family tests (valid / invalid / boundary)
// ---------------------------------------------------------------------------

#[test]
fn f1_monophthong_nuclei() {
    let expected = envelope();
    for spelling in [
        "a", "ba", "ban", "băn", "bâng", "cân", "câng", "xe", "bên", "bênh", "bi", "binh", "bo",
        "bong", "bô", "bông", "bơ", "bơn", "bu", "bung", "bư", "bưng",
    ] {
        assert!(
            expected.contains_key(spelling),
            "F1 should license {spelling}"
        );
    }
    // `ư` only takes the reviewed codas (no m/n/p).
    for spelling in ["bưm", "bưn", "bưp"] {
        assert!(
            !expected.contains_key(spelling),
            "F1 must not license {spelling}"
        );
    }
}

#[test]
fn f2_open_diphthongs_and_first_vowel_hosts() {
    let expected = envelope();
    for (spelling, host) in [
        ("ai", 0),
        ("ao", 0),
        ("mía", 1),
        ("mua", 1),
        ("mưa", 1),
        ("uôi", 1),
        ("ươi", 1),
        ("ươu", 1),
    ] {
        let key = tone_free(spelling);
        let found = expected
            .get(&key)
            .unwrap_or_else(|| panic!("missing {spelling}"));
        assert_eq!((found.host_a, found.host_b), (host, host), "{spelling}");
        let analysis = analyze(spelling);
        assert!(status_is_valid(analysis.status()), "{spelling}");
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(host),
            "{spelling}"
        );
    }
}

#[test]
fn f3_gi_onset_boundary() {
    let expected = envelope();
    // With a following vowel, `i` is part of the onset.
    for (spelling, host) in [
        ("gia", 2),
        ("già", 2),
        ("giêng", 2),
        ("giếng", 2),
        ("giương", 3),
    ] {
        let analysis = analyze(spelling);
        assert_eq!(analysis.status(), CompleteValid, "{spelling}");
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(host),
            "{spelling}"
        );
        assert_eq!(
            analysis.structure().expect(spelling).onset,
            0..2,
            "{spelling}"
        );
    }
    // With no following vowel, `g` is the onset and `i` the nucleus.
    for (spelling, host) in [("gi", 1), ("gìm", 1), ("gìn", 1)] {
        let analysis = analyze(spelling);
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(host),
            "{spelling}"
        );
        assert_eq!(
            analysis.structure().expect(spelling).onset,
            0..1,
            "{spelling}"
        );
    }
    assert_eq!(analyze("gii").status(), Invalid);
    assert!(!expected.contains_key("giy"));
}

#[test]
fn f4_qu_reserved_u_and_closed_quă() {
    let expected = envelope();
    for (spelling, host) in [
        ("qua", 2),
        ("quá", 2),
        ("quy", 2),
        ("quý", 2),
        ("quýt", 2),
        ("quyên", 3),
        ("quyêt", 3),
        ("quăn", 2),
        ("quăng", 2),
        ("quâ", 2),
    ] {
        let analysis = analyze(spelling);
        assert!(status_is_valid(analysis.status()), "{spelling}");
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(host),
            "{spelling}"
        );
        assert_eq!(
            analysis.tone_target(B, StrictStructure),
            Some(host),
            "{spelling}"
        );
        assert_eq!(
            analysis.structure().expect(spelling).medial,
            Some(1),
            "{spelling}"
        );
    }
    // Open `quă` is not licensed; the reserved `u` is still never a host.
    assert!(!expected.contains_key("quă"));
    assert!(!expected.contains_key("quăm"));
    assert_eq!(analyze("quă").status(), PrefixPossible);
    for spelling in ["quia", "quiu", "quiêng", "quiêu"] {
        assert_eq!(analyze(spelling).status(), Invalid, "{spelling}");
    }
}

#[test]
fn f5_loans_and_single_y_onset_subset() {
    let expected = envelope();
    for spelling in ["boong", "xoong"] {
        assert!(expected.contains_key(spelling), "{spelling}");
        assert_eq!(analyze(spelling).status(), CompleteValid, "{spelling}");
    }
    for spelling in [
        "coong", "goong", "loong", "moong", "poong", "toong", "oong", "quoong",
    ] {
        assert!(
            !expected.contains_key(spelling),
            "{spelling} is not a listed oo loan"
        );
    }
    for spelling in ["y", "hy", "ky", "ly", "my", "sy", "ty"] {
        assert!(expected.contains_key(spelling), "{spelling}");
    }
    for spelling in [
        "by", "chy", "dy", "phy", "ry", "thy", "try", "vy", "xy", "đy",
    ] {
        assert!(
            !expected.contains_key(spelling),
            "{spelling} is outside the y onset subset"
        );
    }
}

#[test]
fn f6_closed_diphthongs() {
    let expected = envelope();
    for spelling in ["tiêu", "muôn", "được", "người", "ngươi", "iêu"] {
        if spelling == "iêu" {
            // `iêu` requires a consonant onset; `tiêu` anchors the row.
            assert!(!expected.contains_key("iêu"));
            assert!(expected.contains_key("tiêu"));
            continue;
        }
        let key = tone_free(spelling);
        assert!(expected.contains_key(&key), "{spelling}");
    }
    for (spelling, host) in [("tiếng", 2), ("muôn", 2), ("được", 2), ("người", 3)] {
        let analysis = analyze(spelling);
        assert_eq!(analysis.status(), CompleteValid, "{spelling}");
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(host),
            "{spelling}"
        );
    }
    // `iê` cannot be bare or start with `q`; `uô`/`ươ` never take `ch`/`nh`.
    for spelling in ["iê", "qiê", "uôch", "ươnh"] {
        assert!(!expected.contains_key(spelling), "{spelling}");
    }
}

#[test]
fn f7_initial_yê_family() {
    let expected = envelope();
    for spelling in ["yên", "yêu", "yêng"] {
        assert!(expected.contains_key(spelling), "{spelling}");
    }
    for (spelling, host) in [("yên", 1), ("yêu", 1), ("yêng", 1)] {
        assert_eq!(
            analyze(spelling).tone_target(A, StrictStructure),
            Some(host),
            "{spelling}"
        );
    }
    // `yê` after a consonant onset is not licensed by this family.
    for spelling in ["byên", "myên", "tyên"] {
        assert!(!expected.contains_key(spelling), "{spelling}");
    }
}

#[test]
fn f8_oa_family_split_and_convergence() {
    let expected = envelope();
    for (spelling, a, b) in [
        ("hoa", 1, 2),
        ("hòa", 1, 2),
        ("hoan", 2, 2),
        ("hoàn", 2, 2),
        ("oai", 1, 1),
        ("ngoai", 3, 3),
        ("oay", 1, 1),
    ] {
        let key = tone_free(spelling);
        let found = expected
            .get(&key)
            .unwrap_or_else(|| panic!("missing {spelling}"));
        assert_eq!((found.host_a, found.host_b), (a, b), "{spelling}");
    }
    for spelling in ["hoa", "hòa", "hoan", "hoàn"] {
        let key = tone_free(spelling);
        let analysis = analyze(spelling);
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(expected[&key].host_a)
        );
        assert_eq!(
            analysis.tone_target(B, StrictStructure),
            Some(expected[&key].host_b)
        );
    }
    for spelling in ["hoap", "coa", "koa", "gioa"] {
        assert!(!expected.contains_key(spelling), "{spelling}");
    }
    assert!(expected.contains_key("boa"));
    assert!(!expected.contains_key("phoa"));
}

#[test]
fn f9_oă_family() {
    let expected = envelope();
    for spelling in ["oăn", "oăng", "oăm", "oăc"] {
        assert!(expected.contains_key(spelling), "{spelling}");
    }
    assert!(!expected.contains_key("oă"));
    assert!(!expected.contains_key("oăp"));
}

#[test]
fn f10_oe_family() {
    let expected = envelope();
    for (spelling, a, b) in [
        ("khoe", 2, 3),
        ("khỏe", 2, 3),
        ("khoen", 3, 3),
        ("khoeo", 3, 3),
    ] {
        let key = tone_free(spelling);
        let found = expected
            .get(&key)
            .unwrap_or_else(|| panic!("missing {spelling}"));
        assert_eq!((found.host_a, found.host_b), (a, b), "{spelling}");
    }
    assert!(!expected.contains_key("goe"));
}

#[test]
fn f11_uâ_family() {
    let expected = envelope();
    for spelling in ["uân", "uâng", "uât", "uây", "tuần", "tuây"] {
        let key = tone_free(spelling);
        assert!(expected.contains_key(&key), "{spelling}");
    }
    // Bare `uâ` is not licensed; only `quâ` was the reviewed open exception.
    assert!(!expected.contains_key("uâ"));
}

#[test]
fn f12_uê_family_restrictions() {
    let expected = envelope();
    for spelling in ["uê", "huê", "thuê", "khuê", "huênh", "tuêch"] {
        assert!(expected.contains_key(spelling), "{spelling}");
    }
    for spelling in ["chuê", "nguê", "duê", "luê", "suê", "quêu"] {
        assert!(
            !expected.contains_key(spelling),
            "{spelling} is outside the uê onset list"
        );
    }
    assert!(expected.contains_key("uơ"));
}

#[test]
fn f13_uya_uyu_kh_only() {
    let expected = envelope();
    for spelling in ["khuya", "khuyu"] {
        assert!(expected.contains_key(spelling), "{spelling}");
    }
    for spelling in ["uya", "uyu", "duya", "huya", "quya", "tuya"] {
        assert!(!expected.contains_key(spelling), "{spelling}");
    }
    assert_eq!(analyze("khuya").status(), CompleteValid);
    // `khyu` is not the licensed spelling; the glide is internal (`khu`+`yu`).
    assert_eq!(analyze("khyu").status(), Invalid);
}

#[test]
fn f14_uy_family() {
    let expected = envelope();
    for (spelling, a, b) in [
        ("uy", 0, 1),
        ("uynh", 1, 1),
        ("uych", 1, 1),
        ("uyên", 2, 2),
        ("uyêt", 2, 2),
        ("thuy", 2, 3),
        ("thuỷ", 2, 3),
    ] {
        let key = tone_free(spelling);
        let found = expected
            .get(&key)
            .unwrap_or_else(|| panic!("missing {spelling}"));
        assert_eq!((found.host_a, found.host_b), (a, b), "{spelling}");
        let analysis = analyze(spelling);
        assert!(status_is_valid(analysis.status()), "{spelling}");
        assert_eq!(
            analysis.tone_target(A, StrictStructure),
            Some(a),
            "{spelling} A"
        );
        assert_eq!(
            analysis.tone_target(B, StrictStructure),
            Some(b),
            "{spelling} B"
        );
    }
    for spelling in ["buyn", "muyn", "phuyn"] {
        assert!(!expected.contains_key(spelling), "{spelling}");
    }
}

// ---------------------------------------------------------------------------
// Checked finals and validation policies
// ---------------------------------------------------------------------------

#[test]
fn checked_finals_are_prefixes_without_acute_or_dot_below() {
    for skeleton in ["bat", "bac", "bap", "bach", "quyêt", "uych", "giêp", "ươp"] {
        assert_eq!(
            analyze(skeleton).status(),
            PrefixPossible,
            "{skeleton} is an untoned checked skeleton"
        );
    }
    for complete in ["bạt", "bát", "bạc", "bác", "bạp", "báp", "bạch", "bách"] {
        assert_eq!(analyze(complete).status(), CompleteValid, "{complete}");
    }
}

#[test]
fn wrong_tones_on_checked_finals_are_not_complete() {
    for spelling in ["bàt", "bảt", "bãt", "bàc", "bảc", "bãc"] {
        assert_eq!(
            analyze(spelling).status(),
            PrefixPossible,
            "{spelling} is a checkable prefix, not complete"
        );
        assert!(
            analyze(spelling).tone_target(A, StrictStructure).is_some(),
            "{spelling} keeps a recoverable host"
        );
    }
}

#[test]
fn free_and_strict_marking_differ_only_on_undefined_structure() {
    for spelling in ["hoa", "quyên", "giếng"] {
        assert_eq!(
            analyze(spelling).tone_target(A, FreeMarking),
            analyze(spelling).tone_target(A, StrictStructure),
            "{spelling}"
        );
    }
    // An undefined but recognized unit can host a sole eligible vowel in free
    // marking only.
    let found = analyze("DĐâ");
    assert_eq!(found.status(), Invalid);
    assert_eq!(found.tone_target(A, FreeMarking), Some(2));
    assert_eq!(found.tone_target(A, StrictStructure), None);
    // The reserved `u` in bare `qu` never hosts a mark in either policy.
    assert_eq!(analyze("qu").tone_target(A, FreeMarking), None);
    assert_eq!(analyze("qu").status(), PrefixPossible);
}

#[test]
fn case_and_normalization_do_not_change_the_analysis() {
    for spelling in ["hòa", "quýt", "nguyễn", "giếng", "uê", "khuya"] {
        let expected = analyze(spelling);
        for variant in [
            spelling.nfd().collect::<String>(),
            spelling.to_uppercase(),
            spelling.to_uppercase().nfd().collect::<String>(),
        ] {
            assert_eq!(analyze(&variant), expected, "{spelling} -> {variant}");
        }
    }
}

#[test]
fn invalid_sequences_have_no_structure_or_target() {
    for spelling in [
        "", "coáp", "muy", "vuy", "buyn", "phoa", "khyu", "gii", "quia", "quiu", "quiêng", "quiêu",
        "cê", "ka", "gê", "gha", "ngha", "qa", "quoa", "coa", "cuy", "cuê",
    ] {
        let found = analyze(spelling);
        assert_eq!(found.status(), Invalid, "{spelling}");
        assert_eq!(found.tone_target(A, StrictStructure), None, "{spelling}");
        assert_eq!(found.tone_target(B, StrictStructure), None, "{spelling}");
    }
}

// ---------------------------------------------------------------------------
// Envelope shape invariants
// ---------------------------------------------------------------------------

#[test]
fn envelope_only_contains_documented_families_and_counts() {
    let expected = envelope();
    let families: BTreeSet<&str> = expected.values().map(|e| e.family).collect();
    assert_eq!(
        families,
        BTreeSet::from([
            "F1-mono",
            "F2",
            "F3-gi",
            "F4-qu",
            "F5-y",
            "F5-oo",
            "F6-closed",
            "F7-yê",
            "F8-oa",
            "F9-oă",
            "F10-oe",
            "F10-oeo",
            "F11-uâ",
            "F12-uê",
            "F13-uya-uyu",
            "F14-uy",
            "F14-uyê",
        ])
    );
    // Every spelling is lowercase NFC with no tone marks. Removing the five
    // tone marks must be a no-op; character ranges must not be used here
    // because `à..ã` would also sweep in the tone-free `â`.
    for spelling in expected.keys() {
        assert_eq!(spelling, &spelling.nfc().collect::<String>(), "{spelling}");
        assert_eq!(
            &tone_free(spelling),
            spelling,
            "{spelling} must be tone-free"
        );
        assert_eq!(
            spelling.as_str(),
            spelling.to_lowercase().as_str(),
            "{spelling} must be lowercase"
        );
    }
    let checked = expected
        .keys()
        .filter(|s| is_checked_final(written_coda(s)))
        .count();
    let split = expected.values().filter(|e| e.host_a != e.host_b).count();
    let other = expected.len() - checked - split;
    assert_eq!(checked, 1_110);
    assert_eq!(split, 52);
    assert_eq!(other, 1_974);
    // Lowercase NFC structural universe: 2 tones on checked skeletons, 6 on
    // ordinary rows, and an unmarked row plus two placements (five marked
    // tones) on open split rows.
    assert_eq!(2 * checked + 6 * other + 11 * split, 14_636);
}

#[test]
fn corpus_rows_align_with_the_authored_structure() {
    for row in corpus() {
        let glyphs = row.spelling.chars().count();
        assert!(
            row.host_a < glyphs && row.host_b < glyphs,
            "{}",
            row.spelling
        );
        assert!(row.host_a <= row.host_b, "{}", row.spelling);
        assert_eq!(
            row.spelling,
            row.spelling.to_lowercase(),
            "{}",
            row.spelling
        );
    }
}
