//! Structural analysis and tone-target selection for one owned unit.
//!
//! The tables are spelling rules, not a lexicon. See `docs/ORTHOGRAPHY.md`
//! for their provenance, scope, and treatment of provisional shapes.

mod tables;

use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

use crate::unicode::{Diacritic, Tone, VietnameseGlyph, VowelBase};
use tables::{ONSETS, RIMES, Rime};

// Keep the same ceiling as the composition contract (D-007).
const MAX_EGCS: usize = 256;

/// Progress of a syllable under structural validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyllableStatus {
    CompleteValid,
    PrefixPossible,
    Invalid,
}

/// Placement convention for open `oa`, `oe` and `uy`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TonePolicy {
    #[default]
    A,
    B,
}

/// Eligibility policy for a mark in the owned unit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ValidationPolicy {
    #[default]
    FreeMarking,
    StrictStructure,
}

/// Structural parts indexed by extended grapheme cluster, not byte offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    pub onset: Range<usize>,
    pub medial: Option<usize>,
    pub nucleus: Range<usize>,
    pub coda: Range<usize>,
}

/// Read-only structural result for one owned unit. Does not retain the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analysis {
    status: SyllableStatus,
    structure: Option<Syllable>,
    targets: [Option<usize>; 2],
    free_fallback: Option<usize>,
}

impl Analysis {
    fn new(status: SyllableStatus) -> Self {
        Self {
            status,
            structure: None,
            targets: [None; 2],
            free_fallback: None,
        }
    }

    pub fn status(&self) -> SyllableStatus {
        self.status
    }

    /// Returns the shared ranges if the viable analyses agree and a nucleus is present.
    pub fn structure(&self) -> Option<&Syllable> {
        self.structure.as_ref()
    }

    /// Returns an EGC index, not a rewrite or permission to commit. Strict
    /// structure permits an explicit mark on a recoverable prefix, but not
    /// the single-vowel fallback available to free marking on invalid units.
    pub fn tone_target(&self, policy: TonePolicy, validation: ValidationPolicy) -> Option<usize> {
        if self.status == SyllableStatus::Invalid && validation == ValidationPolicy::FreeMarking {
            return self.free_fallback;
        }
        self.targets[match policy {
            TonePolicy::A => 0,
            TonePolicy::B => 1,
        }]
    }
}

/// Analyze a single owned unit without changing its spelling or moving a tone.
/// Unsupported EGCs, multiple supplied tones, and over-limit units authorize
/// no target even in free marking.
pub fn analyze(text: &str) -> Analysis {
    let Some(unit) = Unit::parse(text) else {
        return Analysis::new(SyllableStatus::Invalid);
    };
    unit.analyze()
}

struct Unit {
    // One lowercase, tone-free scalar per recognized EGC. Kept only locally.
    letters: Vec<char>,
    tone: Tone,
}

impl Unit {
    fn parse(text: &str) -> Option<Self> {
        let mut letters = Vec::new();
        let mut tone = Tone::None;
        for egc in text.graphemes(true) {
            if letters.len() == MAX_EGCS {
                return None;
            }
            let letter = match VietnameseGlyph::parse(egc) {
                Some(VietnameseGlyph::Vowel(vowel)) => {
                    if vowel.tone() != Tone::None {
                        if tone != Tone::None {
                            return None;
                        }
                        tone = vowel.tone();
                    }
                    match (vowel.base(), vowel.diacritic()) {
                        (VowelBase::A, Diacritic::Breve) => 'ă',
                        (VowelBase::A, Diacritic::Circumflex) => 'â',
                        (VowelBase::E, Diacritic::Circumflex) => 'ê',
                        (VowelBase::O, Diacritic::Circumflex) => 'ô',
                        (VowelBase::O, Diacritic::Horn) => 'ơ',
                        (VowelBase::U, Diacritic::Horn) => 'ư',
                        (VowelBase::A, _) => 'a',
                        (VowelBase::E, _) => 'e',
                        (VowelBase::I, _) => 'i',
                        (VowelBase::O, _) => 'o',
                        (VowelBase::U, _) => 'u',
                        (VowelBase::Y, _) => 'y',
                    }
                }
                Some(VietnameseGlyph::DStroke(_)) => 'đ',
                None => match egc.as_bytes() {
                    [ascii] if ascii.is_ascii_alphabetic() => {
                        char::from(ascii.to_ascii_lowercase())
                    }
                    _ => return None,
                },
            };
            letters.push(letter);
        }
        Some(Self { letters, tone })
    }

