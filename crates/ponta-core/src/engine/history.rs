use std::{collections::BTreeMap, sync::Arc};

use super::composition::{Form, Id, ManagedTone, Projection};

pub(super) enum Owners {
    Glyphs(Vec<Id>),
    Tone(Id),
}

impl Owners {
    pub(super) fn glyph(id: Id) -> Self {
        Self::Glyphs(vec![id])
    }
}

struct Entry {
    id: Id,
    spelling: Arc<str>,
    owners: Owners,
}

pub(super) struct Checkpoint {
    pub(super) trigger: Id,
    pub(super) before_tone: Option<ManagedTone>,
    pub(super) before_lock: bool,
    pub(super) previous_forms: Vec<(Id, Form)>,
    frozen_cohort: Option<Id>,
}

impl Checkpoint {
    fn new(trigger: Id, before: &Projection, after: &Projection) -> Self {
        Self {
            trigger,
            before_tone: before.tone,
            before_lock: before.locked,
            previous_forms: before
                .glyphs
                .iter()
                .zip(&after.glyphs)
                .filter(|(before, after)| before.form != after.form)
                .map(|(before, _)| (before.id, before.form))
                .collect(),
            frozen_cohort: None,
        }
    }
}

#[derive(Default)]
pub(super) struct History {
    entries: Vec<Entry>,
    checkpoints: Vec<Checkpoint>,
    // Superseded tone keys follow a live cohort without per-key rewrites. A
    // clear freezes that cohort's provenance on its last host; Undo thaws it.
    frozen_hosts: BTreeMap<Id, Id>,
}

impl History {
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn raw(&self) -> String {
        self.entries
            .iter()
            .map(|entry| entry.spelling.as_ref())
            .collect()
    }

    pub(super) fn record_literal(&mut self, id: Id, spelling: Arc<str>) {
        self.entries.push(Entry {
            id,
            spelling,
            owners: Owners::glyph(id),
        });
    }

    pub(super) fn record_operation(
        &mut self,
        id: Id,
        spelling: Arc<str>,
        owners: Owners,
        before: &Projection,
        after: &Projection,
    ) {
        let mut checkpoint = Checkpoint::new(id, before, after);
        if let Some(old) = before.tone
            && let Some(cohort) = old.cohort
            && after.tone.and_then(|new| new.cohort) != Some(cohort)
        {
            self.frozen_hosts.insert(cohort, old.host);
            checkpoint.frozen_cohort = Some(cohort);
        }
        self.checkpoints.push(checkpoint);
        self.entries.push(Entry {
            id,
            spelling,
            owners,
        });
    }

    pub(super) fn undo(&mut self) -> Option<Checkpoint> {
        let checkpoint = self.checkpoints.pop()?;
        self.entries.retain(|entry| entry.id != checkpoint.trigger);
        if let Some(cohort) = checkpoint.frozen_cohort {
            self.frozen_hosts.remove(&cohort);
        }
        Some(checkpoint)
    }

    pub(super) fn erase(&mut self, id: Id, active_tone: Option<ManagedTone>) {
        self.entries.retain_mut(|entry| match &mut entry.owners {
            Owners::Glyphs(ids) => {
                ids.retain(|&owner| owner != id);
                !ids.is_empty()
            }
            Owners::Tone(cohort) => {
                let host = active_tone
                    .filter(|tone| tone.cohort == Some(*cohort))
                    .map(|tone| tone.host)
                    .or_else(|| self.frozen_hosts.get(cohort).copied());
                host != Some(id)
            }
        });
        self.frozen_hosts.retain(|_, host| *host != id);
        self.checkpoints.clear();
    }
}
