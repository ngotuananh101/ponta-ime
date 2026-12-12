//! Project-authored spelling inventory; provenance is in `docs/ORTHOGRAPHY.md`.

pub(super) const ONSETS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh", "p",
    "ph", "r", "s", "t", "th", "tr", "v", "x",
];

#[derive(Clone, Copy)]
pub(super) enum OnsetScope {
    Any,
    InitialOrQu,
    QuOnly,
    Consonant,
    Gi,
}

impl OnsetScope {
    pub(super) fn allows(self, onset: &str) -> bool {
        match self {
            Self::Any => true,
            Self::InitialOrQu => matches!(onset, "" | "q"),
            Self::QuOnly => onset == "q",
            Self::Consonant => !onset.is_empty() && onset != "q",
            Self::Gi => onset == "gi",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Rime {
    pub(super) vowels: &'static str,
    pub(super) codas: &'static [&'static str],
    pub(super) medial: bool,
    pub(super) scope: OnsetScope,
    host: usize,
    open_split: bool,
}

impl Rime {
    pub(super) fn allows_medial_with_coda(self, onset: &str, coda: &str) -> bool {
        // V1-QU has its own finite nucleus/final scope. Reserved u must not
        // turn an unrelated ordinary row into a complete qu spelling.
        if onset == "q" {
            return match self.vowels {
                "a" | "ai" | "ao" | "au" | "ay" | "ă" | "â" | "ây" | "e" | "eo" | "ê" | "êu"
                | "i" | "ô" | "ơ" | "ơi" | "y" => true,
                "yê" => matches!(coda, "n" | "t"),
                _ => false,
            };
        }
        // Preserve the accepted bare â/ấ Unicode and tone-host contract.
        // Other open â is limited to the reserved-qu row above.
        if self.vowels == "â" && coda.is_empty() && !onset.is_empty() {
            return false;
        }
        if self.vowels == "y" && !matches!(onset, "" | "h" | "k" | "l" | "m" | "s" | "t") {
            return false;
        }
        if self.vowels == "oo" && onset.is_empty() {
            return false;
        }
        if matches!(self.vowels, "uya" | "uyu") && onset != "kh" {
            return false;
        }
        if self.vowels == "uyê" && !matches!(coda, "n" | "t") {
            return false;
        }
        if !self.medial {
            return true;
        }
        // Written exceptions to the ordinary onset + onglide inventory.
        // Match the whole rime so a licensed loan spelling does not enable
        // every other coda on the same sequence (e.g. buýt but not *buyn).
        match onset {
            "b" | "m" | "p" | "ph" | "v" | "g" | "gi" => matches!(
                (onset, self.vowels, coda),
                ("b" | "p" | "g", "oa", "")
                    | ("b", "uy", "t")
                    | ("ph", "uy", "")
                    | ("v", "oa", "n")
            ),
            _ => true,
        }
    }

    pub(super) fn hosts(self, coda: &str) -> [usize; 2] {
        if coda.is_empty() && self.open_split {
            [0, 1]
        } else {
            [self.host; 2]
        }
    }
}

use OnsetScope::{Any, Consonant, InitialOrQu};

const fn rime(vowels: &'static str, codas: &'static [&'static str], host: usize) -> Rime {
    Rime {
        vowels,
        codas,
        medial: false,
        scope: Any,
        host,
        open_split: false,
    }
}

const fn glide(
    vowels: &'static str,
    codas: &'static [&'static str],
    host: usize,
    open_split: bool,
) -> Rime {
    Rime {
        medial: true,
        open_split,
        ..rime(vowels, codas, host)
    }
}

const OPEN: &[&str] = &[""];
const VELAR: &[&str] = &["m", "n", "ng", "p", "t", "c"];
const OPEN_VELAR: &[&str] = &["", "m", "n", "ng", "p", "t", "c"];

// The vowel field spells all contiguous vowels, including any onglide and
// offglide. Only the onglide is split out of the reported nucleus. An empty
// coda licenses a closed spelling with an offglide or an open spelling with
// no final; neither can then take an additional consonant coda.
pub(super) const RIMES: &[Rime] = &[
    rime("a", &["", "m", "n", "ng", "nh", "p", "t", "c", "ch"], 0),
    rime("ă", VELAR, 0),
    rime("â", OPEN_VELAR, 0),
    rime("e", OPEN_VELAR, 0),
    rime("ê", &["", "m", "n", "nh", "p", "t", "ch"], 0),
    // Written gi shares its i with iê: giếng, giết, giễu.
    Rime {
        scope: OnsetScope::Gi,
        ..rime("ê", &["ng", "c"], 0)
    },
    Rime {
        scope: OnsetScope::Gi,
        ..rime("êu", OPEN, 0)
    },
    rime("i", &["", "m", "n", "nh", "p", "t", "ch"], 0),
    rime("o", OPEN_VELAR, 0),
    rime("ô", OPEN_VELAR, 0),
    rime("ơ", &["", "m", "n", "p", "t"], 0),
    rime("u", OPEN_VELAR, 0),
    rime("ư", &["", "m", "n", "ng", "t", "c"], 0),
    rime("y", OPEN, 0),
    Rime {
        scope: OnsetScope::QuOnly,
        ..rime("y", &["t", "ch", "nh"], 0)
    },
    rime("ai", OPEN, 0),
    rime("ao", OPEN, 0),
    rime("au", OPEN, 0),
    rime("ay", OPEN, 0),
    rime("âu", OPEN, 0),
    rime("ây", OPEN, 0),
    rime("eo", OPEN, 0),
    rime("êu", OPEN, 0),
    rime("ia", OPEN, 0),
    Rime {
        scope: Consonant,
        ..rime("iê", VELAR, 1)
    },
    Rime {
        scope: Consonant,
        ..rime("iêu", OPEN, 1)
    },
    rime("iu", OPEN, 0),
    rime("oi", OPEN, 0),
    rime("oo", &["ng", "c"], 1),
    rime("ôi", OPEN, 0),
    rime("ơi", OPEN, 0),
    rime("ua", OPEN, 0),
    rime("ui", OPEN, 0),
    rime("uô", &["m", "n", "ng", "t", "c"], 1),
    rime("uôi", OPEN, 1),
    rime("ưa", OPEN, 0),
    rime("ưi", OPEN, 0),
    rime("ưu", OPEN, 0),
    rime("ươ", VELAR, 1),
    rime("ươi", OPEN, 1),
    rime("ươu", OPEN, 1),
    Rime {
        scope: InitialOrQu,
        ..rime("yê", VELAR, 1)
    },
    Rime {
        scope: InitialOrQu,
        ..rime("yêu", OPEN, 1)
    },
    glide(
        "oa",
        &["", "m", "n", "ng", "nh", "p", "t", "c", "ch"],
        1,
        true,
    ),
    glide("oai", OPEN, 1, false),
    glide("oao", OPEN, 1, false),
    glide("oay", OPEN, 1, false),
    glide("oă", VELAR, 1, false),
    glide("oe", &["", "n", "t"], 1, true),
    glide("oeo", OPEN, 1, false),
    glide("uâ", &["n", "ng", "t", "c"], 1, false),
    glide("uây", OPEN, 1, false),
    glide("uê", &["", "nh", "ch"], 1, false),
    glide("uơ", OPEN, 1, false),
    glide("uy", &["", "n", "nh", "p", "t", "ch"], 1, true),
    glide("uya", OPEN, 1, false),
    glide("uyê", VELAR, 2, false),
    glide("uyu", OPEN, 1, false),
];
