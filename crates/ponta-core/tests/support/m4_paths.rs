//! Authored ASCII key templates, independent of engine decoding and analysis.
use super::{
    Coverage, Decision, Engine, Event, Glyphs, InputMethod, Normalization, Options, Row, TONES,
    TonePolicy, ValidationPolicy,
};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
struct Key {
    ascii: u8,
    // What this key does to the independently constructed untoned surface.
    edit: Edit,
}

#[derive(Clone, Copy)]
enum Edit {
    Append(char),
    Last(char),
    Pair,
}

impl Key {
    fn append(ch: char) -> Self {
        assert!(ch.is_ascii_lowercase());
        Self {
            ascii: ch as u8,
            edit: Edit::Append(ch),
        }
    }

    fn apply(self, surface: &mut Vec<char>) {
        match self.edit {
            Edit::Append(ch) => surface.push(ch),
            Edit::Last(ch) => *surface.last_mut().unwrap() = ch,
            Edit::Pair => {
                let len = surface.len();
                surface[len - 2..].copy_from_slice(&['ư', 'ơ']);
            }
        }
    }
}

fn keys(stem: &str, method: usize, incremental: bool) -> Option<Vec<Key>> {
    // A solitary horn on the second glyph of `uo` is not expressible by
    // typing the plain pair and then a horn key. Import tests cover that rime.
    // Adjacent literal `oo` in Telex is a doubling command, not two vowels.
    if stem.contains("uơ") && !stem.starts_with("quơ") || method == 0 && stem.contains("oo") {
        return None;
    }
    let mut result = Vec::new();
    let mut text = stem.chars().peekable();
    while let Some(ch) = text.next() {
        if ch == 'ư' && text.peek() == Some(&'ơ') {
            text.next();
            let ascii = b"w7"[method];
            result.push(Key::append('u'));
            if incremental {
                result.push(Key {
                    ascii,
                    edit: Edit::Last('ư'),
                });
            }
            result.push(Key::append('o'));
            result.push(Key {
                ascii,
                edit: Edit::Pair,
            });
            continue;
        }
        let (base, command) = match ch {
            'ă' => ('a', b"w8"),
            'â' => ('a', b"a6"),
            'ê' => ('e', b"e6"),
            'ô' => ('o', b"o6"),
            'ơ' => ('o', b"w7"),
            'ư' => ('u', b"w7"),
            'đ' => ('d', b"d9"),
            _ => {
                result.push(Key::append(ch));
                continue;
            }
        };
        result.push(Key::append(base));
        result.push(Key {
            ascii: command[method],
            edit: Edit::Last(ch),
        });
    }
    Some(result)
}

fn trace(
    glyphs: &Glyphs,
    lane: &[Key],
    tone: (&str, &str),
    hosts: (usize, &[usize]),
) -> (String, Vec<String>) {
    let mut raw = String::new();
    let mut expected = Vec::new();
    let mut surface = Vec::new();
    let norm = Normalization::Nfc;
    let (tone_at, host_by_coda_prefix) = hosts;
    let untoned = |surface: &[char]| surface.iter().collect::<String>();
    for (index, key) in lane.iter().enumerate() {
        raw.push(char::from(key.ascii));
        key.apply(&mut surface);
        let count = index + 1;
        if count <= tone_at || tone.0 == "None" {
            expected.push(glyphs.word(&untoned(&surface), 0, "None", norm));
        } else {
            expected.push(glyphs.word(
                &untoned(&surface),
                host_by_coda_prefix[count - tone_at],
                tone.0,
                norm,
            ));
        }
        if count == tone_at && tone.0 != "None" {
            raw.push_str(tone.1);
            expected.push(glyphs.word(&untoned(&surface), host_by_coda_prefix[0], tone.0, norm));
        }
    }
    (raw, expected)
}

