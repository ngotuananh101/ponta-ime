//! Vietnamese vowel/glyph model and normalization of owned text.
//!
//! M1 scope only: Unicode-level representation of the Vietnamese vowels
//! (`a e i o u y` with breve/circumflex/horn and the six tones), the
//! independent `đ`/`Đ` letter, and NFC/NFD rendering. This module knows
//! nothing about Telex/VNI input, syllables, tone placement or word validity.
//!
//! Two different notions must not be conflated:
//!
//! * Unicode validity: every combining mark that has a canonical composition
//!   can be parsed if it forms one of the supported vowel shapes.
//! * Vietnamese orthography: which shapes are phonologically possible is M2
//!   work; M1 only exposes shapes that exist as precomposed characters.
//!
//! `normalize_vietnamese` rewrites *only* complete UAX #29 extended grapheme
//! clusters that parse as one supported glyph. Every other byte sequence is
//! copied verbatim, in both normalization modes.

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// Normalization form used when rendering a glyph owned by the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Normalization {
    /// Canonically composed form (default). Supported Vietnamese vowels are
    /// single precomposed scalars in this form.
    #[default]
    Nfc,
    /// Canonical decomposition.
    Nfd,
}

/// Letter case of one glyph. Case is stored per glyph; there is no
/// lowercase-then-guess round-trip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LetterCase {
    /// Lowercase letter.
    Lower,
    /// Uppercase letter.
    Upper,
}

/// Base Latin vowel letter, independent of diacritics and tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VowelBase {
    /// `a`
    A,
    /// `e`
    E,
    /// `i`
    I,
    /// `o`
    O,
    /// `u`
    U,
    /// `y`
    Y,
}

/// Diacritic (shape modifier) above/around a vowel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Diacritic {
    /// No diacritic.
    None,
    /// Breve, as in `ă`.
    Breve,
    /// Circumflex, as in `â`, `ê`, `ô`.
    Circumflex,
    /// Horn, as in `ơ`, `ư`.
    Horn,
}

/// Tone mark carried by a vowel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    /// Ngang (no tone mark).
    None,
    /// Sắc.
    Acute,
    /// Huyền.
    Grave,
    /// Hỏi.
    HookAbove,
    /// Ngã.
    Tilde,
    /// Nặng.
    DotBelow,
}

/// One supported and precomposed Vietnamese vowel scalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GlyphEntry {
    base: VowelBase,
    diacritic: Diacritic,
    tone: Tone,
    lower: &'static str,
    upper: &'static str,
}

