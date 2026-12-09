//! M1 Unicode integration tests for `ponta-core`.
//!
//! Expected values in `tests/fixtures/unicode/*.json` come from an
//! implementation-independent oracle (CPython `unicodedata`, Unicode 17.0) and
//! were self-audited against canonical decomposition / combining classes at
//! generation time (see the `oracle` field). No expected value is produced by
//! the crate under test.
//!
//! Reproduce:
//!   cargo test -p ponta-core --test unicode_m1 --locked
//!
//! Synthetic data only; no real typed input is stored here.

#![forbid(unsafe_code)]

use ponta_core::unicode::{
    Diacritic, LetterCase, Normalization, Tone, VietnameseGlyph, Vowel, VowelBase,
    normalize_vietnamese,
};
use serde::Deserialize;

// ---------------------------------------------------------------------------
// Fixture schema (strict: unknown keys are rejected).
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlyphFixture {
    schema_version: u32,
    fixture: String,
    status: String,
    unicode_version: String,
    oracle: String,
    glyph_count: usize,
    glyphs: Vec<GlyphRow>,
    dstroke: Vec<DStrokeRow>,
    reject: Vec<RejectCase>,
    canonical_equivalent: Vec<EquivalentCase>,
    preserve: Vec<PreserveCase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GlyphRow {
    base: String,
    diacritic: String,
    tone: String,
    case: String,
    nfc: String,
    nfd: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DStrokeRow {
    case: String,
    nfc: String,
    nfd: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RejectCase {
    text: String,
    reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EquivalentCase {
    text: String,
    equals_nfc: String,
    reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreserveCase {
    text: String,
    reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MixedFixture {
    schema_version: u32,
    fixture: String,
    status: String,
    oracle: String,
    note: String,
    cases: Vec<MixedCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MixedCase {
    id: String,
    kind: String,
    text: String,
    expected_nfc: String,
    expected_nfd: String,
}

fn load<T: for<'de> Deserialize<'de>>(rel: &str) -> T {
    let path = format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse {path}: {e}"))
}

// ---------------------------------------------------------------------------
// Typed mapping from fixture tokens to API enums.
// ---------------------------------------------------------------------------

fn parse_base(s: &str) -> VowelBase {
    match s {
        "A" => VowelBase::A,
        "E" => VowelBase::E,
        "I" => VowelBase::I,
        "O" => VowelBase::O,
        "U" => VowelBase::U,
        "Y" => VowelBase::Y,
        other => panic!("unknown base {other}"),
    }
}

fn parse_diacritic(s: &str) -> Diacritic {
    match s {
        "None" => Diacritic::None,
        "Breve" => Diacritic::Breve,
        "Circumflex" => Diacritic::Circumflex,
        "Horn" => Diacritic::Horn,
        other => panic!("unknown diacritic {other}"),
    }
}

fn parse_tone(s: &str) -> Tone {
    match s {
        "None" => Tone::None,
        "Acute" => Tone::Acute,
        "Grave" => Tone::Grave,
        "HookAbove" => Tone::HookAbove,
        "Tilde" => Tone::Tilde,
        "DotBelow" => Tone::DotBelow,
        other => panic!("unknown tone {other}"),
    }
}

fn parse_case(s: &str) -> LetterCase {
    match s {
        "Lower" => LetterCase::Lower,
        "Upper" => LetterCase::Upper,
        other => panic!("unknown case {other}"),
    }
}

/// Diacritics each Vietnamese base may carry (spec 4.1).
fn allowed_diacritics(base: VowelBase) -> &'static [Diacritic] {
    use Diacritic::{Breve, Circumflex, Horn, None as DNone};
    match base {
        VowelBase::A => &[DNone, Breve, Circumflex],
        VowelBase::E => &[DNone, Circumflex],
        VowelBase::I => &[DNone],
        VowelBase::O => &[DNone, Circumflex, Horn],
        VowelBase::U => &[DNone, Horn],
        VowelBase::Y => &[DNone],
    }
}

fn all_bases() -> [VowelBase; 6] {
    [
        VowelBase::A,
        VowelBase::E,
        VowelBase::I,
        VowelBase::O,
        VowelBase::U,
        VowelBase::Y,
    ]
}

fn all_tones() -> [Tone; 6] {
    [
        Tone::None,
        Tone::Acute,
        Tone::Grave,
        Tone::HookAbove,
        Tone::Tilde,
        Tone::DotBelow,
    ]
}

fn cases() -> [LetterCase; 2] {
    [LetterCase::Lower, LetterCase::Upper]
}

fn glyph_from_row(row: &GlyphRow) -> VietnameseGlyph {
    let vowel = Vowel::new(
        parse_base(&row.base),
        parse_diacritic(&row.diacritic),
        parse_tone(&row.tone),
        parse_case(&row.case),
    )
    .unwrap_or_else(|| panic!("Vowel::new rejected valid combo {row:?}"));
    assert_eq!(vowel.base(), parse_base(&row.base));
    assert_eq!(vowel.diacritic(), parse_diacritic(&row.diacritic));
    assert_eq!(vowel.tone(), parse_tone(&row.tone));
    assert_eq!(vowel.case(), parse_case(&row.case));
    VietnameseGlyph::Vowel(vowel)
}

// ---------------------------------------------------------------------------
// Independent property RNG (SplitMix64): deterministic on every platform.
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

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// Inclusive range [lo, hi].
    fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }
}

const SEED: u64 = 0x506F_6E74_6149_4D45; // "PontaIME"
const INTERLEAVE_RUNS: usize = 2_000;
const IDEMPOTENCE_RUNS: usize = 2_000;

// ---------------------------------------------------------------------------
// Fixture metadata.
// ---------------------------------------------------------------------------

#[test]
fn glyph_fixture_schema_and_provenance() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    assert_eq!(fx.schema_version, 1);
    assert_eq!(fx.fixture, "m1_unicode_glyphs");
    assert_eq!(fx.status, "executable");
    // Pinned to the generator's verified unidata_version; a regex changes it.
    assert_eq!(fx.unicode_version, "17.0.0");
    assert!(fx.oracle.contains("CPython"));
    assert_eq!(fx.glyph_count, 144);
    assert_eq!(fx.glyphs.len(), 144);
    assert_eq!(fx.dstroke.len(), 2);
    assert!(!fx.reject.is_empty());
    assert!(!fx.canonical_equivalent.is_empty());
    assert!(!fx.preserve.is_empty());
}

#[test]
fn mixed_fixture_schema_and_provenance() {
    let fx: MixedFixture = load("tests/fixtures/unicode/mixed_text.json");
    assert_eq!(fx.schema_version, 1);
    assert_eq!(fx.fixture, "m1_mixed_text");
    assert_eq!(fx.status, "executable");
    assert!(fx.oracle.contains("CPython"));
    assert!(!fx.note.is_empty());
    assert!(!fx.cases.is_empty());
    let mut ids: Vec<&str> = fx.cases.iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), before, "duplicate fixture ids");
}

// ---------------------------------------------------------------------------
// Exhaustive coverage of the typed product (6 * 4 * 6 * 2 = 288 combos).
// ---------------------------------------------------------------------------

#[test]
fn typed_product_covers_exactly_the_144_valid_combinations() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");

    for base in all_bases() {
        for diacritic in [
            Diacritic::None,
            Diacritic::Breve,
            Diacritic::Circumflex,
            Diacritic::Horn,
        ] {
            let valid_diacritic = allowed_diacritics(base).contains(&diacritic);
            for tone in all_tones() {
                for case in cases() {
                    let row_hits = fx
                        .glyphs
                        .iter()
                        .filter(|r| {
                            parse_base(&r.base) == base
                                && parse_diacritic(&r.diacritic) == diacritic
                                && parse_tone(&r.tone) == tone
                                && parse_case(&r.case) == case
                        })
                        .count();
                    let constructed = Vowel::new(base, diacritic, tone, case).is_some();
                    if valid_diacritic {
                        assert_eq!(
                            row_hits, 1,
                            "missing/duplicate {base:?}/{diacritic:?}/{tone:?}/{case:?}"
                        );
                        assert!(
                            constructed,
                            "Vowel::new rejected valid {base:?}/{diacritic:?}/{tone:?}/{case:?}"
                        );
                    } else {
                        assert_eq!(
                            row_hits, 0,
                            "fixture contains impossible {base:?}/{diacritic:?}/{tone:?}/{case:?}"
                        );
                        assert!(
                            !constructed,
                            "Vowel::new accepted impossible {base:?}/{diacritic:?}/{tone:?}/{case:?}"
                        );
                    }
                }
            }
        }
    }
    // The valid branch above must account for every row exactly once.
    let valid_total: usize = all_bases()
        .iter()
        .map(|&b| allowed_diacritics(b).len() * all_tones().len() * cases().len())
        .sum();
    assert_eq!(valid_total, 144);
    assert_eq!(valid_total, fx.glyphs.len());
}

