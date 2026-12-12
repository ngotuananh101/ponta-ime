//! Development-only input event fuzz harness. The C++ shim owns the buffer ABI.
use ponta_core::orthography::{TonePolicy, ValidationPolicy};
use ponta_core::unicode::Normalization;
use ponta_core::{CoreError, Decision, Engine, Event, InputMethod, Mode, Options, Snapshot};
use std::str;
use unicode_segmentation::UnicodeSegmentation;

const TEXT: [&str; 24] = [
    "a",
    "e",
    "s",
    "f",
    "w",
    "z",
    "n",
    "d",
    "u",
    "o",
    "i",
    "q",
    "1",
    "2",
    "6",
    "7",
    "9",
    " ",
    "👩‍🔬",
    "ữ",
    "o\u{31b}\u{300}",
    "\u{301}",
    "\r\n",
    "λ",
];
const KEYS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,!?-_";

fn options(method: InputMethod, bits: u8) -> Options {
    Options {
        input_method: method,
        mode: if bits & 1 == 0 {
            Mode::Vietnamese
        } else {
            Mode::English
        },
        tone_policy: if bits & 2 == 0 {
            TonePolicy::A
        } else {
            TonePolicy::B
        },
        validation: if bits & 4 == 0 {
            ValidationPolicy::FreeMarking
        } else {
            ValidationPolicy::StrictStructure
        },
        output_normalization: if bits & 8 == 0 {
            Normalization::Nfc
        } else {
            Normalization::Nfd
        },
    }
}

struct Harness {
    engine: Engine,
    replay: Engine,
    before: Snapshot,
}

impl Harness {
    fn new(options: Options) -> Self {
        let engine = Engine::new(options);
        Self {
            before: engine.snapshot(),
            engine,
            replay: Engine::new(options),
        }
    }

    fn step(&mut self, event: Event<'_>) {
        let before = &self.before;
        let actual = self.engine.handle(event);
        assert_eq!(actual, self.replay.handle(event));
        let after = self.engine.snapshot();
        assert_eq!(after, self.replay.snapshot());
        if let Event::Text(text) = event
            && text.graphemes(true).take(2).count() != 1
        {
            assert_eq!(actual, Err(CoreError::InvalidText));
            assert_eq!(after, *before);
            return;
        }
        let step = actual.unwrap();
        assert_eq!(step.previous_revision, before.revision);
        assert_eq!(step.revision, before.revision + 1);
        assert_eq!(step.revision, after.revision);
        assert_eq!(step.previous_composition, before.composition);
        assert_eq!(step.composition, after.composition);
        assert_ne!(step.committed.as_deref(), Some(""));
        assert!(after.composition.graphemes(true).count() <= 256);
        assert_eq!(after.composition.is_empty(), after.raw.is_empty());
        match event {
            Event::Text(text) if step.decision == Decision::Consumed => {
                assert_eq!(after.raw, format!("{}{text}", before.raw));
                assert_eq!(step.committed, None);
            }
            Event::Text(_) | Event::Boundary if step.decision == Decision::PassThrough => {
                assert!(after.raw.is_empty());
                if before.raw.is_empty() {
                    assert_eq!(step.committed, None);
                } else {
                    assert!(
                        step.committed
                            .as_ref()
                            .is_some_and(|s| s == &before.raw || s == &before.composition)
                    );
                }
            }
            Event::RestoreRaw => {
                assert_eq!(
                    step.committed.as_deref(),
                    (!before.raw.is_empty()).then_some(before.raw.as_str())
                );
                assert_eq!(step.decision, Decision::Consumed);
                assert!(after.raw.is_empty());
            }
            Event::Cancel => {
                assert_eq!(step.decision, Decision::Consumed);
                assert!(after.raw.is_empty());
                assert_eq!(step.committed, None);
            }
            _ => {}
        }
        self.before = after;
    }
}

fn stream(data: &[u8], fixed: Option<InputMethod>, unicode: bool) {
    let Some((&header, mut rest)) = data.split_first() else {
        return;
    };
    let method = fixed.unwrap_or(if header & 16 == 0 {
        InputMethod::Telex
    } else {
        InputMethod::Vni
    });
    let mut harness = Harness::new(options(method, header));
    let mut budget = 512;
    while let Some((&byte, tail)) = rest.split_first() {
        if budget == 0 {
            break;
        }
        budget -= 1;
        rest = tail;
        match byte {
            0..=119 => {
                let text = if byte < 72 && !unicode {
                    str::from_utf8(&KEYS[usize::from(byte) % KEYS.len()..][..1]).unwrap()
                } else {
                    TEXT[usize::from(byte) % TEXT.len()]
                };
                harness.step(Event::Text(text));
            }
            120..=130 => harness.step(Event::Undo),
            131..=141 => harness.step(Event::Backspace),
            142..=146 => harness.step(Event::Commit),
            147..=151 => harness.step(Event::RestoreRaw),
            152..=155 => harness.step(Event::Cancel),
            156..=159 => harness.step(Event::Boundary),
            160..=163 => harness.step(Event::SetMode(if byte & 1 == 0 {
                Mode::Vietnamese
            } else {
                Mode::English
            })),
            164..=179 => {
                let selected = fixed.unwrap_or(if byte & 1 == 0 {
                    InputMethod::Telex
                } else {
                    InputMethod::Vni
                });
                harness.step(Event::SetOptions(options(selected, byte - 164)));
            }
            180..=252 => {
                let (payload, tail) = rest.split_at(usize::from(byte - 179).min(rest.len()));
                rest = tail;
                if let Ok(text) = str::from_utf8(payload) {
                    if unicode && byte & 1 == 0 {
                        for egc in text.graphemes(true) {
                            harness.step(Event::Text(egc));
                        }
                    } else {
                        harness.step(Event::Text(text));
                    }
                }
            }
            253 => harness.step(Event::Text("")),
            // Long paths use explicit smoke inputs, not a common opcode in the short campaign.
            254 | 255 if rest == b"Ponta M4 long path" => {
                harness.step(Event::SetOptions(options(method, 0)));
                harness.step(Event::Cancel);
                if byte == 254 {
                    for _ in 0..257 {
                        harness.step(Event::Text("b"));
                    }
                } else {
                    harness.step(Event::Text("a"));
                    let keys = if method == InputMethod::Telex {
                        ["s", "f"]
                    } else {
                        ["1", "2"]
                    };
                    for i in 0..1024 {
                        harness.step(Event::Text(keys[i % 2]));
                    }
                }
                break;
            }
            _ => harness.step(Event::Text("a\u{301}b")),
        }
    }
    harness.step(Event::RestoreRaw);
}

/// # Safety
/// The fuzzer calls this with a readable buffer of `len` bytes for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ponta_fuzz(data: *const u8, len: usize, target: u32) {
    let bytes = if len == 0 {
        &[]
    } else {
        // SAFETY: The shim forwards libFuzzer's live input buffer unchanged.
        unsafe { std::slice::from_raw_parts(data, len) }
    };
    match target {
        0 => stream(bytes, Some(InputMethod::Telex), false),
        1 => stream(bytes, Some(InputMethod::Vni), false),
        2 => stream(bytes, None, true),
        _ => stream(bytes, None, false),
    }
}
