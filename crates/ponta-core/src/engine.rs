//! Logical Vietnamese composition engine.

mod composition;
mod history;
mod methods;
mod transform;

use unicode_segmentation::UnicodeSegmentation;

use crate::{CoreError, Decision, Event, Mode, Options, Snapshot, Transition};

use self::composition::{Composition, Glyph};

/// The current owned composition and its ordered logical event stream.
pub struct Engine {
    revision: u64,
    options: Options,
    owned: Composition,
}

impl Engine {
    /// Creates an empty engine at revision zero.
    pub fn new(options: Options) -> Self {
        Self {
            revision: 0,
            options,
            owned: Composition::default(),
        }
    }

    /// Returns the current rendered and byte-exact retained raw projections.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            revision: self.revision,
            options: self.options,
            composition: self.owned.render(self.options),
            raw: self.owned.raw(),
        }
    }

    /// Processes an ordered logical event. Typed errors leave the engine
    /// untouched and authorize neither consumption nor delivery.
    pub fn handle(&mut self, event: Event<'_>) -> Result<Transition, CoreError> {
        if let Event::Text(text) = event {
            let mut clusters = text.graphemes(true);
            if clusters.next().is_none() || clusters.next().is_some() {
                return Err(CoreError::InvalidText);
            }
        }
        let previous_revision = self.revision;
        let revision = previous_revision
            .checked_add(1)
            .ok_or(CoreError::RevisionExhausted)?;
        let previous_composition = self.owned.render(self.options);
        let mut committed = None;
        let mut decision = Decision::Consumed;
        match event {
            Event::Text(text) if self.options.mode == Mode::Vietnamese => {
                let joins =
                    joins_tail(&self.owned.raw(), text) || joins_tail(&previous_composition, text);
                if joins {
                    committed = self.owned.resolve(self.options, true);
                    decision = Decision::PassThrough;
                } else {
                    let accepted = Glyph::parse(revision, text)
                        .is_some_and(|glyph| self.owned.admit(glyph, self.options));
                    if !accepted {
                        committed = self.owned.resolve(self.options, false);
                        decision = Decision::PassThrough;
                    }
                }
            }
            Event::Text(_) | Event::Boundary => {
                committed = self.owned.resolve(self.options, false);
                decision = Decision::PassThrough;
            }
            Event::Backspace => {
                if !self.owned.backspace(self.options) {
                    decision = Decision::PassThrough;
                }
            }
            Event::Undo => {
                if !self.owned.undo(self.options) {
                    decision = Decision::PassThrough;
                }
            }
            Event::Commit => committed = self.owned.resolve(self.options, false),
            Event::RestoreRaw => committed = self.owned.resolve(self.options, true),
            Event::Cancel => self.owned = Composition::default(),
            Event::SetMode(mode) => {
                if mode != self.options.mode {
                    committed = self.owned.resolve(self.options, false);
                    self.options.mode = mode;
                }
            }
            Event::SetOptions(options) => {
                if options != self.options {
                    committed = self.owned.resolve(self.options, false);
                    self.options = options;
                }
            }
        }
        self.revision = revision;
        Ok(Transition {
            previous_revision,
            revision,
            previous_composition,
            composition: self.owned.render(self.options),
            committed,
            decision,
        })
    }
}

fn joins_tail(left: &str, right: &str) -> bool {
    if left.is_empty() || ascii_alphanumeric_break(left, right) {
        return false;
    }
    let joined = [left, right].concat();
    !joined
        .grapheme_indices(true)
        .any(|(offset, _)| offset == left.len())
}

