#![forbid(unsafe_code)]

//! PontaIME's platform-independent Vietnamese Unicode and orthography primitives.
//!
//! Provides glyph recognition/rendering, syllable analysis and tone-target
//! selection. It does not implement input methods or delivery.

pub mod orthography;
pub mod unicode;
