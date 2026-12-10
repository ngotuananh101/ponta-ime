//! Typed, platform-independent composition events and effects.

use std::fmt;

use crate::{
    orthography::{TonePolicy, ValidationPolicy},
    unicode::Normalization,
};

/// Whether text is composed or passed through unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Vietnamese,
    English,
}

/// Explicit input method; the engine never detects language or syntax.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputMethod {
    #[default]
    Telex,
    Vni,
}

/// Effective settings for one owned composition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub mode: Mode,
    pub input_method: InputMethod,
    pub tone_policy: TonePolicy,
    pub validation: ValidationPolicy,
    pub output_normalization: Normalization,
}

/// A logical event. Any original platform event stays with the caller.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Event<'a> {
    /// The exact spelling of one nonempty extended grapheme cluster.
    Text(&'a str),
    Backspace,
    Undo,
    RestoreRaw,
    Commit,
    Cancel,
    Boundary,
    SetMode(Mode),
    SetOptions(Options),
}

/// Whether the caller may forward the original event after composition effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Consumed,
    PassThrough,
}

/// A rejected event has no effects and leaves the engine unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreError {
    InvalidText,
    RevisionExhausted,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidText => "text must contain exactly one extended grapheme cluster",
            Self::RevisionExhausted => "composition revision exhausted",
        })
    }
}

impl std::error::Error for CoreError {}

/// Current composition and its retained, byte-exact raw input.
#[derive(PartialEq, Eq)]
pub struct Snapshot {
    pub revision: u64,
    pub options: Options,
    pub composition: String,
    pub raw: String,
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("revision", &self.revision)
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

/// Logical effects: finalize/commit, publish next preedit, then forward if
/// permitted. This value does not attest to application delivery.
#[derive(PartialEq, Eq)]
pub struct Transition {
    pub previous_revision: u64,
    pub revision: u64,
    pub previous_composition: String,
    pub composition: String,
    pub committed: Option<String>,
    pub decision: Decision,
}

impl fmt::Debug for Transition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Transition")
            .field("previous_revision", &self.previous_revision)
            .field("revision", &self.revision)
            .field("has_commit", &self.committed.is_some())
            .field("decision", &self.decision)
            .finish_non_exhaustive()
    }
}