    fn analyze(&self) -> Analysis {
        let mut result = Analysis::new(SyllableStatus::Invalid);
        let letters = self.letters.as_slice();
        let first_vowel = letters.iter().position(|&ch| is_vowel(ch));
        let Some(mut start) = first_vowel else {
            let onset: String = letters.iter().collect();
            if onset == "q" || (!onset.is_empty() && ONSETS.contains(&onset.as_str())) {
                result.status = SyllableStatus::PrefixPossible;
            }
            return result;
        };

        let qu = letters.starts_with(&['q', 'u']);
        let gi = matches!(letters, ['g', 'i', next, ..] if is_vowel(*next));
        if qu || gi {
            start = 2;
        }
        // Free marking never uses the reserved u of qu (including a shaped
        // u in a malformed attempt at this glide).
        let mut eligible = letters.iter().enumerate().filter(|&(index, &ch)| {
            is_vowel(ch)
                && !(index == 1 && letters[0] == 'q' && base(ch) == 'u')
                && !(gi && index == 1)
        });
        if let (Some((index, _)), None) = (eligible.next(), eligible.next()) {
            result.free_fallback = Some(index);
        }

        if qu && start == letters.len() && self.tone == Tone::None {
            return Analysis::new(SyllableStatus::PrefixPossible);
        }
        let end = start
            + letters[start..]
                .iter()
                .take_while(|&&ch| is_vowel(ch))
                .count();
        if start == end || end - start > 3 || letters.len() - end > 2 || start > 3 {
            return result;
        }
        let onset_end = if qu { 1 } else { start };
        let onset: String = letters[..onset_end].iter().collect();
        if !(qu || gi || ONSETS.contains(&onset.as_str())) {
            return result;
        }
        let vowels = &letters[start..end];
        let tail = &letters[end..];
        let mut best = None;
        for &rime in RIMES {
            if !rime.allows_onset(&onset, qu) {
                continue;
            }
            let mut expected = rime.vowels.chars();
            let mut shaped = true;
            let mut matched = true;
            for &actual in vowels {
                match expected.next() {
                    Some(ch) if ch == actual => {}
                    Some(ch) if base(ch) == actual => shaped = false,
                    _ => {
                        matched = false;
                        break;
                    }
                }
            }
            if !matched {
                continue;
            }
            let full_nucleus = expected.next().is_none();
            if !full_nucleus && !tail.is_empty() {
                continue;
            }
            for &coda in rime.codas {
                if !rime.allows_medial_with_coda(&onset, coda) {
                    continue;
                }
                if coda.len() < tail.len() || !coda.chars().zip(tail).all(|(c, &typed)| c == typed)
                {
                    continue;
                }
                let complete = shaped
                    && full_nucleus
                    && coda.len() == tail.len()
                    && (!matches!(coda, "p" | "t" | "c" | "ch")
                        || matches!(self.tone, Tone::Acute | Tone::DotBelow));
                let count = end - start;
                let medial = if qu {
                    Some(1)
                } else {
                    rime.medial.then_some(start)
                };
                let nucleus_start = start + usize::from(rime.medial);
                let targets = rime
                    .hosts(coda)
                    .map(|host| (host < count).then_some(start + host));
                let structure = (nucleus_start < end).then_some(Syllable {
                    onset: 0..onset_end,
                    medial,
                    nucleus: nucleus_start..end,
                    coda: end..letters.len(),
                });
                merge_candidate(
                    &mut best,
                    Candidate {
                        complete,
                        structure,
                        targets,
                    },
                );
            }
        }
        if let Some(found) = best {
            result = Analysis {
                status: if found.complete {
                    SyllableStatus::CompleteValid
                } else {
                    SyllableStatus::PrefixPossible
                },
                structure: found.structure,
                targets: found.targets,
                free_fallback: None,
            };
        }
        result
    }
}

struct Candidate {
    complete: bool,
    structure: Option<Syllable>,
    targets: [Option<usize>; 2],
}

// Within the winning rank, an absent or conflicting host is a veto, not a
// reason to fall back. Hypothetical extensions cannot override an exact match.
fn merge_candidate(best: &mut Option<Candidate>, candidate: Candidate) {
    match best {
        Some(found) if found.complete == candidate.complete => {
            if found.structure != candidate.structure {
                found.structure = None;
            }
            for (saved, next) in found.targets.iter_mut().zip(candidate.targets) {
                if *saved != next {
                    *saved = None;
                }
            }
        }
        Some(found) if found.complete => {}
        _ => *best = Some(candidate),
    }
}

fn is_vowel(ch: char) -> bool {
    matches!(base(ch), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn base(ch: char) -> char {
    match ch {
        'ă' | 'â' => 'a',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        _ => ch,
    }
}

impl Rime {
    fn allows_onset(self, onset: &str, qu: bool) -> bool {
        let first = self.vowels.chars().next().expect("nonempty rime row");
        // A single i (qui, quít) is allowed, not a second vowel after it.
        if qu && (self.medial || base(first) == 'u' || (first == 'i' && self.vowels != "i")) {
            return false;
        }
        let front = matches!(first, 'e' | 'ê' | 'i' | 'y');
        let spelling = match onset {
            "c" => !front && !self.medial, // /kw/ is written with qu
            "ng" => !front,
            "g" => !front || first == 'i', // bare gi/gì and gi before a coda
            "k" => front,
            "gh" | "ngh" => matches!(first, 'e' | 'ê' | 'i'),
            "gi" => first != 'i', // do not accept doubled i in the onset spelling
            _ => true,
        };
        spelling && self.scope.allows(onset)
    }
}
