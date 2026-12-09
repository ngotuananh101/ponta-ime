#![forbid(unsafe_code)]

//! PontaIME's platform-independent Vietnamese Unicode layer.
//!
//! Provides the glyph model and NFC/NFD rendering for recognized clusters.
//! It does not implement input methods, syllable rules, or delivery.

pub mod unicode;