fn check_trace(raw: &str, expected: &[String], options: Options) {
    assert_eq!(raw.len(), expected.len());
    let mut engine = Engine::new(options);
    let mut previous = "";
    for (index, visible) in expected.iter().enumerate() {
        let step = engine.handle(Event::Text(&raw[index..index + 1])).unwrap();
        let snapshot = engine.snapshot();
        let detail = (raw, options, index);
        assert_eq!(step.composition, *visible, "{detail:?}");
        assert_eq!(step.previous_composition, previous, "{detail:?}");
        assert_eq!(step.previous_revision, index as u64, "{detail:?}");
        assert_eq!(step.revision, index as u64 + 1, "{detail:?}");
        assert_eq!(step.decision, Decision::Consumed, "{detail:?}");
        assert_eq!(step.committed, None, "{detail:?}");
        assert_eq!(snapshot.composition, *visible, "{detail:?}");
        assert_eq!(snapshot.raw, raw[..=index], "{detail:?}");
        assert_eq!(snapshot.revision, step.revision, "{detail:?}");
        assert_eq!(snapshot.options, options, "{detail:?}");
        previous = visible;
    }
    let committed = engine.handle(Event::Commit).unwrap();
    let after = engine.snapshot();
    let detail = (raw, options);
    assert_eq!(committed.committed.as_deref(), Some(previous), "{detail:?}");
    assert_eq!(committed.previous_composition, previous, "{detail:?}");
    assert_eq!(committed.previous_revision, raw.len() as u64, "{detail:?}");
    assert_eq!(committed.revision, raw.len() as u64 + 1, "{detail:?}");
    assert_eq!(committed.decision, Decision::Consumed, "{detail:?}");
    assert!(committed.composition.is_empty(), "{detail:?}");
    assert!(
        after.composition.is_empty() && after.raw.is_empty(),
        "{detail:?}"
    );
    assert_eq!(after.revision, committed.revision, "{detail:?}");
    assert_eq!(after.options, options, "{detail:?}");
}

// These small scripts pin the reverse tone/shape order, rather than
// inferring legal pre-shape hosts for every authored spelling.
const TONE_FIRST: [(&str, &str, &[&str]); 4] = [
    ("ese", "e16", &["e", "é", "ế"]),
    ("ofo", "o26", &["o", "ò", "ồ"]),
    ("urw", "u37", &["u", "ủ", "ử"]),
    ("caswn", "ca18n", &["c", "ca", "cá", "cắ", "cắn"]),
];

