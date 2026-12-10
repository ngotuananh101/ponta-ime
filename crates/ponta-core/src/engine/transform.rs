use crate::{
    Options,
    orthography::{SyllableStatus, ValidationPolicy, analyze},
    unicode::{Diacritic, LetterCase, Tone, Vowel, VowelBase},
};

use super::{
    composition::{Form, Glyph, ManagedTone, Projection, ShapeAction},
    history::Owners,
    methods::{Command, ShapeRequest},
};

/// A staged change never mutates raw entries or existing checkpoints. Only a
/// successful admission publishes it; an overflow discards it in full.
pub(super) fn apply(
    before: &Projection,
    command: Command,
    trigger: &Glyph,
    options: Options,
) -> Option<(Projection, Owners)> {
    let (mut next, owners) = match command {
        Command::Tone(tone) => mark_tone(before, tone, trigger, options)?,
        Command::Shape(request) => mark_shape(before, request, trigger, options)?,
        Command::Stroke { immediate } => stroke(before, trigger, immediate)?,
        Command::Remove => remove(before)?,
    };
    if !next.locked
        && options.validation == ValidationPolicy::StrictStructure
        && analyze(&next.render_for_analysis()).status() == SyllableStatus::Invalid
    {
        return None;
    }
    next.relocate(options);
    Some((next, owners))
}

fn escape(mut next: Projection, trigger: &Glyph) -> (Projection, Owners) {
    next.locked = true;
    next.glyphs.push(trigger.clone());
    (next, Owners::glyph(trigger.id))
}

fn mark_tone(
    before: &Projection,
    tone: Tone,
    trigger: &Glyph,
    options: Options,
) -> Option<(Projection, Owners)> {
    if before.visible_tone_count() > 1 {
        return None;
    }
    let target = analyze(&before.render_for_analysis())
        .tone_target(options.tone_policy, options.validation)?;
    let host = before.glyphs.get(target)?.id;
    let mut next = before.clone();
    if let Some(previous) = before.tone
        && previous.tone == tone
    {
        if previous.cohort.is_none() || previous.host != host {
            return None;
        }
        next.tone = None;
        return Some(escape(next, trigger));
    }
    let cohort = before
        .tone
        .and_then(|tone| tone.cohort)
        .unwrap_or(trigger.id);
    next.tone = Some(ManagedTone {
        tone,
        host,
        cohort: Some(cohort),
    });
    Some((next, Owners::Tone(cohort)))
}

fn stroke(before: &Projection, trigger: &Glyph, immediate: bool) -> Option<(Projection, Owners)> {
    if immediate && before.glyphs.len() != 1 {
        return None;
    }
    let first = before.glyphs.first()?;
    let mut next = before.clone();
    next.glyphs[0].form = match first.form {
        Form::Ascii(b'd') => Form::Stroke {
            case: LetterCase::Lower,
            action: Some(trigger.id),
        },
        Form::Ascii(b'D') => Form::Stroke {
            case: LetterCase::Upper,
            action: Some(trigger.id),
        },
        Form::Stroke {
            case,
            action: Some(_),
        } => {
            next.glyphs[0].form = unstroked(case);
            return Some(escape(next, trigger));
        }
        _ => return None,
    };
    Some((next, Owners::glyph(first.id)))
}

fn unstroked(case: LetterCase) -> Form {
    Form::Ascii(match case {
        LetterCase::Lower => b'd',
        LetterCase::Upper => b'D',
    })
}