const GLYPH_TABLE: [GlyphEntry; 72] = [
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::None,
        tone: Tone::None,
        lower: "a",
        upper: "A",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::None,
        tone: Tone::Acute,
        lower: "\u{00E1}",
        upper: "\u{00C1}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::None,
        tone: Tone::Grave,
        lower: "\u{00E0}",
        upper: "\u{00C0}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::None,
        tone: Tone::HookAbove,
        lower: "\u{1EA3}",
        upper: "\u{1EA2}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::None,
        tone: Tone::Tilde,
        lower: "\u{00E3}",
        upper: "\u{00C3}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::None,
        tone: Tone::DotBelow,
        lower: "\u{1EA1}",
        upper: "\u{1EA0}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Breve,
        tone: Tone::None,
        lower: "\u{0103}",
        upper: "\u{0102}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Breve,
        tone: Tone::Acute,
        lower: "\u{1EAF}",
        upper: "\u{1EAE}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Breve,
        tone: Tone::Grave,
        lower: "\u{1EB1}",
        upper: "\u{1EB0}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Breve,
        tone: Tone::HookAbove,
        lower: "\u{1EB3}",
        upper: "\u{1EB2}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Breve,
        tone: Tone::Tilde,
        lower: "\u{1EB5}",
        upper: "\u{1EB4}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Breve,
        tone: Tone::DotBelow,
        lower: "\u{1EB7}",
        upper: "\u{1EB6}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Circumflex,
        tone: Tone::None,
        lower: "\u{00E2}",
        upper: "\u{00C2}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Acute,
        lower: "\u{1EA5}",
        upper: "\u{1EA4}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Grave,
        lower: "\u{1EA7}",
        upper: "\u{1EA6}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Circumflex,
        tone: Tone::HookAbove,
        lower: "\u{1EA9}",
        upper: "\u{1EA8}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Tilde,
        lower: "\u{1EAB}",
        upper: "\u{1EAA}",
    },
    GlyphEntry {
        base: VowelBase::A,
        diacritic: Diacritic::Circumflex,
        tone: Tone::DotBelow,
        lower: "\u{1EAD}",
        upper: "\u{1EAC}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::None,
        tone: Tone::None,
        lower: "e",
        upper: "E",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::None,
        tone: Tone::Acute,
        lower: "\u{00E9}",
        upper: "\u{00C9}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::None,
        tone: Tone::Grave,
        lower: "\u{00E8}",
        upper: "\u{00C8}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::None,
        tone: Tone::HookAbove,
        lower: "\u{1EBB}",
        upper: "\u{1EBA}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::None,
        tone: Tone::Tilde,
        lower: "\u{1EBD}",
        upper: "\u{1EBC}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::None,
        tone: Tone::DotBelow,
        lower: "\u{1EB9}",
        upper: "\u{1EB8}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::Circumflex,
        tone: Tone::None,
        lower: "\u{00EA}",
        upper: "\u{00CA}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Acute,
        lower: "\u{1EBF}",
        upper: "\u{1EBE}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Grave,
        lower: "\u{1EC1}",
        upper: "\u{1EC0}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::Circumflex,
        tone: Tone::HookAbove,
        lower: "\u{1EC3}",
        upper: "\u{1EC2}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Tilde,
        lower: "\u{1EC5}",
        upper: "\u{1EC4}",
    },
    GlyphEntry {
        base: VowelBase::E,
        diacritic: Diacritic::Circumflex,
        tone: Tone::DotBelow,
        lower: "\u{1EC7}",
        upper: "\u{1EC6}",
    },
    GlyphEntry {
        base: VowelBase::I,
        diacritic: Diacritic::None,
        tone: Tone::None,
        lower: "i",
        upper: "I",
    },
    GlyphEntry {
        base: VowelBase::I,
        diacritic: Diacritic::None,
        tone: Tone::Acute,
        lower: "\u{00ED}",
        upper: "\u{00CD}",
    },
    GlyphEntry {
        base: VowelBase::I,
        diacritic: Diacritic::None,
        tone: Tone::Grave,
        lower: "\u{00EC}",
        upper: "\u{00CC}",
    },
    GlyphEntry {
        base: VowelBase::I,
        diacritic: Diacritic::None,
        tone: Tone::HookAbove,
        lower: "\u{1EC9}",
        upper: "\u{1EC8}",
    },
    GlyphEntry {
        base: VowelBase::I,
        diacritic: Diacritic::None,
        tone: Tone::Tilde,
        lower: "\u{0129}",
        upper: "\u{0128}",
    },
    GlyphEntry {
        base: VowelBase::I,
        diacritic: Diacritic::None,
        tone: Tone::DotBelow,
        lower: "\u{1ECB}",
        upper: "\u{1ECA}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::None,
        tone: Tone::None,
        lower: "o",
        upper: "O",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::None,
        tone: Tone::Acute,
        lower: "\u{00F3}",
        upper: "\u{00D3}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::None,
        tone: Tone::Grave,
        lower: "\u{00F2}",
        upper: "\u{00D2}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::None,
        tone: Tone::HookAbove,
        lower: "\u{1ECF}",
        upper: "\u{1ECE}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::None,
        tone: Tone::Tilde,
        lower: "\u{00F5}",
        upper: "\u{00D5}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::None,
        tone: Tone::DotBelow,
        lower: "\u{1ECD}",
        upper: "\u{1ECC}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Circumflex,
        tone: Tone::None,
        lower: "\u{00F4}",
        upper: "\u{00D4}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Acute,
        lower: "\u{1ED1}",
        upper: "\u{1ED0}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Grave,
        lower: "\u{1ED3}",
        upper: "\u{1ED2}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Circumflex,
        tone: Tone::HookAbove,
        lower: "\u{1ED5}",
        upper: "\u{1ED4}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Circumflex,
        tone: Tone::Tilde,
        lower: "\u{1ED7}",
        upper: "\u{1ED6}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Circumflex,
        tone: Tone::DotBelow,
        lower: "\u{1ED9}",
        upper: "\u{1ED8}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Horn,
        tone: Tone::None,
        lower: "\u{01A1}",
        upper: "\u{01A0}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Horn,
        tone: Tone::Acute,
        lower: "\u{1EDB}",
        upper: "\u{1EDA}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Horn,
        tone: Tone::Grave,
        lower: "\u{1EDD}",
        upper: "\u{1EDC}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Horn,
        tone: Tone::HookAbove,
        lower: "\u{1EDF}",
        upper: "\u{1EDE}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Horn,
        tone: Tone::Tilde,
        lower: "\u{1EE1}",
        upper: "\u{1EE0}",
    },
    GlyphEntry {
        base: VowelBase::O,
        diacritic: Diacritic::Horn,
        tone: Tone::DotBelow,
        lower: "\u{1EE3}",
        upper: "\u{1EE2}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::None,
        tone: Tone::None,
        lower: "u",
        upper: "U",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::None,
        tone: Tone::Acute,
        lower: "\u{00FA}",
        upper: "\u{00DA}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::None,
        tone: Tone::Grave,
        lower: "\u{00F9}",
        upper: "\u{00D9}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::None,
        tone: Tone::HookAbove,
        lower: "\u{1EE7}",
        upper: "\u{1EE6}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::None,
        tone: Tone::Tilde,
        lower: "\u{0169}",
        upper: "\u{0168}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::None,
        tone: Tone::DotBelow,
        lower: "\u{1EE5}",
        upper: "\u{1EE4}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::Horn,
        tone: Tone::None,
        lower: "\u{01B0}",
        upper: "\u{01AF}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::Horn,
        tone: Tone::Acute,
        lower: "\u{1EE9}",
        upper: "\u{1EE8}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::Horn,
        tone: Tone::Grave,
        lower: "\u{1EEB}",
        upper: "\u{1EEA}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::Horn,
        tone: Tone::HookAbove,
        lower: "\u{1EED}",
        upper: "\u{1EEC}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::Horn,
        tone: Tone::Tilde,
        lower: "\u{1EEF}",
        upper: "\u{1EEE}",
    },
    GlyphEntry {
        base: VowelBase::U,
        diacritic: Diacritic::Horn,
        tone: Tone::DotBelow,
        lower: "\u{1EF1}",
        upper: "\u{1EF0}",
    },
    GlyphEntry {
        base: VowelBase::Y,
        diacritic: Diacritic::None,
        tone: Tone::None,
        lower: "y",
        upper: "Y",
    },
    GlyphEntry {
        base: VowelBase::Y,
        diacritic: Diacritic::None,
        tone: Tone::Acute,
        lower: "\u{00FD}",
        upper: "\u{00DD}",
    },
    GlyphEntry {
        base: VowelBase::Y,
        diacritic: Diacritic::None,
        tone: Tone::Grave,
        lower: "\u{1EF3}",
        upper: "\u{1EF2}",
    },
    GlyphEntry {
        base: VowelBase::Y,
        diacritic: Diacritic::None,
        tone: Tone::HookAbove,
        lower: "\u{1EF7}",
        upper: "\u{1EF6}",
    },
    GlyphEntry {
        base: VowelBase::Y,
        diacritic: Diacritic::None,
        tone: Tone::Tilde,
        lower: "\u{1EF9}",
        upper: "\u{1EF8}",
    },
    GlyphEntry {
        base: VowelBase::Y,
        diacritic: Diacritic::None,
        tone: Tone::DotBelow,
        lower: "\u{1EF5}",
        upper: "\u{1EF4}",
    },
];

/// Looks up the single precomposed scalar for a vowel shape.
fn lookup(base: VowelBase, diacritic: Diacritic, tone: Tone) -> Option<&'static GlyphEntry> {
    GLYPH_TABLE
        .iter()
        .find(|entry| entry.base == base && entry.diacritic == diacritic && entry.tone == tone)
}

