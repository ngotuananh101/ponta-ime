use crate::{
    InputMethod,
    unicode::{Diacritic, Tone, VowelBase},
};

#[derive(Clone, Copy)]
pub(super) enum Command {
    Tone(Tone),
    Shape(ShapeRequest),
    Stroke { immediate: bool },
    Remove,
}

#[derive(Clone, Copy)]
pub(super) enum ShapeRequest {
    TailCircumflex(VowelBase),
    TelexW,
    Mark(Diacritic),
}

pub(super) fn decode(method: InputMethod, ascii_key: u8) -> Option<Command> {
    use Command::{Remove, Shape, Stroke};
    use ShapeRequest::{Mark, TailCircumflex, TelexW};

    Some(match (method, ascii_key.to_ascii_lowercase()) {
        (InputMethod::Telex, b's') | (InputMethod::Vni, b'1') => Command::Tone(Tone::Acute),
        (InputMethod::Telex, b'f') | (InputMethod::Vni, b'2') => Command::Tone(Tone::Grave),
        (InputMethod::Telex, b'r') | (InputMethod::Vni, b'3') => Command::Tone(Tone::HookAbove),
        (InputMethod::Telex, b'x') | (InputMethod::Vni, b'4') => Command::Tone(Tone::Tilde),
        (InputMethod::Telex, b'j') | (InputMethod::Vni, b'5') => Command::Tone(Tone::DotBelow),
        (InputMethod::Telex, b'a') => Shape(TailCircumflex(VowelBase::A)),
        (InputMethod::Telex, b'e') => Shape(TailCircumflex(VowelBase::E)),
        (InputMethod::Telex, b'o') => Shape(TailCircumflex(VowelBase::O)),
        (InputMethod::Telex, b'w') => Shape(TelexW),
        (InputMethod::Vni, b'6') => Shape(Mark(Diacritic::Circumflex)),
        (InputMethod::Vni, b'7') => Shape(Mark(Diacritic::Horn)),
        (InputMethod::Vni, b'8') => Shape(Mark(Diacritic::Breve)),
        (InputMethod::Telex, b'd') => Stroke { immediate: true },
        (InputMethod::Vni, b'9') => Stroke { immediate: false },
        (InputMethod::Telex, b'z') | (InputMethod::Vni, b'0') => Remove,
        _ => return None,
    })
}