fn remove(before: &Projection) -> Option<(Projection, Owners)> {
    let mut next = before.clone();
    let mut owners = Vec::new();
    for glyph in &mut next.glyphs {
        let plain = match glyph.form {
            Form::Vowel { vowel, .. }
                if vowel.diacritic() != Diacritic::None || vowel.tone() != Tone::None =>
            {
                let vowel = Vowel::new(vowel.base(), Diacritic::None, Tone::None, vowel.case())?;
                Some(Form::Vowel {
                    vowel,
                    shape_action: None,
                })
            }
            Form::Stroke { case, .. } => Some(unstroked(case)),
            _ => None,
        };
        if let Some(plain) = plain {
            glyph.form = plain;
            owners.push(glyph.id);
        } else if before.tone.is_some_and(|tone| tone.host == glyph.id) {
            owners.push(glyph.id);
        }
    }
    next.tone = None;
    (!owners.is_empty()).then_some((next, Owners::Glyphs(owners)))
}

fn mark_shape(
    before: &Projection,
    request: ShapeRequest,
    trigger: &Glyph,
    options: Options,
) -> Option<(Projection, Owners)> {
    if matches!(
        request,
        ShapeRequest::TelexW | ShapeRequest::Mark(Diacritic::Horn)
    ) {
        match horn_pair(before) {
            PairTarget::Found(indices) => {
                return apply_shape(before, &indices, Diacritic::Horn, trigger);
            }
            PairTarget::Ambiguous => return None,
            PairTarget::Absent => {}
        }
    }
    let (index, mark) = match request {
        ShapeRequest::TailCircumflex(base) => {
            let index = before.glyphs.len().checked_sub(1)?;
            if before.glyphs[index].vowel()?.base() != base || reserved_glide(before, index) {
                return None;
            }
            (index, Diacritic::Circumflex)
        }
        _ => choose_shape_target(before, request, options.validation)?,
    };
    apply_shape(before, &[index], mark, trigger)
}

fn reserved_glide(before: &Projection, index: usize) -> bool {
    if index != 1 {
        return false;
    }
    let Some(vowel) = before.glyphs[index].vowel() else {
        return false;
    };
    match before.glyphs[0].form {
        Form::Ascii(b'q' | b'Q') => vowel.base() == VowelBase::U,
        Form::Ascii(b'g' | b'G') => {
            vowel.base() == VowelBase::I && before.glyphs.get(2).and_then(Glyph::vowel).is_some()
        }
        _ => false,
    }
}

fn requested_mark(request: ShapeRequest, vowel: Vowel) -> Option<Diacritic> {
    let mark = match request {
        ShapeRequest::TelexW if vowel.base() == VowelBase::A => Diacritic::Breve,
        ShapeRequest::TelexW => Diacritic::Horn,
        ShapeRequest::Mark(mark) => mark,
        ShapeRequest::TailCircumflex(_) => return None,
    };
    Vowel::new(vowel.base(), mark, vowel.tone(), vowel.case()).map(|_| mark)
}

fn choose_shape_target(
    before: &Projection,
    request: ShapeRequest,
    validation: ValidationPolicy,
) -> Option<(usize, Diacritic)> {
    let analysis = analyze(&before.render_for_analysis());
    let eligible = before
        .glyphs
        .iter()
        .enumerate()
        .filter_map(|(index, glyph)| {
            if reserved_glide(before, index) {
                return None;
            }
            Some((index, requested_mark(request, glyph.vowel()?)?))
        });
    if let Some(structure) = analysis.structure() {
        return unique(eligible.filter(|(index, _)| structure.nucleus.contains(index)));
    }
    if analysis.status() == SyllableStatus::Invalid {
        return (validation == ValidationPolicy::FreeMarking)
            .then(|| unique(eligible))
            .flatten();
    }
    // In a viable but unsettled prefix, only a unique prospective nucleus
    // can confirm targeting. A conflicting mark is still a competitor; if
    // selected, apply_shape will reject rather than replace the old shape.
    unique(eligible.filter(|&(index, mark)| {
        let mut candidate = before.clone();
        if set_shape(&mut candidate.glyphs[index], mark, None).is_none() {
            return false;
        }
        analyze(&candidate.render_for_analysis())
            .structure()
            .is_some_and(|structure| structure.nucleus.contains(&index))
    }))
}