// Adjacent ASCII alphanumerics are both Other (UAX #29): no no-break rule
// can apply at their boundary, regardless of the preceding context. A
// multi-scalar right cluster, punctuation or any non-ASCII boundary falls
// back to full segmentation.
fn ascii_alphanumeric_break(left: &str, right: &str) -> bool {
    matches!(right.as_bytes(), [byte] if byte.is_ascii_alphanumeric())
        && left
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        InputMethod, Mode,
        orthography::{TonePolicy, ValidationPolicy},
        unicode::Normalization,
    };

    #[test]
    fn ascii_boundary_fast_path_matches_full_segmentation() {
        let alphanumeric = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        for &a in alphanumeric {
            for &b in alphanumeric {
                let left = char::from(a).to_string();
                let right = char::from(b).to_string();
                assert!(ascii_alphanumeric_break(&left, &right));
                let joined = format!("{left}{right}");
                assert!(joined.grapheme_indices(true).any(|(i, _)| i == left.len()));
                assert!(!joins_tail(&left, &right));
            }
        }
        for (left, right, joins) in [
            ("a", "\u{301}", true),
            ("a", "a\u{301}", false),
            ("\r", "\n", true),
            ("\u{600}", "a", true),
            ("🇻", "🇳", true),
            ("👩\u{200d}", "🔬", true),
            ("\u{1100}", "\u{1161}", true),
            ("क्", "क", true),
            ("a", " ", false),
            ("á", "b", false),
        ] {
            assert!(!ascii_alphanumeric_break(left, right));
            assert_eq!(joins_tail(left, right), joins, "{left:?} + {right:?}");
        }
    }

    fn type_ascii(engine: &mut Engine, keys: &str) {
        for i in 0..keys.len() {
            assert_eq!(
                engine.handle(Event::Text(&keys[i..=i])).unwrap().decision,
                Decision::Consumed
            );
        }
    }

    fn state(engine: &Engine, composition: &str, raw: &str) {
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.composition, composition);
        assert_eq!(snapshot.raw, raw);
    }

    #[test]
    fn revisions_dispositions_and_invalid_events_are_atomic() {
        let mut engine = Engine::new(Options::default());
        for (previous_revision, (event, previous, next, commit, decision)) in [
            (Event::Text("a"), "", "a", None, Decision::Consumed),
            (Event::Text("s"), "a", "á", None, Decision::Consumed),
            (Event::Text(" "), "á", "", Some("á"), Decision::PassThrough),
            (Event::Commit, "", "", None, Decision::Consumed),
        ]
        .into_iter()
        .enumerate()
        {
            let transition = engine.handle(event).unwrap();
            assert_eq!(transition.previous_revision, previous_revision as u64);
            assert_eq!(transition.revision, previous_revision as u64 + 1);
            assert_eq!(transition.previous_composition, previous);
            assert_eq!(transition.composition, next);
            assert_eq!(transition.committed.as_deref(), commit);
            assert_eq!(transition.decision, decision);
            state(&engine, next, ["a", "as", "", ""][previous_revision]);
        }
        let before = engine.snapshot();
        assert_eq!(engine.handle(Event::Text("")), Err(CoreError::InvalidText));
        assert_eq!(
            engine.handle(Event::Text("ab")),
            Err(CoreError::InvalidText)
        );
        assert_eq!(engine.snapshot(), before);
        type_ascii(&mut engine, "as");
        let before = engine.snapshot();
        assert_eq!(
            engine.handle(Event::Text("a\u{301}b")),
            Err(CoreError::InvalidText)
        );
        assert_eq!(engine.snapshot(), before);
        engine.handle(Event::Undo).unwrap();
        state(&engine, "a", "a");
    }

    #[test]
    fn revision_exhaustion_preserves_pending_state_and_undo() {
        let mut engine = Engine::new(Options::default());
        type_ascii(&mut engine, "asn");
        engine.revision = u64::MAX;
        let before = engine.snapshot();
        for event in [
            Event::Text("f"),
            Event::Cancel,
            Event::SetMode(Mode::English),
            Event::Undo,
        ] {
            assert_eq!(engine.handle(event), Err(CoreError::RevisionExhausted));
            assert_eq!(engine.snapshot(), before);
        }
        engine.revision -= 1;
        let undo = engine.handle(Event::Undo).unwrap();
        assert_eq!(undo.revision, u64::MAX);
        state(&engine, "an", "an");
    }

    #[test]
    fn control_events_resolve_only_at_real_boundaries() {
        let strict = Options {
            validation: ValidationPolicy::StrictStructure,
            ..Options::default()
        };
        let mut engine = Engine::new(strict);
        type_ascii(&mut engine, "DD");
        state(&engine, "Đ", "DD");
        for event in [Event::SetOptions(strict), Event::SetMode(Mode::Vietnamese)] {
            let no_op = engine.handle(event).unwrap();
            assert_eq!(no_op.committed, None);
            assert_eq!(no_op.decision, Decision::Consumed);
            state(&engine, "Đ", "DD");
        }
        assert_eq!(
            engine
                .handle(Event::SetOptions(Options::default()))
                .unwrap()
                .committed
                .as_deref(),
            Some("DD")
        );
        type_ascii(&mut engine, "as");
        assert_eq!(
            engine
                .handle(Event::SetMode(Mode::English))
                .unwrap()
                .committed
                .as_deref(),
            Some("á")
        );
        for key in ["x", ".", "\r\n", "o\u{300}", "👩‍💻"] {
            let echo = engine.handle(Event::Text(key)).unwrap();
            assert_eq!(echo.decision, Decision::PassThrough);
            assert_eq!(echo.committed, None);
            state(&engine, "", "");
        }
        engine.handle(Event::SetMode(Mode::Vietnamese)).unwrap();
        type_ascii(&mut engine, "as");
        let boundary = engine.handle(Event::Boundary).unwrap();
        assert_eq!(boundary.committed.as_deref(), Some("á"));
        assert_eq!(boundary.decision, Decision::PassThrough);
        type_ascii(&mut engine, "as");
        let cancel = engine.handle(Event::Cancel).unwrap();
        assert_eq!(cancel.committed, None);
        assert_eq!(cancel.decision, Decision::Consumed);
        type_ascii(&mut engine, "as");
        let restored = engine.handle(Event::RestoreRaw).unwrap();
        assert_eq!(restored.committed.as_deref(), Some("as"));
        assert_eq!(restored.decision, Decision::Consumed);
        state(&engine, "", "");
    }

    #[test]
    fn independently_authored_method_targets() {
        for (input_method, input, expected) in [
            (InputMethod::Telex, "tieesng", "tiếng"),
            (InputMethod::Telex, "tieengs", "tiếng"),
            (InputMethod::Vni, "tie6ng1", "tiếng"),
            (InputMethod::Vni, "d9a8ng5", "đặng"),
            (InputMethod::Telex, "TIEENGS", "TIẾNG"),
            (InputMethod::Telex, "dDaAj", "đậ"),
            (InputMethod::Telex, "gifa", "già"),
            (InputMethod::Telex, "hoafn", "hoàn"),
            (InputMethod::Telex, "hoanf", "hoàn"),
            (InputMethod::Telex, "hoaf", "hòa"),
            (InputMethod::Telex, "quw", "quw"),
            (InputMethod::Telex, "uwow", "ươ"),
            (InputMethod::Vni, "u7o7", "ươ"),
            (InputMethod::Telex, "uoww", "uow"),
            (InputMethod::Vni, "uo77", "uo7"),
            (InputMethod::Vni, "u7o70", "uo"),
            (InputMethod::Telex, "aasA", "áA"),
            (InputMethod::Telex, "asff", "af"),
        ] {
            let mut engine = Engine::new(Options {
                input_method,
                ..Options::default()
            });
            type_ascii(&mut engine, input);
            state(&engine, expected, input);
        }
        let mut engine = Engine::new(Options {
            tone_policy: TonePolicy::B,
            ..Options::default()
        });
        type_ascii(&mut engine, "hoaf");
        state(&engine, "hoà", "hoaf");
    }

    #[test]
    fn joint_horn_retains_imported_and_earlier_single_effect_identity() {
        let mut engine = Engine::new(Options::default());
        for key in ["u", "ơ", "w"] {
            assert_eq!(
                engine.handle(Event::Text(key)).unwrap().decision,
                Decision::Consumed
            );
        }
        state(&engine, "ươ", "uơw");
        type_ascii(&mut engine, "w");
        state(&engine, "ươw", "uơww");

        engine.handle(Event::Cancel).unwrap();
        type_ascii(&mut engine, "uwow");
        engine.handle(Event::Backspace).unwrap();
        state(&engine, "ư", "uww");
        type_ascii(&mut engine, "w");
        state(&engine, "uw", "uwww");
    }

    #[test]
    fn deferred_steps_preserve_prefix_progress() {
        for (input, expected) in [
            (
                "nguyeenx",
                [
                    "n", "ng", "ngu", "nguy", "nguye", "nguyê", "nguyên", "nguyễn",
                ],
            ),
            (
                "chuyeenr",
                [
                    "c", "ch", "chu", "chuy", "chuye", "chuyê", "chuyên", "chuyển",
                ],
            ),
        ] {
            let mut engine = Engine::new(Options::default());
            for (i, next) in expected.into_iter().enumerate() {
                let step = engine.handle(Event::Text(&input[i..=i])).unwrap();
                assert_eq!(step.composition, next);
            }
        }
    }

    #[test]
    fn imported_marks_use_exact_bytes_when_ambiguous() {
        let mut engine = Engine::new(Options::default());
        for key in ["a", "é", "o\u{300}"] {
            engine.handle(Event::Text(key)).unwrap();
        }
        state(&engine, "aéo\u{300}", "aéo\u{300}");
        engine.handle(Event::Backspace).unwrap();
        state(&engine, "aé", "aé");
        engine.handle(Event::Cancel).unwrap();
        engine.handle(Event::Text("a\u{301}")).unwrap();
        type_ascii(&mut engine, "s");
        state(&engine, "ás", "a\u{301}s");
        assert_eq!(
            engine
                .handle(Event::RestoreRaw)
                .unwrap()
                .committed
                .as_deref(),
            Some("a\u{301}s")
        );
        engine.handle(Event::Text("â")).unwrap();
        type_ascii(&mut engine, "w");
        state(&engine, "âw", "âw");
    }

    #[test]
    fn ambiguous_imported_tones_keep_their_glyphs_verbatim_until_explicit_removal() {
        for (input_method, shape, remove) in
            [(InputMethod::Telex, "e", "z"), (InputMethod::Vni, "6", "0")]
        {
            let mut engine = Engine::new(Options {
                input_method,
                ..Options::default()
            });
            for text in ["á", "e\u{300}", shape] {
                assert_eq!(
                    engine.handle(Event::Text(text)).unwrap().decision,
                    Decision::Consumed
                );
            }
            let literal = format!("áe\u{300}{shape}");
            state(&engine, &literal, &literal);
            engine.handle(Event::Backspace).unwrap();
            state(&engine, "áe\u{300}", "áe\u{300}");
            engine.handle(Event::Text(remove)).unwrap();
            state(&engine, "ae", &format!("áe\u{300}{remove}"));
            engine.handle(Event::Undo).unwrap();
            state(&engine, "áe\u{300}", "áe\u{300}");
        }
    }

    #[test]
    fn split_cluster_commits_exact_raw_and_unsupported_passes_unchanged() {
        for output_normalization in [Normalization::Nfc, Normalization::Nfd] {
            let mut engine = Engine::new(Options {
                output_normalization,
                ..Options::default()
            });
            type_ascii(&mut engine, "as");
            let join = engine.handle(Event::Text("\u{301}")).unwrap();
            assert_eq!(join.committed.as_deref(), Some("as"));
            assert_eq!(join.decision, Decision::PassThrough);
            state(&engine, "", "");
            for unsupported in ["\u{301}", "🤦🏽‍♀️", "a\u{301}\u{302}"] {
                let step = engine.handle(Event::Text(unsupported)).unwrap();
                assert_eq!(
                    (step.decision, step.committed),
                    (Decision::PassThrough, None)
                );
            }
        }
    }

    #[test]
    fn backspace_prunes_exclusive_provenance_and_keeps_lock() {
        for (input, expected_render, expected_raw, suffix, final_render) in [
            ("as", "", "", "f", "f"),
            ("asz", "", "", "", ""),
            ("uow", "ư", "uw", "w", "ưw"),
            ("asS", "a", "as", "f", "af"),
            ("hoasfn", "hòa", "hoasf", "", "hòa"),
        ] {
            let mut engine = Engine::new(Options::default());
            type_ascii(&mut engine, input);
            engine.handle(Event::Backspace).unwrap();
            state(&engine, expected_render, expected_raw);
            type_ascii(&mut engine, suffix);
            assert_eq!(engine.snapshot().composition, final_render);
        }
        let mut engine = Engine::new(Options {
            tone_policy: TonePolicy::B,
            ..Options::default()
        });
        type_ascii(&mut engine, "osfa");
        state(&engine, "oà", "osfa");
        engine.handle(Event::Backspace).unwrap();
        state(&engine, "o", "o");
        engine.handle(Event::Cancel).unwrap();
        engine.handle(Event::Text("ò")).unwrap();
        type_ascii(&mut engine, "a");
        state(&engine, "oà", "òa");
        engine.handle(Event::Backspace).unwrap();
        state(&engine, "o", "ò");
    }

    #[test]
    fn undo_keeps_literal_suffix_and_targets_exact_trigger() {
        for (input, expected_render, expected_raw) in [
            ("asn", "an", "an"),
            ("asSn", "án", "asn"),
            ("asSf", "áf", "asf"),
            ("uwow", "ưo", "uwo"),
            ("ddaajz", "đậ", "ddaaj"),
        ] {
            let mut engine = Engine::new(Options::default());
            type_ascii(&mut engine, input);
            engine.handle(Event::Undo).unwrap();
            state(&engine, expected_render, expected_raw);
        }
    }

    #[test]
    fn removal_retains_shared_raw_and_can_undo_ambiguity() {
        let mut engine = Engine::new(Options::default());
        for key in ["ấ", "o\u{31b}\u{300}", "z"] {
            engine.handle(Event::Text(key)).unwrap();
        }
        state(&engine, "ao", "ấo\u{31b}\u{300}z");
        engine.handle(Event::Undo).unwrap();
        state(&engine, "ấo\u{31b}\u{300}", "ấo\u{31b}\u{300}");
        type_ascii(&mut engine, "z");
        engine.handle(Event::Backspace).unwrap();
        state(&engine, "a", "ấz");
        engine.handle(Event::Undo).unwrap();
        state(&engine, "a", "ấz");
    }

    #[test]
    fn literal_digit_blocks_commands_until_deleted() {
        let mut engine = Engine::new(Options {
            input_method: InputMethod::Vni,
            ..Options::default()
        });
        type_ascii(&mut engine, "a019");
        state(&engine, "a019", "a019");
        for _ in 0..3 {
            engine.handle(Event::Backspace).unwrap();
        }
        type_ascii(&mut engine, "1");
        state(&engine, "á", "a1");
    }

    #[test]
    fn snapshot_and_transition_debug_never_render_payloads() {
        let mut engine = Engine::new(Options::default());
        type_ascii(&mut engine, "aas");
        let snapshot = engine.snapshot();
        let exit = engine.handle(Event::RestoreRaw).unwrap();
        assert_eq!(snapshot.composition, "ấ");
        assert_eq!(snapshot.raw, "aas");
        assert_eq!(exit.committed.as_deref(), Some("aas"));
        for metadata in [format!("{snapshot:?}"), format!("{exit:?}")] {
            assert!(!metadata.contains("aas"));
            assert!(!metadata.contains('ấ'));
        }
    }

    #[test]
    fn undo_and_backspace_reclaim_their_respective_capacity() {
        let mut engine = Engine::new(Options::default());
        type_ascii(&mut engine, "a");
        type_ascii(&mut engine, &"sf".repeat(511));
        state(&engine, "à", &format!("a{}", "sf".repeat(511)));
        type_ascii(&mut engine, "s");
        state(&engine, "á", &format!("a{}s", "sf".repeat(511)));
        engine.handle(Event::Undo).unwrap();
        type_ascii(&mut engine, "s");
        state(&engine, "á", &format!("a{}s", "sf".repeat(511)));

        engine.handle(Event::Cancel).unwrap();
        type_ascii(&mut engine, &"b".repeat(256));
        engine.handle(Event::Backspace).unwrap();
        type_ascii(&mut engine, "c");
        let expected = format!("{}c", "b".repeat(255));
        state(&engine, &expected, &expected);
    }

    #[test]
    fn strict_rollover_commits_previous_raw_and_discards_history() {
        let mut engine = Engine::new(Options {
            validation: ValidationPolicy::StrictStructure,
            ..Options::default()
        });
        type_ascii(&mut engine, "as");
        for count in 1..=255 {
            type_ascii(&mut engine, "b");
            if count >= 254 {
                state(
                    &engine,
                    &format!("á{}", "b".repeat(count)),
                    &format!("as{}", "b".repeat(count)),
                );
            }
        }
        let overflow = engine.handle(Event::Text("b")).unwrap();
        let expected = format!("as{}", "b".repeat(255));
        assert_eq!(overflow.committed.as_deref(), Some(expected.as_str()));
        assert_eq!(overflow.decision, Decision::PassThrough);
        state(&engine, "", "");
        let undo = engine.handle(Event::Undo).unwrap();
        assert_eq!(
            (undo.decision, undo.committed),
            (Decision::PassThrough, None)
        );
        type_ascii(&mut engine, "a");
        state(&engine, "a", "a");
    }

    #[test]
    fn staged_rollover_does_not_apply_escape_or_excess_tone() {
        let mut engine = Engine::new(Options::default());
        type_ascii(&mut engine, "as");
        type_ascii(&mut engine, &"b".repeat(255));
        let expected = format!("á{}", "b".repeat(255));
        let escape = engine.handle(Event::Text("s")).unwrap();
        assert_eq!(escape.committed.as_deref(), Some(expected.as_str()));
        assert_eq!(escape.decision, Decision::PassThrough);
        state(&engine, "", "");
        type_ascii(&mut engine, "a");
        type_ascii(&mut engine, &"sf".repeat(511));
        type_ascii(&mut engine, "s");
        let excess = engine.handle(Event::Text("f")).unwrap();
        assert_eq!(excess.committed.as_deref(), Some("á"));
        assert_eq!(excess.decision, Decision::PassThrough);
        state(&engine, "", "");
    }
}
