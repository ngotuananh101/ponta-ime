//! Positive structure and tone oracles are authored independently of ponta-core.
#![forbid(unsafe_code)]

use ponta_core::orthography::{Syllable, SyllableStatus, TonePolicy, ValidationPolicy, analyze};
use ponta_core::unicode::Normalization;
use ponta_core::{Decision, Engine, Event, InputMethod, Options};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use unicode_segmentation::UnicodeSegmentation;

#[path = "support/m4_paths.rs"]
mod m4_paths;

const TABLE: &str = include_str!("../../../tests/fixtures/corpus/m4.tsv");
const SUPPLEMENT: &str = include_str!("../../../tests/fixtures/corpus/m4-supplement.tsv");
const GLYPHS: &str = include_str!("../../../tests/fixtures/unicode/glyphs.json");
const V1_PROFILE: &str = include_str!("../../../tests/fixtures/corpus/m4-v1-expected.tsv");
const FROZEN_DATASET_FNV1A64: u64 = 0x64e6_e863_5880_14be;
const FROZEN_DATASET_BYTES: usize = 51_939;
const SUPPLEMENT_FNV1A64: u64 = 0x5ca7_bb47_e149_f261;
const SUPPLEMENT_BYTES: usize = 379;

#[derive(Deserialize)]
struct Oracle {
    glyphs: Vec<Glyph>,
}
#[derive(Deserialize)]
struct Glyph {
    base: String,
    diacritic: String,
    tone: String,
    case: String,
    nfc: String,
    nfd: String,
}

struct Row<'a> {
    spelling: &'a str,
    host: [usize; 2],
    structure: Syllable,
    checked: bool,
}

fn rows(table: &str) -> Vec<Row<'_>> {
    table
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let [spelling, a, b, onset, medial, nucleus, coda]: [&str; 7] =
                line.split('\t').collect::<Vec<_>>().try_into().unwrap();
            let num = |column: &str| column.parse::<usize>().unwrap();
            let onset = num(onset);
            let medial = num(medial);
            let nucleus_start = onset + medial;
            let coda_start = nucleus_start + num(nucleus);
            let end = coda_start + num(coda);
            assert!(medial <= 1 && nucleus_start < coda_start);
            assert_eq!(spelling.graphemes(true).count(), end);
            assert_eq!(spelling, spelling.to_lowercase());
            let host = [num(a), num(b)];
            let nucleus = nucleus_start..coda_start;
            assert!(host.iter().all(|index| (onset..coda_start).contains(index)));
            let checked = ["p", "t", "c", "ch"].contains(
                &spelling
                    .graphemes(true)
                    .skip(coda_start)
                    .collect::<String>()
                    .as_str(),
            );
            Row {
                spelling,
                host,
                structure: Syllable {
                    onset: 0..onset,
                    medial: (medial != 0).then_some(onset),
                    nucleus,
                    coda: coda_start..end,
                },
                checked,
            }
        })
        .collect()
}

struct Glyphs {
    rows: Vec<Glyph>,
    by_plain: HashMap<String, usize>,
    by_features: HashMap<(String, String, String, String), usize>,
}

impl Glyphs {
    fn load() -> Self {
        let oracle: Oracle = serde_json::from_str(GLYPHS).unwrap();
        assert_eq!(oracle.glyphs.len(), 144);
        let mut by_plain = HashMap::new();
        let mut by_features = HashMap::new();
        for (i, glyph) in oracle.glyphs.iter().enumerate() {
            if glyph.tone == "None" {
                assert!(by_plain.insert(glyph.nfc.clone(), i).is_none());
            }
            assert!(
                by_features
                    .insert(
                        (
                            glyph.base.clone(),
                            glyph.diacritic.clone(),
                            glyph.case.clone(),
                            glyph.tone.clone()
                        ),
                        i
                    )
                    .is_none()
            );
        }
        Self {
            rows: oracle.glyphs,
            by_plain,
            by_features,
        }
    }