#[test]
fn glyphs_render_roundtrip_and_carry_exactly_one_tone() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    for row in &fx.glyphs {
        let glyph = glyph_from_row(row);

        // Rendering matches the independent literals.
        assert_eq!(glyph.render(Normalization::Nfc), row.nfc, "NFC {row:?}");
        assert_eq!(glyph.render(Normalization::Nfd), row.nfd, "NFD {row:?}");

        // Both accepted forms parse back to the same typed glyph.
        assert_eq!(
            VietnameseGlyph::parse(&row.nfc),
            Some(glyph_from_row(row)),
            "parse NFC {row:?}"
        );
        assert_eq!(
            VietnameseGlyph::parse(&row.nfd),
            Some(glyph_from_row(row)),
            "parse NFD {row:?}"
        );

        // normalize_vietnamese agrees on both input forms.
        assert_eq!(normalize_vietnamese(&row.nfc, Normalization::Nfc), row.nfc);
        assert_eq!(normalize_vietnamese(&row.nfd, Normalization::Nfc), row.nfc);
        assert_eq!(normalize_vietnamese(&row.nfc, Normalization::Nfd), row.nfd);
        assert_eq!(normalize_vietnamese(&row.nfd, Normalization::Nfd), row.nfd);

        // At most one tone, and a diacritic iff the shape has one.
        let tone_marks = count_marks(&row.nfd, tone_mark(row.tone.as_str()));
        let expected_tones = usize::from(row.tone != "None");
        assert_eq!(tone_marks, expected_tones, "tone count {row:?}");
        let diacritic_marks = count_marks(&row.nfd, diacritic_mark(row.diacritic.as_str()));
        let expected_diacritics = usize::from(row.diacritic != "None");
        assert_eq!(
            diacritic_marks, expected_diacritics,
            "diacritic count {row:?}"
        );
    }
}