pub(super) fn check(glyphs: &Glyphs, rows: &[Row<'_>], coverage: &mut Coverage<'_>) {
    let table: HashMap<_, _> = rows.iter().map(|row| (row.spelling, row)).collect();
    let mut paths: [HashSet<String>; 2] = Default::default();
    let mut seen: [HashSet<super::Scenario>; 2] = Default::default();
    let mut new_scenarios = [0; 2];
    let mut new_raw = [0; 2];
    let mut events = [0; 2];
    for row in rows {
        let coda_len = row.structure.coda.len();
        // Codas are ASCII; each contributes one key and one glyph.
        let vowel_end = row.spelling.len() - coda_len;
        if coda_len == 0 && row.spelling.is_ascii() {
            continue; // no shape and no coda-order branch beyond the stem feed
        }
        for (method, input_method) in [InputMethod::Telex, InputMethod::Vni]
            .into_iter()
            .enumerate()
        {
            for incremental in [false, true]
                .into_iter()
                .take(if row.spelling.contains("ươ") { 2 } else { 1 })
            {
                let Some(keys) = keys(row.spelling, method, incremental) else {
                    continue;
                };
                for (tone_index, &(name, telex, vni)) in TONES.iter().enumerate() {
                    if row.checked && !matches!(tone_index, 1 | 5) {
                        continue;
                    }
                    for coda_prefix in 0..=coda_len {
                        if coda_prefix == coda_len && row.spelling.is_ascii() {
                            continue; // identical ASCII late feed already exercised
                        }
                        if name == "None" && coda_prefix != coda_len {
                            continue;
                        }
                        // Require an independently authored, tone-eligible host at
                        // *every* unfinished coda position, never query the engine.
                        let host_rows: Option<Vec<_>> = (coda_prefix..=coda_len)
                            .map(|n| {
                                table
                                    .get(&row.spelling[..vowel_end + n])
                                    .copied()
                                    .filter(|r| !r.checked || matches!(tone_index, 1 | 5))
                            })
                            .collect();
                        let Some(host_rows) = host_rows else { continue };
                        for (policy, tone_policy) in
                            [TonePolicy::A, TonePolicy::B].into_iter().enumerate()
                        {
                            if policy == 1
                                && (name == "None"
                                    || host_rows.iter().all(|r| r.host[0] == r.host[1]))
                            {
                                continue;
                            }
                            let hosts: Vec<_> = host_rows.iter().map(|r| r.host[policy]).collect();
                            let (raw, expected) = trace(
                                glyphs,
                                &keys,
                                (name, [telex, vni][method]),
                                (keys.len() - coda_len + coda_prefix, &hosts),
                            );
                            let options = Options {
                                input_method,
                                tone_policy,
                                output_normalization: Normalization::Nfc,
                                validation: ValidationPolicy::StrictStructure,
                                ..Options::default()
                            };
                            assert_eq!(
                                expected.last().unwrap(),
                                &glyphs.word(
                                    row.spelling,
                                    row.host[policy],
                                    name,
                                    Normalization::Nfc
                                ),
                                "template must end at its authored spelling: {raw:?}"
                            );
                            let signature = (raw.clone(), policy, false, true);
                            assert!(
                                seen[method].insert(signature.clone()),
                                "duplicate generated path: {options:?} {raw:?}"
                            );
                            paths[method].insert(raw.clone());
                            let is_new = coverage.scenarios[method].insert(signature);
                            // A previously exercised exact input/options pair must
                            // agree with this independent oracle as well.
                            check_trace(&raw, &expected, options);
                            new_raw[method] +=
                                usize::from(coverage.distinct_inputs[method].insert(raw));
                            new_scenarios[method] += usize::from(is_new);
                            events[method] += expected.len() + 1;
                        }
                    }
                }
            }
        }
    }
    for (telex, vni) in [
        ("ddawngj", "d9a8ng5"),     // stroke and breve
        ("truowngf", "truo7ng2"),   // joint horn
        ("truwowngf", "tru7o7ng2"), // incremental horn
        ("hoasng", "hoa1ng"),       // tone before both coda letters
        ("hoansg", "hoan1g"),       // tone between coda letters
        ("tieengs", "tie6ng1"),     // tone after both coda letters
    ] {
        assert!(paths[0].contains(telex), "missing Telex path: {telex}");
        assert!(paths[1].contains(vni), "missing VNI path: {vni}");
    }
    // The same raw early-tone path exercises both open hosts before closure.
    for (method, raw) in ["hoasng", "hoa1ng"].into_iter().enumerate() {
        assert!(seen[method].contains(&(raw.into(), 0, false, true)));
        assert!(seen[method].contains(&(raw.into(), 1, false, true)));
    }
    let raw_counts = paths.each_ref().map(HashSet::len);
    let scenario_counts = seen.each_ref().map(HashSet::len);
    assert_eq!(raw_counts, [14_538; 2], "generated raw strings");
    assert_eq!(scenario_counts, [15_075; 2], "generated scenarios");
    assert_eq!(
        new_raw, [12_835; 2],
        "non-overlapping generated raw strings"
    );
    assert_eq!(
        new_scenarios, [13_372; 2],
        "non-overlapping generated scenarios"
    );
    assert_eq!(events, [101_093; 2], "generated events including commits");
    eprintln!(
        "M4 ASCII paths: raw={raw_counts:?} scenarios={scenario_counts:?} new_raw={new_raw:?} new_scenarios={new_scenarios:?} events={events:?}"
    );

    for (telex, vni, visible) in TONE_FIRST {
        let expected: Vec<_> = visible.iter().map(|text| (*text).into()).collect();
        for (method, (input_method, raw)) in [(InputMethod::Telex, telex), (InputMethod::Vni, vni)]
            .into_iter()
            .enumerate()
        {
            let options = Options {
                input_method,
                tone_policy: TonePolicy::A,
                output_normalization: Normalization::Nfc,
                validation: ValidationPolicy::StrictStructure,
                ..Options::default()
            };
            check_trace(raw, &expected, options);
            assert!(coverage.distinct_inputs[method].insert(raw.into()));
            assert!(coverage.scenarios[method].insert((raw.into(), 0, false, true)));
        }
    }
}