    fn render_glyph<'a>(&'a self, text: &'a str, tone: &str, norm: Normalization) -> &'a str {
        let Some(index) = self.by_plain.get(text) else {
            return text;
        };
        let plain = &self.rows[*index];
        let row = &self.rows[self.by_features[&(
            plain.base.clone(),
            plain.diacritic.clone(),
            plain.case.clone(),
            tone.to_owned(),
        )]];
        match norm {
            Normalization::Nfc => &row.nfc,
            Normalization::Nfd => &row.nfd,
        }
    }

    fn word(&self, spelling: &str, host: usize, tone: &str, norm: Normalization) -> String {
        spelling
            .graphemes(true)
            .enumerate()
            .map(|(i, g)| self.render_glyph(g, if i == host { tone } else { "None" }, norm))
            .collect()
    }
}

const TONES: [(&str, &str, &str); 6] = [
    ("None", "", ""),
    ("Acute", "s", "1"),
    ("Grave", "f", "2"),
    ("HookAbove", "r", "3"),
    ("Tilde", "x", "4"),
    ("DotBelow", "j", "5"),
];

fn prefixes(source: &str) -> Vec<&str> {
    source
        .grapheme_indices(true)
        .map(|(offset, egc)| &source[..offset + egc.len()])
        .collect()
}

fn check_trace(
    raw: &str,
    options: Options,
    untoned: &[&str],
    toned: &[&str],
    tone_at: usize,
) -> (usize, bool) {
    let mut engine = Engine::new(options);
    let mut offset = 0;
    let mut previous = String::new();
    let mut revision = 0;
    let mut good = true;
    for (index, egc) in raw.graphemes(true).enumerate() {
        offset += egc.len();
        let step = engine.handle(Event::Text(egc)).unwrap();
        let snapshot = engine.snapshot();
        let expected = if index < tone_at {
            untoned[index]
        } else {
            toned[index - 1]
        };
        good &= step.composition == expected
            && step.previous_revision == revision
            && step.revision == revision + 1
            && step.previous_composition == previous
            && step.revision == snapshot.revision
            && step.composition == snapshot.composition
            && snapshot.options == options
            && step.decision == Decision::Consumed
            && step.committed.is_none()
            && snapshot.raw == raw[..offset];
        revision += 1;
        previous = step.composition;
    }
    let commit = engine.handle(Event::Commit).unwrap();
    let snapshot = engine.snapshot();
    good &= commit.previous_revision == revision
        && commit.revision == revision + 1
        && snapshot.revision == commit.revision
        && commit.committed.as_deref() == toned.last().copied()
        && commit.previous_composition == previous
        && commit.decision == Decision::Consumed
        && commit.composition.is_empty()
        && snapshot.composition.is_empty()
        && snapshot.raw.is_empty();
    (revision as usize + 1, good)
}

type Scenario = (String, usize, bool, bool);

#[derive(Default)]
struct Coverage<'a> {
    skeletons: HashSet<&'a str>,
    lowercase: HashSet<String>,
    with_case: HashSet<String>,
    scenarios: [HashSet<Scenario>; 2],
    distinct_inputs: [HashSet<String>; 2],
}

impl Coverage<'_> {
    fn method_counts(&self) -> [usize; 4] {
        [
            self.scenarios[0].len(),
            self.scenarios[1].len(),
            self.distinct_inputs[0].len(),
            self.distinct_inputs[1].len(),
        ]
    }
}