/// Maps a base letter scalar to its vowel base and case.
fn base_letter(ch: char) -> Option<(VowelBase, LetterCase)> {
    Some(match ch {
        'a' => (VowelBase::A, LetterCase::Lower),
        'A' => (VowelBase::A, LetterCase::Upper),
        'e' => (VowelBase::E, LetterCase::Lower),
        'E' => (VowelBase::E, LetterCase::Upper),
        'i' => (VowelBase::I, LetterCase::Lower),
        'I' => (VowelBase::I, LetterCase::Upper),
        'o' => (VowelBase::O, LetterCase::Lower),
        'O' => (VowelBase::O, LetterCase::Upper),
        'u' => (VowelBase::U, LetterCase::Lower),
        'U' => (VowelBase::U, LetterCase::Upper),
        'y' => (VowelBase::Y, LetterCase::Lower),
        'Y' => (VowelBase::Y, LetterCase::Upper),
        _ => return None,
    })
}

/// Maps an above/around combining mark to a supported diacritic.
fn combining_diacritic(ch: char) -> Option<Diacritic> {
    Some(match ch {
        '\u{0306}' => Diacritic::Breve,
        '\u{0302}' => Diacritic::Circumflex,
        '\u{031B}' => Diacritic::Horn,
        _ => return None,
    })
}

/// Maps a combining tone mark to a supported tone.
fn combining_tone(ch: char) -> Option<Tone> {
    Some(match ch {
        '\u{0301}' => Tone::Acute,
        '\u{0300}' => Tone::Grave,
        '\u{0309}' => Tone::HookAbove,
        '\u{0303}' => Tone::Tilde,
        '\u{0323}' => Tone::DotBelow,
        _ => return None,
    })
}

/// A validated Vietnamese vowel: base letter + diacritic + tone + case.
///
/// Values are only produced by [`Vowel::new`], which rejects combinations that
/// do not exist as Unicode Vietnamese characters (for example `i` with a
/// circumflex). The internal entry reference makes rendering infallible and
/// keeps the validation invariant without panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vowel {
    entry: &'static GlyphEntry,
    case: LetterCase,
}

impl Vowel {
    /// Builds a vowel, returning `None` for an impossible shape.
    pub fn new(
        base: VowelBase,
        diacritic: Diacritic,
        tone: Tone,
        case: LetterCase,
    ) -> Option<Self> {
        let entry = lookup(base, diacritic, tone)?;
        Some(Self { entry, case })
    }

    /// Base letter of this vowel.
    pub fn base(&self) -> VowelBase {
        self.entry.base
    }

    /// Diacritic of this vowel.
    pub fn diacritic(&self) -> Diacritic {
        self.entry.diacritic
    }

    /// Tone of this vowel.
    pub fn tone(&self) -> Tone {
        self.entry.tone
    }

    /// Letter case of this vowel.
    pub fn case(&self) -> LetterCase {
        self.case
    }

    /// Precomposed single-scalar form for the stored case.
    fn composed(self) -> &'static str {
        match self.case {
            LetterCase::Lower => self.entry.lower,
            LetterCase::Upper => self.entry.upper,
        }
    }
}

/// One complete recognized Vietnamese glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VietnameseGlyph {
    /// A vowel with its diacritic, tone and case.
    Vowel(Vowel),
    /// `đ`/`Đ`, stored independently and never as `d` plus a combining mark.
    DStroke(LetterCase),
}

impl VietnameseGlyph {
    /// Parses exactly one complete recognized glyph cluster.
    ///
    /// Accepts canonically equivalent NFC, NFD and canonical aliases (for
    /// example `a` + U+0341 for `á`), including marks that canonical ordering
    /// reorders across different combining classes. Rejects multiple clusters,
    /// unknown or duplicate marks, two tones, and same-combining-class marks in
    /// the wrong order (which are not canonically equivalent).
    pub fn parse(text: &str) -> Option<Self> {
        let mut clusters = text.graphemes(true);
        let cluster = clusters.next()?;
        if clusters.next().is_some() {
            return None;
        }
        match cluster {
            "đ" => return Some(Self::DStroke(LetterCase::Lower)),
            "Đ" => return Some(Self::DStroke(LetterCase::Upper)),
            _ => {}
        }

        // Canonical decomposition is the reference representation: it turns
        // aliases such as U+0341 into U+0301 and orders differing combining
        // classes. Equal combining classes keep their input order, so the
        // final equality check below detects same-class reversed marks.
        let decomposed: String = cluster.nfd().collect();
        let mut chars = decomposed.chars();
        let (base, case) = base_letter(chars.next()?)?;
        let mut diacritic = None;
        let mut tone = None;
        for ch in chars {
            if let Some(found) = combining_diacritic(ch) {
                if diacritic.replace(found).is_some() {
                    return None;
                }
            } else {
                let found = combining_tone(ch)?;
                if tone.replace(found).is_some() {
                    return None;
                }
            }
        }

        let vowel = Vowel::new(
            base,
            diacritic.unwrap_or(Diacritic::None),
            tone.unwrap_or(Tone::None),
            case,
        )?;
        let glyph = Self::Vowel(vowel);
        // Only canonically equivalent input is accepted: the candidate's
        // canonical NFD must equal the NFD of the input cluster. This rejects
        // duplicate/unknown marks and marks of equal combining class in the
        // wrong order without rejecting different-class reordering.
        if glyph.render(Normalization::Nfd) != decomposed {
            return None;
        }
        Some(glyph)
    }

    /// Renders this glyph in the requested normalization form.
    pub fn render(self, normalization: Normalization) -> String {
        match self {
            Self::Vowel(vowel) => match normalization {
                Normalization::Nfc => vowel.composed().to_string(),
                Normalization::Nfd => vowel.composed().nfd().collect(),
            },
            Self::DStroke(letter_case) => match letter_case {
                LetterCase::Lower => "đ".to_string(),
                LetterCase::Upper => "Đ".to_string(),
            },
        }
    }
}

