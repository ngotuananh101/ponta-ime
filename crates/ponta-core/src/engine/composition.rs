use std::sync::Arc;

use crate::{
    Options,
    orthography::{SyllableStatus, ValidationPolicy, analyze},
    unicode::{LetterCase, Normalization, Tone, VietnameseGlyph, Vowel},
};

use super::{history::History, methods::decode, transform::apply};

const MAX_GLYPHS: usize = 256;
const MAX_EVENTS: usize = 1024;

pub(super) type Id = u64;

// Present form, independent of the original spelling. A vowel's pending
// supplied tone is distinct from the syllable's single managed tone.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    Ascii(u8),
    Vowel {
        vowel: Vowel,
        shape_action: Option<ShapeAction>,
    },
    Stroke {
        case: LetterCase,
        action: Option<Id>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ShapeAction {
    Single,
    Pair(Id),
}

#[derive(Clone)]
pub(super) struct Glyph {
    pub(super) id: Id,
    spelling: Arc<str>,
    supplied: Form,
    pub(super) form: Form,
}

impl Glyph {
    pub(super) fn parse(id: Id, text: &str) -> Option<Self> {
        let form = match text.as_bytes() {
            [ascii] if ascii.is_ascii_alphanumeric() => match VietnameseGlyph::parse(text) {
                Some(VietnameseGlyph::Vowel(vowel)) => Form::Vowel {
                    vowel,
                    shape_action: None,
                },
                _ => Form::Ascii(*ascii),
            },
            _ => match VietnameseGlyph::parse(text)? {
                VietnameseGlyph::Vowel(vowel) => Form::Vowel {
                    vowel,
                    shape_action: None,
                },
                VietnameseGlyph::DStroke(case) => Form::Stroke { case, action: None },
            },
        };
        Some(Self {
            id,
            spelling: Arc::from(text),
            supplied: form,
            form,
        })
    }

    pub(super) fn vowel(&self) -> Option<Vowel> {
        match self.form {
            Form::Vowel { vowel, .. } => Some(vowel),
            _ => None,
        }
    }

    pub(super) fn has_supplied_tone(&self) -> bool {
        matches!(self.supplied, Form::Vowel { vowel, .. } if vowel.tone() != Tone::None)
    }

    pub(super) fn shape_action(&self) -> Option<ShapeAction> {
        match self.form {
            Form::Vowel { shape_action, .. } => shape_action,
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct ManagedTone {
    pub(super) tone: Tone,
    pub(super) host: Id,
    // None for a tone supplied in Unicode; otherwise the first method event
    // in this cohort, even after a different tone supersedes its effect.
    pub(super) cohort: Option<Id>,
}

#[derive(Clone, Default)]
pub(super) struct Projection {
    pub(super) glyphs: Vec<Glyph>,
    pub(super) tone: Option<ManagedTone>,
    pub(super) locked: bool,
}

impl Projection {
    pub(super) fn has_literal_digit(&self) -> bool {
        self.glyphs
            .iter()
            .any(|glyph| matches!(glyph.form, Form::Ascii(key) if key.is_ascii_digit()))
    }

    pub(super) fn visible_tone_count(&self) -> usize {
        usize::from(self.tone.is_some())
            + self
                .glyphs
                .iter()
                .filter(|glyph| {
                    glyph
                        .vowel()
                        .is_some_and(|vowel| vowel.tone() != Tone::None)
                })
                .count()
    }

    pub(super) fn render(&self, normalization: Normalization) -> String {
        let ambiguous = self.visible_tone_count() > 1;
        let mut out = String::new();
        for glyph in &self.glyphs {
            let managed = self.tone.filter(|tone| tone.host == glyph.id);
            match glyph.form {
                Form::Ascii(key) => out.push(char::from(key)),
                Form::Stroke { case, .. } => {
                    out.push_str(&VietnameseGlyph::DStroke(case).render(normalization));
                }
                Form::Vowel { vowel, .. } => {
                    let rendered = managed
                        .and_then(|tone| {
                            Vowel::new(vowel.base(), vowel.diacritic(), tone.tone, vowel.case())
                        })
                        .unwrap_or(vowel);
                    // Retain even a nonpreferred normalization for unchanged
                    // supplied marks while multiple tones are visible.
                    if ambiguous
                        && matches!(glyph.supplied, Form::Vowel { vowel: original, .. } if original == rendered)
                    {
                        out.push_str(&glyph.spelling);
                    } else {
                        out.push_str(&VietnameseGlyph::Vowel(rendered).render(normalization));
                    }
                }
            }
        }
        out
    }

    pub(super) fn relocate(&mut self, options: Options) {
        if self.locked || self.visible_tone_count() != 1 {
            return;
        }
        // Import only a lone supplied tone. Clear it from its original form
        // when it becomes managed so deleting its new host cannot revive it.
        if self.tone.is_none()
            && let Some(glyph) = self.glyphs.iter_mut().find(|glyph| {
                glyph
                    .vowel()
                    .is_some_and(|vowel| vowel.tone() != Tone::None)
            })
            && let Form::Vowel {
                vowel,
                shape_action,
            } = glyph.form
            && let Some(unmarked) =
                Vowel::new(vowel.base(), vowel.diacritic(), Tone::None, vowel.case())
        {
            self.tone = Some(ManagedTone {
                tone: vowel.tone(),
                host: glyph.id,
                cohort: None,
            });
            glyph.form = Form::Vowel {
                vowel: unmarked,
                shape_action,
            };
        }
        let target = analyze(&self.render_for_analysis())
            .tone_target(options.tone_policy, options.validation);
        if let Some(tone) = self.tone.as_mut()
            && let Some(glyph) = target.and_then(|index| self.glyphs.get(index))
        {
            tone.host = glyph.id;
        }
    }

    // Analysis needs the current tone for checked codas. Use NFC regardless
    // of the caller-facing normalization; the glyph positions are unchanged.
    pub(super) fn render_for_analysis(&self) -> String {
        self.render(Normalization::Nfc)
    }
}

#[derive(Default)]
pub(super) struct Composition {
    projection: Projection,
    history: History,
}

impl Composition {
    pub(super) fn is_empty(&self) -> bool {
        self.projection.glyphs.is_empty()
    }

    pub(super) fn raw(&self) -> String {
        self.history.raw()
    }

    pub(super) fn render(&self, options: Options) -> String {
        self.projection.render(options.output_normalization)
    }

    pub(super) fn resolve(&mut self, options: Options, exact_raw: bool) -> Option<String> {
        let old = std::mem::take(self);
        if old.is_empty() {
            return None;
        }
        if exact_raw
            || (options.validation == ValidationPolicy::StrictStructure
                && analyze(&old.projection.render_for_analysis()).status()
                    != SyllableStatus::CompleteValid)
        {
            Some(old.raw())
        } else {
            Some(old.render(options))
        }
    }

    pub(super) fn admit(&mut self, glyph: Glyph, options: Options) -> bool {
        // All accepted candidates increment the retained-event count, even
        // ones whose only visible change is to a single existing glyph.
        if self.history.len() == MAX_EVENTS {
            return false;
        }
        let command = match glyph.spelling.as_bytes() {
            [key] if !self.projection.locked && !self.projection.has_literal_digit() => {
                decode(options.input_method, *key)
            }
            _ => None,
        };
        let applied = command.and_then(|command| apply(&self.projection, command, &glyph, options));
        if let Some((candidate, owners)) = applied {
            if candidate.glyphs.len() > MAX_GLYPHS {
                return false;
            }
            self.history.record_operation(
                glyph.id,
                glyph.spelling,
                owners,
                &self.projection,
                &candidate,
            );
            self.projection = candidate;
        } else {
            if self.projection.glyphs.len() == MAX_GLYPHS {
                return false;
            }
            self.history
                .record_literal(glyph.id, Arc::clone(&glyph.spelling));
            self.projection.glyphs.push(glyph);
            self.projection.relocate(options);
        }
        true
    }

    pub(super) fn backspace(&mut self, options: Options) -> bool {
        let Some(glyph) = self.projection.glyphs.pop() else {
            return false;
        };
        self.history.erase(glyph.id, self.projection.tone);
        if self
            .projection
            .tone
            .is_some_and(|tone| tone.host == glyph.id)
        {
            self.projection.tone = None;
        }
        if self.is_empty() {
            *self = Self::default();
        } else {
            self.projection.relocate(options);
        }
        true
    }

    pub(super) fn undo(&mut self, options: Options) -> bool {
        if let Some(checkpoint) = self.history.undo() {
            // Later appends were literal, including while escape-locked.
            // Keep their placement and original spelling; never decode them.
            self.projection
                .glyphs
                .retain(|glyph| glyph.id != checkpoint.trigger);
            for glyph in &mut self.projection.glyphs {
                if glyph.id > checkpoint.trigger {
                    // A unique supplied tone may have been imported (and
                    // moved) after the checkpoint. Reattach its original
                    // literal model before reanalyzing the combined result.
                    glyph.form = glyph.supplied;
                }
            }
            for (id, form) in checkpoint.previous_forms {
                if let Some(glyph) = self
                    .projection
                    .glyphs
                    .iter_mut()
                    .find(|glyph| glyph.id == id)
                {
                    glyph.form = form;
                }
            }
            self.projection.tone = checkpoint.before_tone;
            self.projection.locked = checkpoint.before_lock;
            self.projection.relocate(options);
        }
        !self.is_empty()
    }
}