fn tone_mark(tone: &str) -> Option<char> {
    match tone {
        "Acute" => Some('\u{0301}'),
        "Grave" => Some('\u{0300}'),
        "HookAbove" => Some('\u{0309}'),
        "Tilde" => Some('\u{0303}'),
        "DotBelow" => Some('\u{0323}'),
        _ => None,
    }
}

fn diacritic_mark(diacritic: &str) -> Option<char> {
    match diacritic {
        "Breve" => Some('\u{0306}'),
        "Circumflex" => Some('\u{0302}'),
        "Horn" => Some('\u{031B}'),
        _ => None,
    }
}

fn count_marks(s: &str, mark: Option<char>) -> usize {
    match mark {
        Some(m) => s.chars().filter(|&c| c == m).count(),
        None => 0,
    }
}

#[test]
fn dstroke_is_a_letter_not_a_vowel() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    for row in &fx.dstroke {
        let case = parse_case(&row.case);
        let glyph = VietnameseGlyph::DStroke(case);
        assert_eq!(glyph.render(Normalization::Nfc), row.nfc);
        assert_eq!(glyph.render(Normalization::Nfd), row.nfd);
        assert_eq!(VietnameseGlyph::parse(&row.nfc), Some(glyph));
        assert_eq!(VietnameseGlyph::parse(&row.nfd), Some(glyph));
        let a_vowel = Vowel::new(VowelBase::A, Diacritic::None, Tone::None, case).unwrap();
        assert_ne!(VietnameseGlyph::Vowel(a_vowel), glyph);
    }
}

#[test]
fn malformed_mark_combinations_are_rejected_and_preserved() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    for case in &fx.reject {
        assert_eq!(
            VietnameseGlyph::parse(&case.text),
            None,
            "must not parse: {:?} ({})",
            case.text,
            case.reason
        );
        assert_eq!(
            normalize_vietnamese(&case.text, Normalization::Nfc),
            case.text
        );
        assert_eq!(
            normalize_vietnamese(&case.text, Normalization::Nfd),
            case.text
        );
    }
}

#[test]
fn canonical_equivalent_orders_are_accepted() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    for case in &fx.canonical_equivalent {
        let parsed = VietnameseGlyph::parse(&case.text).unwrap_or_else(|| {
            panic!(
                "canonical equivalent rejected: {:?} ({})",
                case.text, case.reason
            )
        });
        let reference = VietnameseGlyph::parse(&case.equals_nfc)
            .unwrap_or_else(|| panic!("reference rejected: {:?}", case.equals_nfc));
        assert_eq!(parsed, reference);
        assert_eq!(
            normalize_vietnamese(&case.text, Normalization::Nfc),
            case.equals_nfc
        );
    }
}

#[test]
fn unsupported_extended_graphemes_are_preserved() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    for case in &fx.preserve {
        for form in [Normalization::Nfc, Normalization::Nfd] {
            let out = normalize_vietnamese(&case.text, form);
            assert_eq!(
                out, case.text,
                "not preserved: {:?} ({})",
                case.text, case.reason
            );
        }
    }
}