/// Rewrites recognized Vietnamese glyphs in `text` to `normalization`.
///
/// Only complete UAX #29 extended grapheme clusters that parse as a supported
/// glyph are rewritten. All other content (unsupported marks, duplicates,
/// variation selectors, ZWJ sequences, non-Latin text, CR/LF, literal
/// aliases) is preserved byte for byte.
pub fn normalize_vietnamese(text: &str, normalization: Normalization) -> String {
    let mut output = String::with_capacity(text.len());
    for cluster in text.graphemes(true) {
        match VietnameseGlyph::parse(cluster) {
            Some(glyph) => output.push_str(&glyph.render(normalization)),
            None => output.push_str(cluster),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    struct GlyphCase {
        base: VowelBase,
        diacritic: Diacritic,
        tone: Tone,
        lower: &'static str,
        upper: &'static str,
        lower_nfd: &'static str,
        upper_nfd: &'static str,
    }

    // Expected literals generated independently from Unicode 16.0 canonical
    // decomposition data (Python unicodedata) and hand-reviewed; not computed by
    // the implementation under test.
    const GLYPH_CASES: [GlyphCase; 72] = [
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::None,
            tone: Tone::None,
            lower: "a",
            upper: "A",
            lower_nfd: "a",
            upper_nfd: "A",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::None,
            tone: Tone::Acute,
            lower: "\u{00E1}",
            upper: "\u{00C1}",
            lower_nfd: "a\u{0301}",
            upper_nfd: "A\u{0301}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::None,
            tone: Tone::Grave,
            lower: "\u{00E0}",
            upper: "\u{00C0}",
            lower_nfd: "a\u{0300}",
            upper_nfd: "A\u{0300}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::None,
            tone: Tone::HookAbove,
            lower: "\u{1EA3}",
            upper: "\u{1EA2}",
            lower_nfd: "a\u{0309}",
            upper_nfd: "A\u{0309}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::None,
            tone: Tone::Tilde,
            lower: "\u{00E3}",
            upper: "\u{00C3}",
            lower_nfd: "a\u{0303}",
            upper_nfd: "A\u{0303}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::None,
            tone: Tone::DotBelow,
            lower: "\u{1EA1}",
            upper: "\u{1EA0}",
            lower_nfd: "a\u{0323}",
            upper_nfd: "A\u{0323}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Breve,
            tone: Tone::None,
            lower: "\u{0103}",
            upper: "\u{0102}",
            lower_nfd: "a\u{0306}",
            upper_nfd: "A\u{0306}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Breve,
            tone: Tone::Acute,
            lower: "\u{1EAF}",
            upper: "\u{1EAE}",
            lower_nfd: "a\u{0306}\u{0301}",
            upper_nfd: "A\u{0306}\u{0301}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Breve,
            tone: Tone::Grave,
            lower: "\u{1EB1}",
            upper: "\u{1EB0}",
            lower_nfd: "a\u{0306}\u{0300}",
            upper_nfd: "A\u{0306}\u{0300}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Breve,
            tone: Tone::HookAbove,
            lower: "\u{1EB3}",
            upper: "\u{1EB2}",
            lower_nfd: "a\u{0306}\u{0309}",
            upper_nfd: "A\u{0306}\u{0309}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Breve,
            tone: Tone::Tilde,
            lower: "\u{1EB5}",
            upper: "\u{1EB4}",
            lower_nfd: "a\u{0306}\u{0303}",
            upper_nfd: "A\u{0306}\u{0303}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Breve,
            tone: Tone::DotBelow,
            lower: "\u{1EB7}",
            upper: "\u{1EB6}",
            lower_nfd: "a\u{0323}\u{0306}",
            upper_nfd: "A\u{0323}\u{0306}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Circumflex,
            tone: Tone::None,
            lower: "\u{00E2}",
            upper: "\u{00C2}",
            lower_nfd: "a\u{0302}",
            upper_nfd: "A\u{0302}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Acute,
            lower: "\u{1EA5}",
            upper: "\u{1EA4}",
            lower_nfd: "a\u{0302}\u{0301}",
            upper_nfd: "A\u{0302}\u{0301}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Grave,
            lower: "\u{1EA7}",
            upper: "\u{1EA6}",
            lower_nfd: "a\u{0302}\u{0300}",
            upper_nfd: "A\u{0302}\u{0300}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Circumflex,
            tone: Tone::HookAbove,
            lower: "\u{1EA9}",
            upper: "\u{1EA8}",
            lower_nfd: "a\u{0302}\u{0309}",
            upper_nfd: "A\u{0302}\u{0309}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Tilde,
            lower: "\u{1EAB}",
            upper: "\u{1EAA}",
            lower_nfd: "a\u{0302}\u{0303}",
            upper_nfd: "A\u{0302}\u{0303}",
        },
        GlyphCase {
            base: VowelBase::A,
            diacritic: Diacritic::Circumflex,
            tone: Tone::DotBelow,
            lower: "\u{1EAD}",
            upper: "\u{1EAC}",
            lower_nfd: "a\u{0323}\u{0302}",
            upper_nfd: "A\u{0323}\u{0302}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::None,
            tone: Tone::None,
            lower: "e",
            upper: "E",
            lower_nfd: "e",
            upper_nfd: "E",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::None,
            tone: Tone::Acute,
            lower: "\u{00E9}",
            upper: "\u{00C9}",
            lower_nfd: "e\u{0301}",
            upper_nfd: "E\u{0301}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::None,
            tone: Tone::Grave,
            lower: "\u{00E8}",
            upper: "\u{00C8}",
            lower_nfd: "e\u{0300}",
            upper_nfd: "E\u{0300}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::None,
            tone: Tone::HookAbove,
            lower: "\u{1EBB}",
            upper: "\u{1EBA}",
            lower_nfd: "e\u{0309}",
            upper_nfd: "E\u{0309}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::None,
            tone: Tone::Tilde,
            lower: "\u{1EBD}",
            upper: "\u{1EBC}",
            lower_nfd: "e\u{0303}",
            upper_nfd: "E\u{0303}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::None,
            tone: Tone::DotBelow,
            lower: "\u{1EB9}",
            upper: "\u{1EB8}",
            lower_nfd: "e\u{0323}",
            upper_nfd: "E\u{0323}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::Circumflex,
            tone: Tone::None,
            lower: "\u{00EA}",
            upper: "\u{00CA}",
            lower_nfd: "e\u{0302}",
            upper_nfd: "E\u{0302}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Acute,
            lower: "\u{1EBF}",
            upper: "\u{1EBE}",
            lower_nfd: "e\u{0302}\u{0301}",
            upper_nfd: "E\u{0302}\u{0301}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Grave,
            lower: "\u{1EC1}",
            upper: "\u{1EC0}",
            lower_nfd: "e\u{0302}\u{0300}",
            upper_nfd: "E\u{0302}\u{0300}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::Circumflex,
            tone: Tone::HookAbove,
            lower: "\u{1EC3}",
            upper: "\u{1EC2}",
            lower_nfd: "e\u{0302}\u{0309}",
            upper_nfd: "E\u{0302}\u{0309}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Tilde,
            lower: "\u{1EC5}",
            upper: "\u{1EC4}",
            lower_nfd: "e\u{0302}\u{0303}",
            upper_nfd: "E\u{0302}\u{0303}",
        },
        GlyphCase {
            base: VowelBase::E,
            diacritic: Diacritic::Circumflex,
            tone: Tone::DotBelow,
            lower: "\u{1EC7}",
            upper: "\u{1EC6}",
            lower_nfd: "e\u{0323}\u{0302}",
            upper_nfd: "E\u{0323}\u{0302}",
        },
        GlyphCase {
            base: VowelBase::I,
            diacritic: Diacritic::None,
            tone: Tone::None,
            lower: "i",
            upper: "I",
            lower_nfd: "i",
            upper_nfd: "I",
        },
        GlyphCase {
            base: VowelBase::I,
            diacritic: Diacritic::None,
            tone: Tone::Acute,
            lower: "\u{00ED}",
            upper: "\u{00CD}",
            lower_nfd: "i\u{0301}",
            upper_nfd: "I\u{0301}",
        },
        GlyphCase {
            base: VowelBase::I,
            diacritic: Diacritic::None,
            tone: Tone::Grave,
            lower: "\u{00EC}",
            upper: "\u{00CC}",
            lower_nfd: "i\u{0300}",
            upper_nfd: "I\u{0300}",
        },
        GlyphCase {
            base: VowelBase::I,
            diacritic: Diacritic::None,
            tone: Tone::HookAbove,
            lower: "\u{1EC9}",
            upper: "\u{1EC8}",
            lower_nfd: "i\u{0309}",
            upper_nfd: "I\u{0309}",
        },
        GlyphCase {
            base: VowelBase::I,
            diacritic: Diacritic::None,
            tone: Tone::Tilde,
            lower: "\u{0129}",
            upper: "\u{0128}",
            lower_nfd: "i\u{0303}",
            upper_nfd: "I\u{0303}",
        },
        GlyphCase {
            base: VowelBase::I,
            diacritic: Diacritic::None,
            tone: Tone::DotBelow,
            lower: "\u{1ECB}",
            upper: "\u{1ECA}",
            lower_nfd: "i\u{0323}",
            upper_nfd: "I\u{0323}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::None,
            tone: Tone::None,
            lower: "o",
            upper: "O",
            lower_nfd: "o",
            upper_nfd: "O",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::None,
            tone: Tone::Acute,
            lower: "\u{00F3}",
            upper: "\u{00D3}",
            lower_nfd: "o\u{0301}",
            upper_nfd: "O\u{0301}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::None,
            tone: Tone::Grave,
            lower: "\u{00F2}",
            upper: "\u{00D2}",
            lower_nfd: "o\u{0300}",
            upper_nfd: "O\u{0300}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::None,
            tone: Tone::HookAbove,
            lower: "\u{1ECF}",
            upper: "\u{1ECE}",
            lower_nfd: "o\u{0309}",
            upper_nfd: "O\u{0309}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::None,
            tone: Tone::Tilde,
            lower: "\u{00F5}",
            upper: "\u{00D5}",
            lower_nfd: "o\u{0303}",
            upper_nfd: "O\u{0303}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::None,
            tone: Tone::DotBelow,
            lower: "\u{1ECD}",
            upper: "\u{1ECC}",
            lower_nfd: "o\u{0323}",
            upper_nfd: "O\u{0323}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Circumflex,
            tone: Tone::None,
            lower: "\u{00F4}",
            upper: "\u{00D4}",
            lower_nfd: "o\u{0302}",
            upper_nfd: "O\u{0302}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Acute,
            lower: "\u{1ED1}",
            upper: "\u{1ED0}",
            lower_nfd: "o\u{0302}\u{0301}",
            upper_nfd: "O\u{0302}\u{0301}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Grave,
            lower: "\u{1ED3}",
            upper: "\u{1ED2}",
            lower_nfd: "o\u{0302}\u{0300}",
            upper_nfd: "O\u{0302}\u{0300}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Circumflex,
            tone: Tone::HookAbove,
            lower: "\u{1ED5}",
            upper: "\u{1ED4}",
            lower_nfd: "o\u{0302}\u{0309}",
            upper_nfd: "O\u{0302}\u{0309}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Circumflex,
            tone: Tone::Tilde,
            lower: "\u{1ED7}",
            upper: "\u{1ED6}",
            lower_nfd: "o\u{0302}\u{0303}",
            upper_nfd: "O\u{0302}\u{0303}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Circumflex,
            tone: Tone::DotBelow,
            lower: "\u{1ED9}",
            upper: "\u{1ED8}",
            lower_nfd: "o\u{0323}\u{0302}",
            upper_nfd: "O\u{0323}\u{0302}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Horn,
            tone: Tone::None,
            lower: "\u{01A1}",
            upper: "\u{01A0}",
            lower_nfd: "o\u{031B}",
            upper_nfd: "O\u{031B}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Horn,
            tone: Tone::Acute,
            lower: "\u{1EDB}",
            upper: "\u{1EDA}",
            lower_nfd: "o\u{031B}\u{0301}",
            upper_nfd: "O\u{031B}\u{0301}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Horn,
            tone: Tone::Grave,
            lower: "\u{1EDD}",
            upper: "\u{1EDC}",
            lower_nfd: "o\u{031B}\u{0300}",
            upper_nfd: "O\u{031B}\u{0300}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Horn,
            tone: Tone::HookAbove,
            lower: "\u{1EDF}",
            upper: "\u{1EDE}",
            lower_nfd: "o\u{031B}\u{0309}",
            upper_nfd: "O\u{031B}\u{0309}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Horn,
            tone: Tone::Tilde,
            lower: "\u{1EE1}",
            upper: "\u{1EE0}",
            lower_nfd: "o\u{031B}\u{0303}",
            upper_nfd: "O\u{031B}\u{0303}",
        },
        GlyphCase {
            base: VowelBase::O,
            diacritic: Diacritic::Horn,
            tone: Tone::DotBelow,
            lower: "\u{1EE3}",
            upper: "\u{1EE2}",
            lower_nfd: "o\u{031B}\u{0323}",
            upper_nfd: "O\u{031B}\u{0323}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::None,
            tone: Tone::None,
            lower: "u",
            upper: "U",
            lower_nfd: "u",
            upper_nfd: "U",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::None,
            tone: Tone::Acute,
            lower: "\u{00FA}",
            upper: "\u{00DA}",
            lower_nfd: "u\u{0301}",
            upper_nfd: "U\u{0301}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::None,
            tone: Tone::Grave,
            lower: "\u{00F9}",
            upper: "\u{00D9}",
            lower_nfd: "u\u{0300}",
            upper_nfd: "U\u{0300}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::None,
            tone: Tone::HookAbove,
            lower: "\u{1EE7}",
            upper: "\u{1EE6}",
            lower_nfd: "u\u{0309}",
            upper_nfd: "U\u{0309}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::None,
            tone: Tone::Tilde,
            lower: "\u{0169}",
            upper: "\u{0168}",
            lower_nfd: "u\u{0303}",
            upper_nfd: "U\u{0303}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::None,
            tone: Tone::DotBelow,
            lower: "\u{1EE5}",
            upper: "\u{1EE4}",
            lower_nfd: "u\u{0323}",
            upper_nfd: "U\u{0323}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::Horn,
            tone: Tone::None,
            lower: "\u{01B0}",
            upper: "\u{01AF}",
            lower_nfd: "u\u{031B}",
            upper_nfd: "U\u{031B}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::Horn,
            tone: Tone::Acute,
            lower: "\u{1EE9}",
            upper: "\u{1EE8}",
            lower_nfd: "u\u{031B}\u{0301}",
            upper_nfd: "U\u{031B}\u{0301}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::Horn,
            tone: Tone::Grave,
            lower: "\u{1EEB}",
            upper: "\u{1EEA}",
            lower_nfd: "u\u{031B}\u{0300}",
            upper_nfd: "U\u{031B}\u{0300}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::Horn,
            tone: Tone::HookAbove,
            lower: "\u{1EED}",
            upper: "\u{1EEC}",
            lower_nfd: "u\u{031B}\u{0309}",
            upper_nfd: "U\u{031B}\u{0309}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::Horn,
            tone: Tone::Tilde,
            lower: "\u{1EEF}",
            upper: "\u{1EEE}",
            lower_nfd: "u\u{031B}\u{0303}",
            upper_nfd: "U\u{031B}\u{0303}",
        },
        GlyphCase {
            base: VowelBase::U,
            diacritic: Diacritic::Horn,
            tone: Tone::DotBelow,
            lower: "\u{1EF1}",
            upper: "\u{1EF0}",
            lower_nfd: "u\u{031B}\u{0323}",
            upper_nfd: "U\u{031B}\u{0323}",
        },
        GlyphCase {
            base: VowelBase::Y,
            diacritic: Diacritic::None,
            tone: Tone::None,
            lower: "y",
            upper: "Y",
            lower_nfd: "y",
            upper_nfd: "Y",
        },
        GlyphCase {
            base: VowelBase::Y,
            diacritic: Diacritic::None,
            tone: Tone::Acute,
            lower: "\u{00FD}",
            upper: "\u{00DD}",
            lower_nfd: "y\u{0301}",
            upper_nfd: "Y\u{0301}",
        },
        GlyphCase {
            base: VowelBase::Y,
            diacritic: Diacritic::None,
            tone: Tone::Grave,
            lower: "\u{1EF3}",
            upper: "\u{1EF2}",
            lower_nfd: "y\u{0300}",
            upper_nfd: "Y\u{0300}",
        },
        GlyphCase {
            base: VowelBase::Y,
            diacritic: Diacritic::None,
            tone: Tone::HookAbove,
            lower: "\u{1EF7}",
            upper: "\u{1EF6}",
            lower_nfd: "y\u{0309}",
            upper_nfd: "Y\u{0309}",
        },
        GlyphCase {
            base: VowelBase::Y,
            diacritic: Diacritic::None,
            tone: Tone::Tilde,
            lower: "\u{1EF9}",
            upper: "\u{1EF8}",
            lower_nfd: "y\u{0303}",
            upper_nfd: "Y\u{0303}",
        },
        GlyphCase {
            base: VowelBase::Y,
            diacritic: Diacritic::None,
            tone: Tone::DotBelow,
            lower: "\u{1EF5}",
            upper: "\u{1EF4}",
            lower_nfd: "y\u{0323}",
            upper_nfd: "Y\u{0323}",
        },
    ];

    #[test]
    fn default_normalization_is_nfc() {
        assert_eq!(Normalization::default(), Normalization::Nfc);
    }

    #[test]
    fn valid_glyphs_round_trip_through_nfc_and_nfd() {
        for case in GLYPH_CASES.iter() {
            for (letter_case, composed, decomposed) in [
                (LetterCase::Lower, case.lower, case.lower_nfd),
                (LetterCase::Upper, case.upper, case.upper_nfd),
            ] {
                let vowel = Vowel::new(case.base, case.diacritic, case.tone, letter_case)
                    .unwrap_or_else(|| {
                        panic!(
                            "rejected valid shape {:?}/{:?}/{:?}/{letter_case:?}",
                            case.base, case.diacritic, case.tone
                        )
                    });
                assert_eq!(vowel.base(), case.base);
                assert_eq!(vowel.diacritic(), case.diacritic);
                assert_eq!(vowel.tone(), case.tone);
                assert_eq!(vowel.case(), letter_case);

                let glyph = VietnameseGlyph::Vowel(vowel);
                assert_eq!(glyph.render(Normalization::Nfc), composed, "NFC render");
                assert_eq!(glyph.render(Normalization::Nfd), decomposed, "NFD render");

                assert_eq!(VietnameseGlyph::parse(composed), Some(glyph), "parse NFC");
                assert_eq!(VietnameseGlyph::parse(decomposed), Some(glyph), "parse NFD");
                assert_eq!(
                    VietnameseGlyph::parse(&glyph.render(Normalization::Nfc)),
                    Some(glyph),
                    "parse re-rendered NFC"
                );
                assert_eq!(
                    VietnameseGlyph::parse(&glyph.render(Normalization::Nfd)),
                    Some(glyph),
                    "parse re-rendered NFD"
                );

                assert_eq!(normalize_vietnamese(composed, Normalization::Nfc), composed);
                assert_eq!(
                    normalize_vietnamese(decomposed, Normalization::Nfc),
                    composed
                );
                assert_eq!(
                    normalize_vietnamese(composed, Normalization::Nfd),
                    decomposed
                );
                assert_eq!(
                    normalize_vietnamese(decomposed, Normalization::Nfd),
                    decomposed
                );
            }
        }
    }

    #[test]
    fn vowel_new_enforces_unicode_vietnamese_shape() {
        const BASES: [VowelBase; 6] = [
            VowelBase::A,
            VowelBase::E,
            VowelBase::I,
            VowelBase::O,
            VowelBase::U,
            VowelBase::Y,
        ];
        const DIACRITICS: [Diacritic; 4] = [
            Diacritic::None,
            Diacritic::Breve,
            Diacritic::Circumflex,
            Diacritic::Horn,
        ];
        const TONES: [Tone; 6] = [
            Tone::None,
            Tone::Acute,
            Tone::Grave,
            Tone::HookAbove,
            Tone::Tilde,
            Tone::DotBelow,
        ];

        fn shape_is_valid(base: VowelBase, diacritic: Diacritic) -> bool {
            matches!(
                (base, diacritic),
                (
                    VowelBase::A,
                    Diacritic::None | Diacritic::Breve | Diacritic::Circumflex
                ) | (VowelBase::E, Diacritic::None | Diacritic::Circumflex)
                    | (VowelBase::I, Diacritic::None)
                    | (
                        VowelBase::O,
                        Diacritic::None | Diacritic::Circumflex | Diacritic::Horn
                    )
                    | (VowelBase::U, Diacritic::None | Diacritic::Horn)
                    | (VowelBase::Y, Diacritic::None)
            )
        }

        for base in BASES {
            for diacritic in DIACRITICS {
                for tone in TONES {
                    for letter_case in [LetterCase::Lower, LetterCase::Upper] {
                        let vowel = Vowel::new(base, diacritic, tone, letter_case);
                        assert_eq!(
                            vowel.is_some(),
                            shape_is_valid(base, diacritic),
                            "shape {:?}/{:?}/{:?}/{letter_case:?}",
                            base,
                            diacritic,
                            tone
                        );
                        if let Some(vowel) = vowel {
                            assert_eq!(vowel.base(), base);
                            assert_eq!(vowel.diacritic(), diacritic);
                            assert_eq!(vowel.tone(), tone);
                            assert_eq!(vowel.case(), letter_case);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn parse_accepts_only_one_complete_recognized_cluster() {
        assert_eq!(VietnameseGlyph::parse(""), None);
        assert_eq!(VietnameseGlyph::parse(" "), None);
        assert_eq!(VietnameseGlyph::parse("ab"), None);
        assert_eq!(VietnameseGlyph::parse("a\u{0301}b"), None);
        assert_eq!(VietnameseGlyph::parse("a\u{0301}\u{0301}"), None);
        assert_eq!(VietnameseGlyph::parse("đ\u{0301}"), None);
        assert_eq!(VietnameseGlyph::parse("d"), None);
        assert_eq!(VietnameseGlyph::parse("dd"), None);
        assert_eq!(
            VietnameseGlyph::parse("đ"),
            Some(VietnameseGlyph::DStroke(LetterCase::Lower))
        );
        assert_eq!(
            VietnameseGlyph::parse("Đ"),
            Some(VietnameseGlyph::DStroke(LetterCase::Upper))
        );

        let acute_a = VietnameseGlyph::Vowel(
            Vowel::new(
                VowelBase::A,
                Diacritic::None,
                Tone::Acute,
                LetterCase::Lower,
            )
            .expect("valid shape"),
        );
        assert_eq!(VietnameseGlyph::parse("á"), Some(acute_a));
        assert_eq!(VietnameseGlyph::parse("a\u{0301}"), Some(acute_a));
        assert_eq!(VietnameseGlyph::parse("a\u{0341}"), Some(acute_a));

        let acute_a_upper = VietnameseGlyph::Vowel(
            Vowel::new(
                VowelBase::A,
                Diacritic::None,
                Tone::Acute,
                LetterCase::Upper,
            )
            .expect("valid shape"),
        );
        assert_eq!(VietnameseGlyph::parse("Á"), Some(acute_a_upper));
        assert_eq!(VietnameseGlyph::parse("A\u{0341}"), Some(acute_a_upper));
    }

    #[test]
    fn canonically_equivalent_inputs_are_accepted() {
        let cases = [
            ("a\u{0302}\u{0323}", "ậ", "a\u{0323}\u{0302}"),
            ("o\u{0323}\u{031B}", "ợ", "o\u{031B}\u{0323}"),
            ("e\u{0302}\u{0323}", "ệ", "e\u{0323}\u{0302}"),
            ("a\u{0306}\u{0300}", "ằ", "a\u{0306}\u{0300}"),
            ("a\u{0302}\u{0301}", "ấ", "a\u{0302}\u{0301}"),
            ("a\u{0341}", "á", "a\u{0301}"),
            ("e\u{0340}", "è", "e\u{0300}"),
            ("A\u{0341}", "Á", "A\u{0301}"),
        ];
        for (input, nfc, nfd) in cases {
            assert!(
                VietnameseGlyph::parse(input).is_some(),
                "expected to parse {input:?}"
            );
            assert_eq!(normalize_vietnamese(input, Normalization::Nfc), nfc);
            assert_eq!(normalize_vietnamese(input, Normalization::Nfd), nfd);
        }
    }

    #[test]
    fn equal_combining_class_reversed_marks_are_rejected() {
        for input in [
            "a\u{0301}\u{0302}",
            "a\u{0300}\u{0306}",
            "e\u{0301}\u{0302}",
            "o\u{0303}\u{0302}",
            "A\u{0301}\u{0302}",
        ] {
            assert_eq!(
                VietnameseGlyph::parse(input),
                None,
                "same-CCC reversed marks must be rejected: {input:?}"
            );
            assert_eq!(normalize_vietnamese(input, Normalization::Nfc), input);
            assert_eq!(normalize_vietnamese(input, Normalization::Nfd), input);
        }
    }

    #[test]
    fn unsupported_sequences_are_preserved_byte_for_byte() {
        for input in [
            "a\u{0308}",
            "ä",
            "î",
            "i\u{0302}",
            "u\u{0302}",
            "û",
            "y\u{0306}",
            "a\u{031B}",
            "\u{0301}",
            "\u{0301}a",
            "a\u{0302}\u{0302}",
            "a\u{0301}\u{0301}",
            "a\u{0301}\u{0300}",
            "a\u{0301}\u{0323}",
            "a\u{0302}\u{031B}",
            "o\u{031B}\u{0302}",
            "đ\u{0301}",
            "dd",
            "d9",
            "as",
            "d",
            "a\u{200D}",
            "\u{200D}",
            "👩🏽\u{200D}💻",
            "❤\u{FE0F}",
            "日本語",
            "a\u{FE0F}",
            "ﬃ",
            "\r\n",
            "a\r\nb",
            "\t",
            " ",
            "\u{00A0}",
        ] {
            assert_eq!(
                normalize_vietnamese(input, Normalization::Nfc).as_bytes(),
                input.as_bytes(),
                "NFC must preserve unsupported {input:?}"
            );
            assert_eq!(
                normalize_vietnamese(input, Normalization::Nfd).as_bytes(),
                input.as_bytes(),
                "NFD must preserve unsupported {input:?}"
            );
        }
    }

    #[test]
    fn mixed_text_rewrites_only_recognized_clusters() {
        assert_eq!(
            normalize_vietnamese("TIE\u{0302}\u{0301}NG", Normalization::Nfc),
            "TIẾNG"
        );
        assert_eq!(
            normalize_vietnamese("TIE\u{0302}\u{0301}NG", Normalization::Nfd),
            "TIE\u{0302}\u{0301}NG"
        );
        assert_eq!(normalize_vietnamese("Việt", Normalization::Nfc), "Việt");
        assert_eq!(
            normalize_vietnamese("Việt", Normalization::Nfd),
            "Vie\u{0323}\u{0302}t"
        );
        assert_eq!(normalize_vietnamese("ĐẶNG", Normalization::Nfc), "ĐẶNG");
        assert_eq!(
            normalize_vietnamese("ĐẶNG", Normalization::Nfd),
            "ĐA\u{0323}\u{0306}NG"
        );
        assert_eq!(
            normalize_vietnamese("a\u{0301}👩🏽\u{200D}💻b", Normalization::Nfc),
            "á👩🏽\u{200D}💻b"
        );
        assert_eq!(
            normalize_vietnamese("a\u{0301}👩🏽\u{200D}💻b", Normalization::Nfd),
            "a\u{0301}👩🏽\u{200D}💻b"
        );
        assert_eq!(
            normalize_vietnamese("x\u{0301}\u{0302}y", Normalization::Nfc),
            "x\u{0301}\u{0302}y"
        );
        assert_eq!(
            normalize_vietnamese("x\u{0301}\u{0302}y", Normalization::Nfd),
            "x\u{0301}\u{0302}y"
        );
        assert_eq!(
            normalize_vietnamese("npm install", Normalization::Nfd),
            "npm install"
        );
        assert_eq!(
            normalize_vietnamese("https://ponta.dev", Normalization::Nfc),
            "https://ponta.dev"
        );
        assert_eq!(
            normalize_vietnamese("user@example.com", Normalization::Nfd),
            "user@example.com"
        );
        assert_eq!(
            normalize_vietnamese("127.0.0.1", Normalization::Nfc),
            "127.0.0.1"
        );
        assert_eq!(normalize_vietnamese("mua s", Normalization::Nfd), "mua s");
    }

    #[test]
    fn normalization_is_idempotent() {
        let samples = [
            "",
            "a",
            "á",
            "a\u{0301}",
            "a\u{0302}\u{0323}",
            "a\u{0301}\u{0302}",
            "î",
            "👩🏽\u{200D}💻",
            "Việt",
            "\r\n",
            "đ",
            "Đ",
            "mua s",
            "a\u{0341}",
        ];
        for sample in samples {
            for form in [Normalization::Nfc, Normalization::Nfd] {
                let once = normalize_vietnamese(sample, form);
                assert_eq!(
                    normalize_vietnamese(&once, form),
                    once,
                    "sample {sample:?} form {form:?}"
                );
            }
        }
    }

    #[test]
    fn d_stroke_is_an_independent_letter() {
        assert_eq!(
            VietnameseGlyph::DStroke(LetterCase::Lower).render(Normalization::Nfc),
            "đ"
        );
        assert_eq!(
            VietnameseGlyph::DStroke(LetterCase::Lower).render(Normalization::Nfd),
            "đ"
        );
        assert_eq!(
            VietnameseGlyph::DStroke(LetterCase::Upper).render(Normalization::Nfc),
            "Đ"
        );
        assert_eq!(
            VietnameseGlyph::DStroke(LetterCase::Upper).render(Normalization::Nfd),
            "Đ"
        );
        assert_eq!(normalize_vietnamese("đ", Normalization::Nfd), "đ");
        assert_eq!(normalize_vietnamese("Đ", Normalization::Nfc), "Đ");
        assert_eq!(normalize_vietnamese("d", Normalization::Nfc), "d");
        assert_eq!(normalize_vietnamese("d\n", Normalization::Nfd), "d\n");
    }

    #[test]
    fn parse_accepts_exactly_expected_scalars_in_bmp() {
        use std::collections::BTreeSet;

        let mut expected: BTreeSet<char> = BTreeSet::new();
        for case in GLYPH_CASES.iter() {
            for text in [case.lower, case.upper] {
                let mut chars = text.chars();
                let only = chars.next().expect("fixture is non-empty");
                assert!(
                    chars.next().is_none(),
                    "fixture must be one scalar: {text:?}"
                );
                expected.insert(only);
            }
        }
        expected.insert('đ');
        expected.insert('Đ');

        for scalar in 0..=0xFFFFu32 {
            let Some(ch) = char::from_u32(scalar) else {
                continue;
            };
            let mut buf = [0u8; 4];
            let text = ch.encode_utf8(&mut buf);
            assert_eq!(
                VietnameseGlyph::parse(text).is_some(),
                expected.contains(&ch),
                "U+{scalar:04X} ({ch:?})"
            );
        }
    }
}
