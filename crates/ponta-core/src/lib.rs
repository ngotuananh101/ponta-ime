#![forbid(unsafe_code)]

//! PontaIME's platform-independent Vietnamese composition core.
//!
//! Provides glyph recognition, orthographic analysis and logical Telex/VNI
//! transitions. Platform input classification and text delivery are external.

mod engine;
mod event;
pub mod orthography;
pub mod unicode;

pub use engine::Engine;
pub use event::{CoreError, Decision, Event, InputMethod, Mode, Options, Snapshot, Transition};