#[test]
fn mixed_text_matches_independent_expected_forms() {
    let fx: MixedFixture = load("tests/fixtures/unicode/mixed_text.json");
    for case in &fx.cases {
        assert!(matches!(case.kind.as_str(), "empty" | "preserve" | "mixed"));
        assert_eq!(
            normalize_vietnamese(&case.text, Normalization::Nfc),
            case.expected_nfc,
            "{}",
            case.id
        );
        assert_eq!(
            normalize_vietnamese(&case.text, Normalization::Nfd),
            case.expected_nfd,
            "{}",
            case.id
        );
    }
}

// ---------------------------------------------------------------------------
// Seeded properties with explicit boundaries and fixture-backed oracles.
// ---------------------------------------------------------------------------

/// Part pool: each entry is (NFC form, NFD form), all independently generated.
fn part_pool(fx: &GlyphFixture, mixed: &MixedFixture) -> Vec<(String, String)> {
    let mut pool: Vec<(String, String)> = fx
        .glyphs
        .iter()
        .map(|r| (r.nfc.clone(), r.nfd.clone()))
        .collect();
    for m in &mixed.cases {
        if !m.text.is_empty() {
            pool.push((m.expected_nfc.clone(), m.expected_nfd.clone()));
        }
    }
    for r in &fx.reject {
        if !r.text.is_empty() {
            pool.push((r.text.clone(), r.text.clone()));
        }
    }
    pool
}

#[test]
fn seeded_interleavings_with_space_boundaries_match_oracle() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    let mixed: MixedFixture = load("tests/fixtures/unicode/mixed_text.json");
    let pool = part_pool(&fx, &mixed);
    assert!(pool.len() >= 144, "pool too small");

    let mut rng = SplitMix64(SEED);
    for run in 0..INTERLEAVE_RUNS {
        let parts = rng.range(2, 6);
        let mut joined = String::new();
        let mut expect_nfc = String::new();
        let mut expect_nfd = String::new();
        for i in 0..parts {
            let (nfc, nfd) = &pool[rng.below(pool.len())];
            if i > 0 {
                // A space is a ccc-0 starter: it is an explicit boundary that
                // prevents combining marks from crossing part boundaries.
                joined.push(' ');
                expect_nfc.push(' ');
                expect_nfd.push(' ');
            }
            joined.push_str(nfc);
            expect_nfc.push_str(nfc);
            expect_nfd.push_str(nfd);
        }
        assert_eq!(
            normalize_vietnamese(&joined, Normalization::Nfc),
            expect_nfc,
            "run {run}, seed {SEED:#x}, input {joined:?}"
        );
        assert_eq!(
            normalize_vietnamese(&joined, Normalization::Nfd),
            expect_nfd,
            "run {run}, seed {SEED:#x}, input {joined:?}"
        );
    }
}

#[test]
fn seeded_normalization_is_idempotent() {
    let fx: GlyphFixture = load("tests/fixtures/unicode/glyphs.json");
    let mixed: MixedFixture = load("tests/fixtures/unicode/mixed_text.json");
    let pool = part_pool(&fx, &mixed);
    let mut rng = SplitMix64(SEED ^ 0x0000_0000_0000_00AA);
    for run in 0..IDEMPOTENCE_RUNS {
        let parts = rng.range(1, 5);
        let mut text = String::new();
        for _ in 0..parts {
            let (nfc, _) = &pool[rng.below(pool.len())];
            text.push_str(nfc);
        }
        for form in [Normalization::Nfc, Normalization::Nfd] {
            let once = normalize_vietnamese(&text, form);
            let twice = normalize_vietnamese(&once, form);
            assert_eq!(
                once, twice,
                "not idempotent at run {run}, seed {SEED:#x}, form {form:?}, input {text:?}"
            );
        }
    }
}

#[test]
fn seeded_ascii_is_never_modified() {
    let mut rng = SplitMix64(SEED ^ 0x1234_5678_9ABC_DEF0);
    let alphabet = b"abcdeghiklmnopqrstuvxywzABCDEGHIKLMNOPQRSTUVXYWZ 0123456789.-_/:@!?()[]{}";
    for run in 0..IDEMPOTENCE_RUNS {
        let n = rng.range(0, 40);
        let mut s = String::new();
        for _ in 0..n {
            s.push(alphabet[rng.below(alphabet.len())] as char);
        }
        assert_eq!(normalize_vietnamese(&s, Normalization::Nfc), s, "run {run}");
        assert_eq!(normalize_vietnamese(&s, Normalization::Nfd), s, "run {run}");
    }
}

#[test]
fn fixed_seed_reproduces() {
    let mut a = SplitMix64(SEED);
    let mut b = SplitMix64(SEED);
    for _ in 0..32 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
    // A different seed must diverge (guards against a constant stream).
    let mut c = SplitMix64(SEED ^ 1);
    assert_ne!(SplitMix64(SEED).next_u64(), SplitMix64(SEED ^ 1).next_u64());
    let _ = c.next_u64();
}