fn unique<T>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let first = values.next()?;
    values.next().is_none().then_some(first)
}

enum PairTarget {
    Absent,
    Ambiguous,
    Found([usize; 2]),
}

fn horn_pair(before: &Projection) -> PairTarget {
    let mut found = None;
    for (index, pair) in before.glyphs.windows(2).enumerate() {
        let [left, right] = pair else { continue };
        if reserved_glide(before, index)
            || reserved_glide(before, index + 1)
            || left.vowel().map(|vowel| vowel.base()) != Some(VowelBase::U)
            || right.vowel().map(|vowel| vowel.base()) != Some(VowelBase::O)
        {
            continue;
        }
        // The unshaped spelling (or uơ) can have different medial ranges.
        // Structural evidence is about the exact proposed shaped spelling.
        let mut proposed = before.clone();
        for glyph in &mut proposed.glyphs[index..=index + 1] {
            if set_shape(glyph, Diacritic::Horn, None).is_none() {
                return PairTarget::Ambiguous;
            }
        }
        let analysis = analyze(&proposed.render_for_analysis());
        match analysis.structure() {
            Some(structure)
                if structure.nucleus.contains(&index)
                    && structure.nucleus.contains(&(index + 1)) =>
            {
                if found.replace([index, index + 1]).is_some() {
                    return PairTarget::Ambiguous;
                }
            }
            None if analysis.status() != SyllableStatus::Invalid => return PairTarget::Ambiguous,
            _ => {}
        }
    }
    found.map_or(PairTarget::Absent, PairTarget::Found)
}

fn set_shape(glyph: &mut Glyph, mark: Diacritic, action: Option<ShapeAction>) -> Option<()> {
    let vowel = glyph.vowel()?;
    let vowel = Vowel::new(vowel.base(), mark, vowel.tone(), vowel.case())?;
    glyph.form = Form::Vowel {
        vowel,
        shape_action: action,
    };
    Some(())
}

fn apply_shape(
    before: &Projection,
    indices: &[usize],
    mark: Diacritic,
    trigger: &Glyph,
) -> Option<(Projection, Owners)> {
    // While tone ownership is ambiguous, do not rewrite any supplied
    // toned glyph through a shape operation. Removal is a separate command.
    if before.visible_tone_count() > 1
        && indices
            .iter()
            .any(|&index| before.glyphs[index].has_supplied_tone())
    {
        return None;
    }
    let mut adds_shape = false;
    for &index in indices {
        match before.glyphs[index].vowel()?.diacritic() {
            Diacritic::None => adds_shape = true,
            existing if existing == mark => {}
            _ => return None,
        }
    }
    let mut next = before.clone();
    if adds_shape {
        let action = match indices {
            [_] => ShapeAction::Single,
            _ => ShapeAction::Pair(trigger.id),
        };
        let mut owners = Vec::with_capacity(indices.len());
        for &index in indices {
            let glyph = &mut next.glyphs[index];
            // A shared trigger owns the whole pair, but does not change the
            // origin or repeat identity of a horn that was already present.
            if glyph.vowel()?.diacritic() == Diacritic::None {
                set_shape(glyph, mark, Some(action))?;
            }
            owners.push(glyph.id);
        }
        Some((next, Owners::Glyphs(owners)))
    } else {
        let first = before.glyphs[*indices.first()?].shape_action()?;
        let repeat = match (indices, first) {
            ([_], ShapeAction::Single) => true,
            ([_, right], _) => match before.glyphs[*right].shape_action() {
                Some(second @ ShapeAction::Pair(_)) => {
                    first == second || first == ShapeAction::Single
                }
                Some(ShapeAction::Single) => matches!(first, ShapeAction::Pair(_)),
                None => false,
            },
            _ => false,
        };
        if !repeat {
            return None;
        }
        for &index in indices {
            set_shape(&mut next.glyphs[index], Diacritic::None, None)?;
        }
        Some(escape(next, trigger))
    }
}