fn check_stem_feeds<'a>(glyphs: &Glyphs, rows: &[Row<'a>], coverage: &mut Coverage<'a>) {
    use Normalization::{Nfc, Nfd};
    use ValidationPolicy::{FreeMarking, StrictStructure};
    let by_spelling: HashMap<_, _> = rows.iter().map(|row| (row.spelling, row)).collect();
    let Coverage {
        skeletons,
        lowercase,
        with_case,
        scenarios,
        distinct_inputs,
    } = coverage;
    let mut counts = [0usize; 2];
    let mut telex_stem_collisions = 0;
    let mut events = [0usize; 2];
    let mut failures = 0usize;
    let mut failures_by_rime = BTreeMap::<&str, [usize; 3]>::new();
    let mut failed_stems = HashSet::new();
    let fail = |failures: &mut usize, detail: &dyn Fn()| {
        if *failures < 30 {
            detail();
        }
        *failures += 1;
    };
    for row in rows {
        assert!(
            skeletons.insert(row.spelling),
            "duplicate skeleton {}",
            row.spelling
        );
        for host in row.host {
            let vowel = row.spelling.graphemes(true).nth(host).unwrap();
            assert!(
                glyphs.by_plain.contains_key(vowel),
                "non-vowel host: {vowel}"
            );
            assert_eq!(glyphs.word(row.spelling, host, "None", Nfc), row.spelling);
        }
        let uppercase = row.spelling.to_uppercase();
        for (tone_index, &(tone, telex, vni)) in TONES.iter().enumerate() {
            if row.checked && ![1, 5].contains(&tone_index) {
                continue;
            }
            for (policy_index, policy) in [TonePolicy::A, TonePolicy::B].into_iter().enumerate() {
                if policy_index == 1 && (row.host[0] == row.host[1] || tone == "None") {
                    continue;
                }
                let host = row.host[policy_index];
                let lower_canonical = glyphs.word(row.spelling, host, tone, Nfc);
                lowercase.insert(lower_canonical.clone());
                let analysis = analyze(&lower_canonical);
                if analysis.status() != SyllableStatus::CompleteValid
                    || analysis.structure() != Some(&row.structure)
                    || analysis.tone_target(policy, StrictStructure) != Some(host)
                {
                    let rime = row
                        .spelling
                        .char_indices()
                        .nth(row.structure.onset.end)
                        .unwrap()
                        .0;
                    failures_by_rime.entry(&row.spelling[rime..]).or_default()[0] += 1;
                    failed_stems.insert(row.spelling);
                    fail(&mut failures, &|| {
                        eprintln!(
                            "structure {lower_canonical}: expected {:?} target {host}, got {analysis:?}",
                            row.structure
                        )
                    });
                }
                for spelling in [row.spelling, uppercase.as_str()] {
                    with_case.insert(glyphs.word(spelling, host, tone, Nfc));
                    let nfc_source = glyphs.word(spelling, host, "None", Nfc);
                    let nfd_source = glyphs.word(spelling, host, "None", Nfd);
                    let stem_len = spelling.graphemes(true).count();
                    let early_allowed = tone != "None" && row.structure.coda.len() == 1 && {
                        let (last_offset, _) =
                            row.spelling.grapheme_indices(true).next_back().unwrap();
                        by_spelling
                            .get(&row.spelling[..last_offset])
                            .is_some_and(|prefix| prefix.host[policy_index] == host)
                    };
                    let plain_outputs = [nfc_source.as_str(), nfd_source.as_str()].map(prefixes);
                    for input in [nfc_source.as_str(), nfd_source.as_str()]
                        .into_iter()
                        .take(if nfc_source == nfd_source { 1 } else { 2 })
                    {
                        // This feed encodes each stem glyph as a Text event, not
                        // an import that bypasses method decoding. Two literal
                        // `o` events are a Telex shape command; an escape to
                        // `oo` would also lock out the subsequent tone key.
                        let telex_stem_collision = row.spelling.contains("oo");
                        for (output, policy_validation) in [
                            (Nfc, StrictStructure),
                            (Nfd, FreeMarking),
                            (Nfd, StrictStructure),
                            (Nfc, FreeMarking),
                        ] {
                            let expected = glyphs.word(spelling, host, tone, output);
                            let toned = prefixes(&expected);
                            let untoned = &plain_outputs[usize::from(output == Nfd)];
                            for (method_idx, (method, key)) in
                                [(InputMethod::Telex, telex), (InputMethod::Vni, vni)]
                                    .into_iter()
                                    .enumerate()
                            {
                                if method == InputMethod::Telex && telex_stem_collision {
                                    telex_stem_collisions += 1;
                                    continue;
                                }
                                for early in [false, true]
                                    .into_iter()
                                    .take(1 + usize::from(early_allowed))
                                {
                                    let offset = if early {
                                        input.grapheme_indices(true).next_back().unwrap().0
                                    } else {
                                        input.len()
                                    };
                                    let raw = [&input[..offset], key, &input[offset..]].concat();
                                    let signature = (
                                        raw.clone(),
                                        policy_index,
                                        output == Nfd,
                                        policy_validation == StrictStructure,
                                    );
                                    assert!(
                                        scenarios[method_idx].insert(signature),
                                        "duplicate {method:?} scenario: {raw:?}"
                                    );
                                    distinct_inputs[method_idx].insert(raw.clone());
                                    counts[method_idx] += 1;
                                    let options = Options {
                                        input_method: method,
                                        output_normalization: output,
                                        tone_policy: policy,
                                        validation: policy_validation,
                                        ..Options::default()
                                    };
                                    let (count, good) = check_trace(
                                        &raw,
                                        options,
                                        untoned,
                                        &toned,
                                        stem_len - usize::from(early),
                                    );
                                    events[method_idx] += count;
                                    if !good {
                                        let rime = row
                                            .spelling
                                            .char_indices()
                                            .nth(row.structure.onset.end)
                                            .unwrap()
                                            .0;
                                        failures_by_rime
                                            .entry(&row.spelling[rime..])
                                            .or_default()[method_idx + 1] += 1;
                                        failed_stems.insert(row.spelling);
                                        fail(&mut failures, &|| {
                                            eprintln!(
                                                "{method:?} {raw:?} {policy:?} {policy_validation:?} {output:?}: expected transition to {expected:?}"
                                            )
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "M4 corpus: skeletons={} unique_lowercase_nfc={} unique_cased_nfc={} scenarios_telex={} scenarios_vni={} events_telex={} events_vni={} mismatches={failures}",
        skeletons.len(),
        lowercase.len(),
        with_case.len(),
        counts[0],
        counts[1],
        events[0],
        events[1]
    );
    eprintln!(
        "M4 corpus distinct inputs: telex={} vni={} (settings excluded)",
        distinct_inputs[0].len(),
        distinct_inputs[1].len()
    );
    eprintln!(
        "M4 corpus stem-feed exclusions: {telex_stem_collisions} Telex cases with literal oo"
    );
    if failures != 0 {
        eprintln!(
            "M4 mismatch breakdown: {} stems; [analyze, Telex, VNI] by written rime",
            failed_stems.len()
        );
        for (rime, counts) in failures_by_rime {
            eprintln!("  {rime}: {counts:?}");
        }
    }
    assert_eq!(failures, 0, "independent corpus mismatches");
}

#[test]
fn independently_authored_syllables_and_generated_method_scenarios() {
    // Pin the frozen dataset, not just a floor: deleting a quarter of the rows
    // would otherwise still pass the previous minimum thresholds.
    assert_eq!(
        fnv1a64(TABLE.as_bytes()),
        FROZEN_DATASET_FNV1A64,
        "the frozen corpus bytes changed; update provenance, counts and this pin together"
    );
    assert_eq!(
        TABLE.len(),
        FROZEN_DATASET_BYTES,
        "frozen corpus byte length"
    );
    assert_eq!(
        fnv1a64(SUPPLEMENT.as_bytes()),
        SUPPLEMENT_FNV1A64,
        "the supplemental corpus bytes changed; update provenance, counts and this pin together"
    );
    assert_eq!(
        SUPPLEMENT.len(),
        SUPPLEMENT_BYTES,
        "supplemental corpus byte length"
    );
    let glyphs = Glyphs::load();
    let mut base_rows = rows(TABLE);
    let mut coverage = Coverage::default();
    check_stem_feeds(&glyphs, &base_rows, &mut coverage);
    assert_eq!(
        coverage.skeletons.len(),
        2_946,
        "frozen corpus skeleton count"
    );
    assert_eq!(
        coverage.lowercase.len(),
        13_804,
        "distinct lowercase NFC spellings"
    );
    assert_eq!(
        coverage.with_case.len(),
        27_608,
        "distinct case-sensitive NFC spellings"
    );
    assert_eq!(
        coverage.method_counts(),
        [199_880, 199_976, 49_530, 49_554],
        "distinct scenarios and raw sequences per method"
    );

    let baseline = base_rows.len();
    base_rows.extend(rows(SUPPLEMENT));
    let mut supplemental = Coverage::default();
    check_stem_feeds(&glyphs, &base_rows[baseline..], &mut supplemental);
    assert_eq!(supplemental.skeletons.len(), 18, "supplemental skeletons");
    assert_eq!(
        supplemental.lowercase.len(),
        103,
        "supplemental lowercase NFC"
    );
    assert_eq!(supplemental.method_counts(), [1_080, 1_080, 240, 240]);
    assert!(coverage.skeletons.is_disjoint(&supplemental.skeletons));
    coverage.skeletons.extend(supplemental.skeletons);
    coverage.lowercase.extend(supplemental.lowercase);
    coverage.with_case.extend(supplemental.with_case);
    for (existing, additional) in coverage.scenarios.iter_mut().zip(supplemental.scenarios) {
        assert!(existing.is_disjoint(&additional));
        existing.extend(additional);
    }
    for (existing, additional) in coverage
        .distinct_inputs
        .iter_mut()
        .zip(supplemental.distinct_inputs)
    {
        assert!(existing.is_disjoint(&additional));
        existing.extend(additional);
    }
    assert_eq!(coverage.skeletons.len(), 2_964, "combined skeletons");
    assert_eq!(coverage.lowercase.len(), 13_907, "combined lowercase NFC");
    assert_eq!(
        coverage.with_case.len(),
        27_814,
        "combined case-sensitive NFC"
    );
    assert_eq!(coverage.method_counts(), [200_960, 201_056, 49_770, 49_794]);
    m4_paths::check(&glyphs, &base_rows, &mut coverage);
    assert_eq!(coverage.method_counts(), [214_336, 214_432, 62_609, 62_633]);
    eprintln!(
        "M4 combined: skeletons={} lowercase_nfc={} cased_nfc={} [scenario_telex, scenario_vni, raw_telex, raw_vni]={:?}",
        coverage.skeletons.len(),
        coverage.lowercase.len(),
        coverage.with_case.len(),
        coverage.method_counts()
    );
}

#[test]
fn d029_horn_examples_extend_frozen_positive_coverage() {
    let additions = rows(include_str!(
        "../../../tests/fixtures/corpus/m4-v1-horn.tsv"
    ));
    let frozen: HashSet<_> = rows(TABLE)
        .into_iter()
        .chain(rows(SUPPLEMENT))
        .map(|row| row.spelling)
        .collect();
    assert!(additions.iter().all(|row| !frozen.contains(row.spelling)));
    let mut coverage = Coverage::default();
    check_stem_feeds(&Glyphs::load(), &additions, &mut coverage);
    assert_eq!(
        coverage.skeletons,
        HashSet::from(["bưm", "bưn", "hưm", "ưm"])
    );
    assert_eq!(coverage.lowercase.len(), 24);
}

#[test]
fn v1_finite_profile_calls_product_for_every_independent_positive() {
    let independent = rows(V1_PROFILE);
    assert_eq!(independent.len(), 3_460);
    let mut coverage = Coverage::default();
    check_stem_feeds(&Glyphs::load(), &independent, &mut coverage);
    assert_eq!(coverage.skeletons.len(), 3_460);
    assert_eq!(coverage.lowercase.len(), 16_024);
}

#[test]
fn v1_analyzer_accepts_no_complete_skeleton_outside_the_written_profile() {
    // Deliberately broader than the profile, not a transcription of the
    // licensed rime rows. The public analyzer has a 1..=3 vowel-run bound
    // after applying the reserved qu / shared gi paths. Its complete matches
    // also require a known written onset and an exact coda. The first-vowel
    // scan means the same skeleton can be proposed by more than one onset
    // spelling; compare deduplicated sets, not derivation counts.
    const ONSETS: &[&str] = &[
        "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
        "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
    ];
    const VOWELS: [char; 12] = ['a', 'ă', 'â', 'e', 'ê', 'i', 'o', 'ô', 'ơ', 'u', 'ư', 'y'];
    const CODAS: [&str; 9] = ["", "m", "n", "ng", "nh", "p", "t", "c", "ch"];
    let expected: std::collections::BTreeSet<_> = rows(V1_PROFILE)
        .into_iter()
        .map(|row| row.spelling)
        .collect();
    let glyphs = Glyphs::load();
    let checked_probe = |vowel: char| {
        let mut utf8 = [0; 4];
        glyphs
            .render_glyph(vowel.encode_utf8(&mut utf8), "Acute", Normalization::Nfc)
            .to_owned()
    };
    let acute = VOWELS.map(checked_probe);
    let mut accepted = std::collections::BTreeSet::new();
    let mut derivations = 0;
    for (i, a) in VOWELS.into_iter().enumerate() {
        for b in [None].into_iter().chain(VOWELS.into_iter().map(Some)) {
            for c in [None].into_iter().chain(VOWELS.into_iter().map(Some)) {
                if b.is_none() && c.is_some() {
                    continue;
                }
                for onset in ONSETS {
                    for coda in CODAS {
                        // Complete matching uses the tone category, not its
                        // imported position. The first vowel of this run is
                        // not the reserved u / shared i. The forward lane
                        // separately checks canonical A/B hosts and both
                        // acute and dot-below checked forms.
                        let mut probe = String::from(*onset);
                        let checked = matches!(coda, "p" | "t" | "c" | "ch");
                        if checked {
                            probe.push_str(&acute[i]);
                        } else {
                            probe.push(a);
                        }
                        probe.extend(b);
                        probe.extend(c);
                        probe.push_str(coda);
                        derivations += 1;
                        if analyze(&probe).status() == SyllableStatus::CompleteValid {
                            let mut skeleton = String::from(*onset);
                            skeleton.push(a);
                            skeleton.extend(b);
                            skeleton.extend(c);
                            skeleton.push_str(coda);
                            accepted.insert(skeleton);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(derivations, 474_768);
    let extra: Vec<_> = accepted
        .iter()
        .map(String::as_str)
        .filter(|s| !expected.contains(s))
        .collect();
    let missing: Vec<_> = expected
        .iter()
        .filter(|s| !accepted.contains(**s))
        .collect();
    eprintln!(
        "V1 reverse: derivations={derivations} accepted={} expected={} parser_only={} profile_only={}",
        accepted.len(),
        expected.len(),
        extra.len(),
        missing.len()
    );
    if !extra.is_empty() {
        eprintln!("V1 reverse parser-only skeletons: {}", extra.join(" "));
    }
    assert!(
        extra.is_empty() && missing.is_empty(),
        "reverse V1 conformance: {} parser-only (first 12: {:?}), {} profile-only (first 12: {:?})",
        extra.len(),
        &extra[..extra.len().min(12)],
        missing.len(),
        &missing[..missing.len().min(12)]
    );
}

/// FNV-1a over the fixture bytes: dependency-free, stable, and used only to
/// detect silent edits to the frozen test data.
fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
