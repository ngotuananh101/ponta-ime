//! Independently authored M4 rule-coverage traces for the public engine API.
//!
//! Every expectation below is derived by hand from the documented contracts
//! (`docs/INPUT_METHODS.md`, `docs/ENGINE_SPEC.md`, `docs/ORTHOGRAPHY.md`,
//! `docs/DECISIONS.md`) and the independently authored policy targets. No
//! expectation is exported from the engine or the production analyzer, and no
//! random, real or captured input is used. The sequences are synthetic ASCII
//! keys and literal Unicode spellings only.
//!
//! The frozen corpus is a positive spelling census; the existing control
//! traces pin Telex `aa/ee/oo/dd` and VNI `a11/d99/u7o7`. This file adds exact
//! per-event assertions for the remaining rule families requested by the M4
//! matrix: Telex breve/horn/tone/stroke repeat escapes, VNI tone (1-5) and
//! shape/stroke (6-9) repeat escapes, remove-marks versus escape lock, policy
//! A/B hosts and their convergence on closure, strict/free resolution with
//! Commit/Cancel/RestoreRaw, VNI mode switching, NFC/NFD byte preservation,
//! and both capacity limits driven through VNI keys.
#![forbid(unsafe_code)]

use ponta_core::orthography::{TonePolicy, ValidationPolicy};
use ponta_core::unicode::Normalization;
use ponta_core::{Decision, Engine, Event, InputMethod, Mode, Options};

const FREE: ValidationPolicy = ValidationPolicy::FreeMarking;
const STRICT: ValidationPolicy = ValidationPolicy::StrictStructure;
const A: TonePolicy = TonePolicy::A;
const B: TonePolicy = TonePolicy::B;

fn telex(validation: ValidationPolicy, tone_policy: TonePolicy) -> Options {
    Options {
        input_method: InputMethod::Telex,
        validation,
        tone_policy,
        ..Options::default()
    }
}

fn vni(validation: ValidationPolicy, tone_policy: TonePolicy) -> Options {
    Options {
        input_method: InputMethod::Vni,
        validation,
        tone_policy,
        ..Options::default()
    }
}

/// A strictly advancing trace. Each step checks both revisions, the previous
/// and next visible composition, the exact retained raw projection, the
/// optional commit, the disposition, the snapshot, and the effective options.
struct Trace {
    engine: Engine,
    options: Options,
    previous: String,
    revision: u64,
}

impl Trace {
    fn new(options: Options) -> Self {
        Self {
            engine: Engine::new(options),
            options,
            previous: String::new(),
            revision: 0,
        }
    }

    fn step(
        &mut self,
        event: Event<'_>,
        visible: &str,
        raw: &str,
        commit: Option<&str>,
        decision: Decision,
        options_after: Options,
    ) {
        let transition = self.engine.handle(event).unwrap();
        let at = (self.revision, visible, raw);
        assert_eq!(transition.previous_revision, self.revision, "{at:?}");
        assert_eq!(transition.revision, self.revision + 1, "{at:?}");
        assert_eq!(transition.previous_composition, self.previous, "{at:?}");
        assert_eq!(transition.composition, visible, "{at:?}");
        assert_eq!(transition.committed.as_deref(), commit, "{at:?}");
        assert_eq!(transition.decision, decision, "{at:?}");
        // A commit is never an empty string.
        assert_ne!(transition.committed.as_deref(), Some(""), "{at:?}");
        let snapshot = self.engine.snapshot();
        assert_eq!(snapshot.composition, visible, "{at:?}");
        assert_eq!(snapshot.raw, raw, "{at:?}");
        assert_eq!(snapshot.revision, self.revision + 1, "{at:?}");
        assert_eq!(snapshot.options, options_after, "{at:?}");
        self.previous = transition.composition;
        self.revision += 1;
        self.options = options_after;
    }

    /// A consumed `Text` key that retains its raw spelling.
    fn text(&mut self, key: &str, visible: &str, raw: &str) {
        let options = self.options;
        self.step(
            Event::Text(key),
            visible,
            raw,
            None,
            Decision::Consumed,
            options,
        );
    }

    /// A consumed control that keeps the composition.
    fn ctl(&mut self, event: Event<'_>, visible: &str, raw: &str) {
        let options = self.options;
        self.step(event, visible, raw, None, Decision::Consumed, options);
    }

    /// A control that resolves the composition with a commit and consumes.
    fn resolved(&mut self, event: Event<'_>, commit: &str) {
        let options = self.options;
        self.step(event, "", "", Some(commit), Decision::Consumed, options);
    }

    /// A `Text` event that resolves the composition and is forwarded once.
    fn pass(&mut self, event: Event<'_>, commit: &str) {
        let options = self.options;
        self.step(event, "", "", Some(commit), Decision::PassThrough, options);
    }

    /// An empty-composition control forwarded with no commit.
    fn pass_empty(&mut self, event: Event<'_>) {
        let options = self.options;
        self.step(event, "", "", None, Decision::PassThrough, options);
    }

    /// A real mode change: resolves with the old options, then installs the
    /// new effective mode. `commit` is the render under the old options.
    fn mode(&mut self, mode: Mode, visible: &str, raw: &str, commit: Option<&str>) {
        let mut after = self.options;
        after.mode = mode;
        self.step(
            Event::SetMode(mode),
            visible,
            raw,
            commit,
            Decision::Consumed,
            after,
        );
    }
}

#[test]
fn extending_an_imported_horn_does_not_grant_joint_repeat_identity() {
    for (options, key, visible, raw) in [
        (telex(FREE, A), "w", "ươw", "uơww"),
        (vni(FREE, A), "7", "ươ7", "uơ77"),
    ] {
        let mut trace = Trace::new(options);
        trace.text("u", "u", "u");
        trace.text("ơ", "uơ", "uơ");
        let first = format!("uơ{key}");
        trace.text(key, "ươ", &first);
        trace.text(key, visible, raw);
        // The second key was literal, not a checkpoint. Undo removes the
        // extension trigger and preserves the later literal key verbatim.
        trace.ctl(Event::Undo, &first, &first);
        trace.ctl(Event::Undo, &first, &first);
        trace.resolved(Event::RestoreRaw, &first);
    }
}

#[test]
fn undo_of_one_removal_restores_stroke_shape_and_tone_in_both_methods() {
    for (options, keys, projections, raw) in [
        (
            telex(FREE, A),
            ["d", "d", "a", "a", "j", "z"],
            ["d", "dd", "dda", "ddaa", "ddaaj", "ddaajz"],
            "ddaaj",
        ),
        (
            vni(FREE, A),
            ["d", "9", "a", "6", "5", "0"],
            ["d", "d9", "d9a", "d9a6", "d9a65", "d9a650"],
            "d9a65",
        ),
    ] {
        let mut trace = Trace::new(options);
        for ((key, visible), prefix) in keys
            .into_iter()
            .zip(["d", "đ", "đa", "đâ", "đậ", "da"])
            .zip(projections)
        {
            trace.text(key, visible, prefix);
        }
        trace.ctl(Event::Undo, "đậ", raw);
        trace.resolved(Event::Commit, "đậ");
    }
}

// ---------------------------------------------------------------------------
// Telex repeat escape: breve, horn, circumflex and stroke families.
// ---------------------------------------------------------------------------

#[test]
fn telex_breve_and_horn_repeat_escape_locks_and_undo_restores() {
    // `aw` -> `ă`; a second `w` repeats the active method-applied breve,
    // clears only that shape, appends the trigger literally and locks.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("w", "aw", "aww");
    // Locked: later `Text` is not decoded, even though `aw` has a tone host.
    trace.text("w", "aww", "awww");
    trace.text("s", "awws", "awwws");

    // The same rule for a horn on `o` and `u`.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("o", "o", "o");
    trace.text("w", "\u{1a1}", "ow");
    trace.text("w", "ow", "oww");
    trace.text("f", "owf", "owwf");

    let mut trace = Trace::new(telex(FREE, A));
    trace.text("u", "u", "u");
    trace.text("w", "\u{1b0}", "uw");
    trace.text("w", "uw", "uww");
    trace.text("j", "uwj", "uwwj");

    // Undo of the escape removes the repeat trigger, restores the shape and
    // the pre-escape lock; a later tone command then acts normally.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("w", "aw", "aww");
    trace.ctl(Event::Undo, "\u{103}", "aw");
    trace.text("f", "\u{1eb1}", "awf");

    // Uppercase is preserved per glyph while command matching ignores case.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("A", "A", "A");
    trace.text("W", "\u{102}", "AW");
    trace.text("W", "AW", "AWW");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("O", "O", "O");
    trace.text("W", "\u{1a0}", "OW");
    trace.text("W", "OW", "OWW");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("U", "U", "U");
    trace.text("W", "\u{1af}", "UW");
    trace.text("W", "UW", "UWW");
}

#[test]
fn telex_circumflex_escape_keeps_an_independent_tone() {
    // `aas` -> `ấ`; repeating the circumflex clears only the shape and keeps
    // the acute tone, appending `A` literally with its original case.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("a", "\u{e2}", "aa");
    trace.text("s", "\u{1ea5}", "aas");
    trace.text("A", "\u{e1}A", "aasA");
    // Undo restores the shape and the tone before the literal suffix.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("a", "\u{e2}", "aa");
    trace.text("s", "\u{1ea5}", "aas");
    trace.text("A", "\u{e1}A", "aasA");
    trace.ctl(Event::Undo, "\u{1ea5}", "aas");
    // The `ee`/`oo` forms follow the same rule, and `ô` keeps a following
    // literal glyph without inventing a second shape.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("e", "e", "e");
    trace.text("e", "\u{ea}", "ee");
    trace.text("s", "\u{1ebf}", "ees");
    trace.text("E", "\u{e9}E", "eesE");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("o", "o", "o");
    trace.text("o", "\u{f4}", "oo");
    trace.text("s", "\u{1ed1}", "oos");
    trace.text("E", "\u{1ed1}E", "oosE");
    // An escape after a coda: `awngf` keeps the grave; a repeated horn
    // command targets a different field and replaces only the grave. A
    // repeated *tone* after a coda clears the tone and keeps the breve.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("n", "\u{103}n", "awn");
    trace.text("g", "\u{103}ng", "awng");
    trace.text("f", "\u{1eb1}ng", "awngf");
    trace.text("w", "\u{e0}ngw", "awngfw");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("n", "\u{103}n", "awn");
    trace.text("g", "\u{103}ng", "awng");
    trace.text("s", "\u{1eaf}ng", "awngs");
    trace.text("s", "\u{103}ngs", "awngss");
}

#[test]
fn telex_tone_repeat_escape_covers_all_five_tones_and_case() {
    // Each tone key acts once; a repetition clears only the active tone and
    // appends the key literally in its own case.
    for (key, marked) in [
        ("s", "h\u{f3}i"),   // acute: hói
        ("f", "h\u{f2}i"),   // grave: hòi
        ("r", "h\u{1ecf}i"), // hook above: hỏi
        ("x", "h\u{f5}i"),   // tilde: hõi
        ("j", "h\u{1ecd}i"), // dot below: họi
    ] {
        let mut trace = Trace::new(telex(FREE, A));
        trace.text("h", "h", "h");
        trace.text("o", "ho", "ho");
        trace.text("i", "hoi", "hoi");
        let marked_raw = format!("hoi{key}");
        trace.text(key, marked, &marked_raw);
        let escaped = format!("hoi{key}");
        trace.text(key, &escaped, &format!("{marked_raw}{key}"));
    }
    // Uppercase repeats preserve the literal uppercase case (verified with a
    // lowercase command followed by an uppercase repeat).
    for (key, marked) in [("R", "h\u{1ecf}i"), ("X", "h\u{f5}i"), ("J", "h\u{1ecd}i")] {
        let command = key.to_lowercase();
        let mut trace = Trace::new(telex(FREE, A));
        trace.text("h", "h", "h");
        trace.text("o", "ho", "ho");
        trace.text("i", "hoi", "hoi");
        trace.text(&command, marked, &format!("hoi{command}"));
        trace.text(key, &format!("hoi{key}"), &format!("hoi{command}{key}"));
    }
    // A different tone replaces the active one; escaping the *new* tone does
    // not resurrect the superseded acute.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("h", "h", "h");
    trace.text("o", "ho", "ho");
    trace.text("i", "hoi", "hoi");
    trace.text("s", "h\u{f3}i", "hois");
    trace.text("f", "h\u{f2}i", "hoisf");
    trace.text("f", "hoif", "hoisff");
    // After a tone escape the token is locked: other tone keys and digits are
    // appended literally and no tone relocates.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("h", "h", "h");
    trace.text("o", "ho", "ho");
    trace.text("i", "hoi", "hoi");
    trace.text("r", "h\u{1ecf}i", "hoir");
    trace.text("r", "hoir", "hoirr");
    trace.text("f", "hoirf", "hoirrf");
    trace.text("1", "hoirf1", "hoirrf1");
}

#[test]
fn telex_stroke_repeat_escape_is_distinct_from_remove_marks() {
    // `dd` strokes the initial `d`; a third `d` repeats the stroke, clears it,
    // appends the trigger literally and locks. Mixed case is per glyph.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("d", "d", "d");
    trace.text("d", "\u{111}", "dd");
    trace.text("d", "dd", "ddd");
    trace.text("d", "ddd", "dddd");
    trace.text("1", "ddd1", "dddd1");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("D", "D", "D");
    trace.text("d", "\u{110}", "Dd");
    trace.text("D", "DD", "DdD");
    // Remove marks (`z`) is not an escape and does not lock: after `dd` a
    // removal clears the stroke, then a fresh `d` can stroke again.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("d", "d", "d");
    trace.text("d", "\u{111}", "dd");
    trace.text("z", "d", "ddz");
    trace.text("d", "\u{111}", "ddzd");
}

// ---------------------------------------------------------------------------
// VNI repeat escape: tones 1-5 and shapes/stroke 6-9.
// ---------------------------------------------------------------------------

#[test]
fn vni_tone_repeat_escapes_cover_1_through_5() {
    // Acute on a bare vowel, then escape; the locked literal digit survives a
    // later distinct tone key.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("1", "a1", "a11");
    trace.text("2", "a12", "a112");
    // Grave, hook above, tilde and dot below on the open `oi` nucleus.
    for (key, marked) in [
        ("2", "h\u{f2}i"),
        ("3", "h\u{1ecf}i"),
        ("4", "h\u{f5}i"),
        ("5", "h\u{1ecd}i"),
    ] {
        let mut trace = Trace::new(vni(FREE, A));
        trace.text("h", "h", "h");
        trace.text("o", "ho", "ho");
        trace.text("i", "hoi", "hoi");
        let marked_raw = format!("hoi{key}");
        trace.text(key, marked, &marked_raw);
        let escaped = format!("hoi{key}");
        trace.text(key, &escaped, &format!("{marked_raw}{key}"));
    }
    // Checked final: free marking displays `bàt`; repeating the grave escapes
    // to the literal digit spelling.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("b", "b", "b");
    trace.text("a", "ba", "ba");
    trace.text("t", "bat", "bat");
    trace.text("2", "b\u{e0}t", "bat2");
    trace.text("2", "bat2", "bat22");
    // Undo of the escape restores the tone; a distinct tone then replaces it.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("1", "a1", "a11");
    trace.ctl(Event::Undo, "\u{e1}", "a1");
    trace.text("2", "\u{e0}", "a12");
    // Escaping the hook above on the open `oi` nucleus keeps `hoi3` literal
    // while the token is locked.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("h", "h", "h");
    trace.text("o", "ho", "ho");
    trace.text("i", "hoi", "hoi");
    trace.text("3", "h\u{1ecf}i", "hoi3");
    trace.text("3", "hoi3", "hoi33");
    trace.text("1", "hoi31", "hoi331");
}

#[test]
fn vni_shape_and_stroke_repeat_escapes_cover_6_through_9() {
    // Circumflex escapes on a, e and o; the repeat clears the shape.
    for (base, shaped) in [("a", "\u{e2}"), ("e", "\u{ea}"), ("o", "\u{f4}")] {
        let mut trace = Trace::new(vni(FREE, A));
        trace.text(base, base, base);
        trace.text("6", shaped, &format!("{base}6"));
        trace.text("6", &format!("{base}6"), &format!("{base}66"));
        trace.text("6", &format!("{base}66"), &format!("{base}666"));
    }
    // Breve on a, horn on o and u, stroke on d; each second key escapes and
    // the following tone digit is literal while locked.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("8", "\u{103}", "a8");
    trace.text("8", "a8", "a88");
    trace.text("8", "a88", "a888");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("o", "o", "o");
    trace.text("7", "\u{1a1}", "o7");
    trace.text("7", "o7", "o77");
    trace.text("1", "o71", "o771");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("u", "u", "u");
    trace.text("7", "\u{1b0}", "u7");
    trace.text("7", "u7", "u77");
    trace.text("5", "u75", "u775");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("d", "d", "d");
    trace.text("9", "\u{111}", "d9");
    trace.text("9", "d9", "d99");
    trace.text("1", "d91", "d991");
    // A joint `uo` horn pair escapes as one action and appends one literal.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("u", "u", "u");
    trace.text("o", "uo", "uo");
    trace.text("7", "\u{1b0}\u{1a1}", "uo7");
    trace.text("7", "uo7", "uo77");
    // Wrong targets stay literal: a different existing shape is never
    // implicitly replaced, and a non-target vowel is not shaped.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("6", "\u{e2}", "a6");
    trace.text("8", "\u{e2}8", "a68");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("8", "\u{103}", "a8");
    trace.text("7", "\u{103}7", "a87");
    for (keys, visible, raw) in [
        (["o", "8"], "o8", "o8"),
        (["u", "8"], "u8", "u8"),
        (["e", "8"], "e8", "e8"),
        (["a", "7"], "a7", "a7"),
        (["i", "6"], "i6", "i6"),
        (["u", "6"], "u6", "u6"),
    ] {
        let mut trace = Trace::new(vni(FREE, A));
        trace.text(keys[0], keys[0], keys[0]);
        trace.text(keys[1], visible, raw);
    }
    // Undo restores each shape and a later tone acts on the target.
    for (base, command, shape, raw, toned, toned_raw) in [
        ("a", "6", "\u{e2}", "a6", "\u{1ea5}", "a61"),
        ("o", "7", "\u{1a1}", "o7", "\u{1edb}", "o71"),
        ("u", "7", "\u{1b0}", "u7", "\u{1ee9}", "u71"),
        ("a", "8", "\u{103}", "a8", "\u{1eaf}", "a81"),
    ] {
        let mut trace = Trace::new(vni(FREE, A));
        trace.text(base, base, base);
        trace.text(command, shape, raw);
        trace.text(
            command,
            &format!("{base}{command}"),
            &format!("{raw}{command}"),
        );
        trace.ctl(Event::Undo, shape, raw);
        trace.text("1", toned, toned_raw);
    }
    // The stroke target is `đ`, whose base glyph is `d`; Undo restores `đ`
    // and a digit appends literally after the onset.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("d", "d", "d");
    trace.text("9", "\u{111}", "d9");
    trace.text("9", "d9", "d99");
    trace.ctl(Event::Undo, "\u{111}", "d9");
    trace.text("1", "\u{111}1", "d91");
    // Repeating an active tone on a *shaped* vowel keeps the shape, clears
    // only the tone, appends the digit and locks; strict then commits raw.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("6", "\u{e2}", "a6");
    trace.text("1", "\u{1ea5}", "a61");
    trace.text("1", "\u{e2}1", "a611");
    trace.text("2", "\u{e2}12", "a6112");
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("a", "a", "a");
    trace.text("6", "\u{e2}", "a6");
    trace.text("1", "\u{1ea5}", "a61");
    trace.text("1", "\u{e2}1", "a611");
    trace.resolved(Event::Commit, "a611");
    // A distinct tone after the shape still replaces the active tone.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("6", "\u{e2}", "a6");
    trace.text("1", "\u{1ea5}", "a61");
    trace.text("2", "\u{1ea7}", "a612");
    // Uppercase VNI commands preserve the shaped glyph's case.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("A", "A", "A");
    trace.text("6", "\u{c2}", "A6");
    trace.text("6", "A6", "A66");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("A", "A", "A");
    trace.text("1", "\u{c1}", "A1");
    trace.text("1", "A1", "A11");
}

#[test]
fn vni_remove_marks_clears_all_fields_without_locking() {
    // `0` removes tone and shape, keeps the trigger in raw, and does not lock.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("6", "\u{1ea5}", "a16");
    trace.text("0", "a", "a160");
    trace.text("1", "\u{e1}", "a1601");
    // A second removal key is literal because no mark remains.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("0", "a", "a10");
    trace.text("0", "a0", "a100");
    // Removal with no mark at all is literal.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("0", "a0", "a0");
    // Stroke and shape clear under one removal.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("d", "d", "d");
    trace.text("9", "\u{111}", "d9");
    trace.text("a", "\u{111}a", "d9a");
    trace.text("8", "\u{111}\u{103}", "d9a8");
    trace.text("5", "\u{111}\u{1eb7}", "d9a85");
    trace.text("0", "da", "d9a850");
    // After an escape lock, a removal digit does not decode.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("1", "a1", "a11");
    trace.text("0", "a10", "a110");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("d", "d", "d");
    trace.text("9", "\u{111}", "d9");
    trace.text("9", "d9", "d99");
    trace.text("0", "d90", "d990");
    // A stroke that was removed can be re-applied after the removal key.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("d", "d", "d");
    trace.text("9", "\u{111}", "d9");
    trace.text("0", "d", "d90");
    trace.text("9", "\u{111}", "d909");
}

#[test]
fn vni_strict_remove_then_remark_commits_the_render() {
    // Under StrictStructure, remove-then-remark reaches a complete valid
    // syllable, so Commit takes the rendered form (not the raw key sequence).
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("6", "\u{1ea5}", "a16");
    trace.text("0", "a", "a160");
    trace.text("1", "\u{e1}", "a1601");
    trace.resolved(Event::Commit, "\u{e1}");
    // Remove-then-remark after a full stroke/shape/tone sequence behaves the
    // same way.
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("d", "d", "d");
    trace.text("9", "\u{111}", "d9");
    trace.text("a", "\u{111}a", "d9a");
    trace.text("8", "\u{111}\u{103}", "d9a8");
    trace.text("5", "\u{111}\u{1eb7}", "d9a85");
    trace.text("0", "da", "d9a850");
    trace.text("1", "d\u{e1}", "d9a8501");
    trace.resolved(Event::Commit, "d\u{e1}");
    // Removal alone leaves an unmarked base, which strict commits as render.
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("0", "a", "a10");
    trace.resolved(Event::Commit, "a");
}

// ---------------------------------------------------------------------------
// Tone before/after coda and host relocation.
// ---------------------------------------------------------------------------

#[test]
fn tone_before_and_after_coda_agree_per_method() {
    // Telex tone before the coda.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("e", "ti\u{ea}", "tiee");
    trace.text("s", "ti\u{1ebf}", "tiees");
    trace.text("n", "ti\u{1ebf}n", "tieesn");
    trace.text("g", "ti\u{1ebf}ng", "tieesng");
    // Telex tone after the coda.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("e", "ti\u{ea}", "tiee");
    trace.text("n", "ti\u{ea}n", "tieen");
    trace.text("g", "ti\u{ea}ng", "tieeng");
    trace.text("s", "ti\u{1ebf}ng", "tieengs");
    // VNI mirrors the two orders with digit commands.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("6", "ti\u{ea}", "tie6");
    trace.text("1", "ti\u{1ebf}", "tie61");
    trace.text("n", "ti\u{1ebf}n", "tie61n");
    trace.text("g", "ti\u{1ebf}ng", "tie61ng");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("6", "ti\u{ea}", "tie6");
    trace.text("n", "ti\u{ea}n", "tie6n");
    trace.text("g", "ti\u{ea}ng", "tie6ng");
    trace.text("1", "ti\u{1ebf}ng", "tie6ng1");
    // An open medial host is relocated when the coda closes the syllable:
    // policy A places the tone on the medial while open and on the nucleus
    // after `n`/`ng`, without duplicating it.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("h", "h", "h");
    trace.text("o", "ho", "ho");
    trace.text("a", "hoa", "hoa");
    trace.text("1", "h\u{f3}a", "hoa1");
    trace.text("n", "ho\u{e1}n", "hoa1n");
    trace.text("g", "ho\u{e1}ng", "hoa1ng");
    // Both horn orders reach the same pair and the same toned syllable.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("u", "u", "u");
    trace.text("7", "\u{1b0}", "u7");
    trace.text("o", "\u{1b0}o", "u7o");
    trace.text("7", "\u{1b0}\u{1a1}", "u7o7");
    trace.text("1", "\u{1b0}\u{1edb}", "u7o71");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("u", "u", "u");
    trace.text("o", "uo", "uo");
    trace.text("7", "\u{1b0}\u{1a1}", "uo7");
    trace.text("1", "\u{1b0}\u{1edb}", "uo71");
    // D-020: a single supplied tone relocates to the host policy B selects,
    // and RestoreRaw still commits the exact original bytes.
    let mut trace = Trace::new(telex(FREE, B));
    trace.text("o\u{300}", "\u{f2}", "o\u{300}");
    trace.text("a", "o\u{e0}", "o\u{300}a");
    trace.resolved(Event::RestoreRaw, "o\u{300}a");
    // In strict NFD, Backspace on the relocated host removes its glyph and
    // leaves the earlier imported glyph alone; its supplied tone is not
    // re-rendered as a relocated preedit (D-020).
    let mut options = vni(STRICT, B);
    options.output_normalization = Normalization::Nfd;
    let mut trace = Trace::new(options);
    trace.text("o\u{300}", "o\u{300}", "o\u{300}");
    trace.text("a", "oa\u{300}", "o\u{300}a");
    trace.ctl(Event::Backspace, "o", "o\u{300}");
    // Telex joint versus incremental horn reaches the same target.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("u", "u", "u");
    trace.text("w", "\u{1b0}", "uw");
    trace.text("o", "\u{1b0}o", "uwo");
    trace.text("w", "\u{1b0}\u{1a1}", "uwow");
    trace.text("f", "\u{1b0}\u{1edd}", "uwowf");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("u", "u", "u");
    trace.text("o", "uo", "uo");
    trace.text("w", "\u{1b0}\u{1a1}", "uow");
    trace.text("f", "\u{1b0}\u{1edd}", "uowf");
    // Repeating the joint horn pair clears both horns, appends one literal and
    // locks; a later tone key is literal.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("u", "u", "u");
    trace.text("o", "uo", "uo");
    trace.text("w", "\u{1b0}\u{1a1}", "uow");
    trace.text("w", "uow", "uoww");
    trace.text("s", "uows", "uowws");
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("u", "u", "u");
    trace.text("o", "uo", "uo");
    trace.text("7", "\u{1b0}\u{1a1}", "uo7");
    trace.text("7", "uo7", "uo77");
    trace.text("1", "uo71", "uo771");
    // Repeating the tone on a breve first clears only the tone, keeping `ă`,
    // then the token is locked; strict commits raw.
    let mut trace = Trace::new(telex(STRICT, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("s", "\u{1eaf}", "aws");
    trace.text("s", "\u{103}s", "awss");
    trace.text("s", "\u{103}ss", "awsss");
    trace.resolved(Event::Commit, "awsss");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("s", "\u{1eaf}", "aws");
    trace.text("f", "\u{1eb1}", "awsf");
    // Telex `ee` and `oo` repeat escapes, including uppercase.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("e", "e", "e");
    trace.text("e", "\u{ea}", "ee");
    trace.text("e", "ee", "eee");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("o", "o", "o");
    trace.text("o", "\u{f4}", "oo");
    trace.text("o", "oo", "ooo");
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("E", "E", "E");
    trace.text("E", "\u{ca}", "EE");
    trace.text("E", "EE", "EEE");
}

// ---------------------------------------------------------------------------
// Tone policies A and B and their convergence on closure.
// ---------------------------------------------------------------------------

#[test]
fn tone_policy_a_and_b_hosts_converge_when_the_syllable_closes() {
    // Open `oa`, `oe`, `uy` differ by policy; each method reaches its own
    // documented host.
    for (policy, expected) in [(A, "h\u{f3}a"), (B, "ho\u{e1}")] {
        let mut trace = Trace::new(telex(FREE, policy));
        trace.text("h", "h", "h");
        trace.text("o", "ho", "ho");
        trace.text("a", "hoa", "hoa");
        trace.text("s", expected, "hoas");
        let mut trace = Trace::new(vni(FREE, policy));
        trace.text("h", "h", "h");
        trace.text("o", "ho", "ho");
        trace.text("a", "hoa", "hoa");
        trace.text("1", expected, "hoa1");
    }
    for (policy, expected) in [(A, "kh\u{1ecf}e"), (B, "kho\u{1ebb}")] {
        let mut trace = Trace::new(telex(FREE, policy));
        trace.text("k", "k", "k");
        trace.text("h", "kh", "kh");
        trace.text("o", "kho", "kho");
        trace.text("e", "khoe", "khoe");
        trace.text("r", expected, "khoer");
        let mut trace = Trace::new(vni(FREE, policy));
        trace.text("k", "k", "k");
        trace.text("h", "kh", "kh");
        trace.text("o", "kho", "kho");
        trace.text("e", "khoe", "khoe");
        trace.text("3", expected, "khoe3");
    }
    // `uy` is an open nucleus under both policies.
    for policy in [A, B] {
        let expected = if policy == A {
            "th\u{fa}y"
        } else {
            "thu\u{fd}"
        };
        let mut trace = Trace::new(telex(FREE, policy));
        trace.text("t", "t", "t");
        trace.text("h", "th", "th");
        trace.text("u", "thu", "thu");
        trace.text("y", "thuy", "thuy");
        trace.text("s", expected, "thuys");
        let mut trace = Trace::new(vni(FREE, policy));
        trace.text("t", "t", "t");
        trace.text("h", "th", "th");
        trace.text("u", "thu", "thu");
        trace.text("y", "thuy", "thuy");
        trace.text("1", expected, "thuy1");
    }
    // Closure moves both policies to the nucleus; the raw key order is not
    // rewritten and the tone is not duplicated.
    for policy in [A, B] {
        let mut trace = Trace::new(vni(FREE, policy));
        trace.text("h", "h", "h");
        trace.text("o", "ho", "ho");
        trace.text("a", "hoa", "hoa");
        let open = if policy == A { "h\u{f3}a" } else { "ho\u{e1}" };
        trace.text("1", open, "hoa1");
        trace.text("n", "ho\u{e1}n", "hoa1n");
        trace.text("g", "ho\u{e1}ng", "hoa1ng");
    }
    // Strict mode keeps the same rendered hosts for complete syllables and
    // commits them.
    let mut trace = Trace::new(telex(STRICT, B));
    trace.text("h", "h", "h");
    trace.text("o", "ho", "ho");
    trace.text("a", "hoa", "hoa");
    trace.text("s", "ho\u{e1}", "hoas");
    trace.resolved(Event::Commit, "ho\u{e1}");
    let mut trace = Trace::new(vni(STRICT, B));
    trace.text("k", "k", "k");
    trace.text("h", "kh", "kh");
    trace.text("o", "kho", "kho");
    trace.text("e", "khoe", "khoe");
    trace.text("3", "kho\u{1ebb}", "khoe3");
    trace.resolved(Event::Commit, "kho\u{1ebb}");
    let mut trace = Trace::new(vni(STRICT, B));
    trace.text("h", "h", "h");
    trace.text("o", "ho", "ho");
    trace.text("a", "hoa", "hoa");
    trace.text("n", "hoan", "hoan");
    trace.text("1", "ho\u{e1}n", "hoan1");
    trace.resolved(Event::Commit, "ho\u{e1}n");
}

// ---------------------------------------------------------------------------
// StrictStructure versus FreeMarking resolution and Commit/Cancel/RestoreRaw.
// ---------------------------------------------------------------------------

#[test]
fn strict_commit_uses_render_or_exact_raw_and_free_uses_render() {
    // Complete valid syllables commit the rendered form in both methods.
    let mut trace = Trace::new(telex(STRICT, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("e", "ti\u{ea}", "tiee");
    trace.text("s", "ti\u{1ebf}", "tiees");
    trace.text("n", "ti\u{1ebf}n", "tieesn");
    trace.text("g", "ti\u{1ebf}ng", "tieesng");
    trace.resolved(Event::Commit, "ti\u{1ebf}ng");
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("6", "ti\u{ea}", "tie6");
    trace.text("n", "ti\u{ea}n", "tie6n");
    trace.text("g", "ti\u{ea}ng", "tie6ng");
    trace.text("1", "ti\u{1ebf}ng", "tie6ng1");
    trace.resolved(Event::Commit, "ti\u{1ebf}ng");
    // Incomplete checked finals and recoverable prefixes commit exact raw.
    let mut trace = Trace::new(telex(STRICT, A));
    trace.text("b", "b", "b");
    trace.text("a", "ba", "ba");
    trace.text("t", "bat", "bat");
    trace.resolved(Event::Commit, "bat");
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("b", "b", "b");
    trace.text("a", "ba", "ba");
    trace.text("t", "bat", "bat");
    trace.text("2", "b\u{e0}t", "bat2");
    trace.resolved(Event::Commit, "bat2");
    // `thuyen` is not a complete syllable (the `yen` final is not licensed),
    // so strict commits exact raw even though a marked preedit is displayed.
    let mut trace = Trace::new(vni(STRICT, B));
    trace.text("t", "t", "t");
    trace.text("h", "th", "th");
    trace.text("u", "thu", "thu");
    trace.text("y", "thuy", "thuy");
    trace.text("e", "thuye", "thuye");
    trace.text("n", "thuyen", "thuyen");
    trace.text("1", "thuy\u{e9}n", "thuyen1");
    trace.resolved(Event::Commit, "thuyen1");
    // The Telex spelling of the same open unit follows the same rule.
    let mut trace = Trace::new(telex(STRICT, B));
    trace.text("t", "t", "t");
    trace.text("h", "th", "th");
    trace.text("u", "thu", "thu");
    trace.text("y", "thuy", "thuy");
    trace.text("e", "thuye", "thuye");
    trace.text("n", "thuyen", "thuyen");
    trace.text("s", "thuy\u{e9}n", "thuyens");
    trace.resolved(Event::Commit, "thuyens");
    // A locked escape spelling is not CompleteValid, so strict commits raw.
    let mut trace = Trace::new(telex(STRICT, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.text("w", "aw", "aww");
    trace.resolved(Event::Commit, "aww");
    let mut trace = Trace::new(vni(STRICT, A));
    trace.text("a", "a", "a");
    trace.text("6", "\u{e2}", "a6");
    trace.text("6", "a6", "a66");
    trace.resolved(Event::Commit, "a66");
    // FreeMarking commits the rendered form for the same invalid unit.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("b", "b", "b");
    trace.text("a", "ba", "ba");
    trace.text("t", "bat", "bat");
    trace.text("s", "b\u{e1}t", "bats");
    trace.resolved(Event::Commit, "b\u{e1}t");
}

#[test]
fn commit_cancel_restore_raw_and_boundary_dispositions() {
    // Empty-composition dispositions: explicit lifecycle requests are
    // consumed no-ops; Undo, Backspace and Boundary pass.
    for event in [Event::Commit, Event::Cancel, Event::RestoreRaw] {
        let mut trace = Trace::new(vni(FREE, A));
        trace.ctl(event, "", "");
    }
    for event in [Event::Undo, Event::Backspace, Event::Boundary] {
        let mut trace = Trace::new(vni(FREE, A));
        trace.pass_empty(event);
    }
    // Cancel discards the owned preedit and keeps no raw.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.ctl(Event::Cancel, "", "");
    // RestoreRaw commits exact retained bytes, including an escape spelling.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.text("1", "a1", "a11");
    trace.resolved(Event::RestoreRaw, "a11");
    // A text boundary resolves first and forwards once; telex `aw` displays
    // `ă`, so the resolved funnels the displayed form, not the raw key.
    let mut trace = Trace::new(telex(FREE, A));
    trace.text("a", "a", "a");
    trace.text("w", "\u{103}", "aw");
    trace.pass(Event::Text(" "), "\u{103}");
    // Imported Unicode keeps its exact bytes in RestoreRaw.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a\u{301}", "\u{e1}", "a\u{301}");
    trace.text("2", "\u{e0}", "a\u{301}2");
    trace.resolved(Event::RestoreRaw, "a\u{301}2");
}

// ---------------------------------------------------------------------------
// Mode switching, NFC/NFD and imported marks.
// ---------------------------------------------------------------------------

#[test]
fn vni_mode_switching_resolves_then_english_passes_and_returns_literal() {
    // A real mode change resolves with the old options and consumes; the next
    // English event passes untouched; returning to Vietnamese does not replay
    // the composition, and a literal digit now blocks decoding.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.mode(Mode::English, "", "", Some("\u{e1}"));
    trace.pass_empty(Event::Text("1"));
    trace.mode(Mode::Vietnamese, "", "", None);
    trace.text("1", "1", "1");
    trace.text("a", "1a", "1a");
    trace.text("1", "1a1", "1a1");
    // An identical mode request is a consumed no-op that keeps the preedit.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("a", "a", "a");
    trace.text("1", "\u{e1}", "a1");
    trace.mode(Mode::Vietnamese, "\u{e1}", "a1", None);
    trace.text("2", "\u{e0}", "a12");
    // English bypasses VNI commands entirely.
    let mut options = vni(FREE, A);
    options.mode = Mode::English;
    let mut trace = Trace::new(options);
    trace.pass_empty(Event::Text("a"));
    trace.pass_empty(Event::Text("1"));
}

#[test]
fn nfc_and_nfd_preserve_rendering_and_imported_raw_bytes() {
    // NFD output renders decomposed and commits the exact decomposed bytes;
    // raw stays the ASCII key sequence.
    let mut options = vni(FREE, A);
    options.output_normalization = Normalization::Nfd;
    let mut trace = Trace::new(options);
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("6", "tie\u{302}", "tie6");
    trace.text("n", "tie\u{302}n", "tie6n");
    trace.text("g", "tie\u{302}ng", "tie6ng");
    trace.text("1", "tie\u{302}\u{301}ng", "tie6ng1");
    trace.resolved(Event::Commit, "tie\u{302}\u{301}ng");
    // In NFC an imported mark is preserved on the glyph it arrived on; a
    // command that would repeat it is literal and the literal digit then
    // blocks further decoding, while raw keeps the exact supplied bytes.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("e\u{302}\u{301}", "\u{1ebf}", "e\u{302}\u{301}");
    trace.text("1", "\u{1ebf}1", "e\u{302}\u{301}1");
    trace.text("2", "\u{1ebf}12", "e\u{302}\u{301}12");
    trace.resolved(Event::RestoreRaw, "e\u{302}\u{301}12");
    // Imported marks displayed in NFD keep their exact supplied bytes; a
    // same-value tone key appends literally.
    let mut options = vni(FREE, A);
    options.output_normalization = Normalization::Nfd;
    let mut trace = Trace::new(options);
    trace.text("e\u{302}\u{301}", "e\u{302}\u{301}", "e\u{302}\u{301}");
    trace.text("1", "e\u{302}\u{301}1", "e\u{302}\u{301}1");
    // Strict NFD import commits the exact supplied spelling; a later literal
    // digit is appended, not decoded.
    let mut options = vni(STRICT, A);
    options.output_normalization = Normalization::Nfd;
    let mut trace = Trace::new(options);
    trace.text("e\u{302}\u{301}", "e\u{302}\u{301}", "e\u{302}\u{301}");
    trace.resolved(Event::Commit, "e\u{302}\u{301}");
    let mut options = vni(STRICT, A);
    options.output_normalization = Normalization::Nfd;
    let mut trace = Trace::new(options);
    trace.text("e\u{302}\u{301}", "e\u{302}\u{301}", "e\u{302}\u{301}");
    trace.text("1", "e\u{302}\u{301}1", "e\u{302}\u{301}1");
    // NFC is the default: the same keys render precomposed.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("t", "t", "t");
    trace.text("i", "ti", "ti");
    trace.text("e", "tie", "tie");
    trace.text("6", "ti\u{ea}", "tie6");
    trace.text("n", "ti\u{ea}n", "tie6n");
    trace.text("g", "ti\u{ea}ng", "tie6ng");
    trace.text("1", "ti\u{1ebf}ng", "tie6ng1");
    // Mixed case is per glyph for VNI digits.
    let mut trace = Trace::new(vni(FREE, A));
    trace.text("T", "T", "T");
    trace.text("i", "Ti", "Ti");
    trace.text("e", "Tie", "Tie");
    trace.text("6", "Ti\u{ea}", "Tie6");
    trace.text("1", "Ti\u{1ebf}", "Tie61");
    trace.text("n", "Ti\u{1ebf}n", "Tie61n");
    trace.text("g", "Ti\u{1ebf}ng", "Tie61ng");
}

// ---------------------------------------------------------------------------
// Capacity limits through VNI keys.
// ---------------------------------------------------------------------------

#[test]
fn vni_displayed_cap_allows_256_and_rolls_the_257th_over() {
    let options = vni(FREE, A);
    let mut engine = Engine::new(options);
    let bs = "b".repeat(257);
    let mut previous = String::new();
    for index in 0..256 {
        let revision = index as u64;
        let transition = engine.handle(Event::Text(&bs[index..=index])).unwrap();
        assert_eq!(transition.previous_revision, revision);
        assert_eq!(transition.revision, revision + 1);
        assert_eq!(transition.previous_composition, previous);
        assert_eq!(transition.committed, None);
        assert_eq!(transition.decision, Decision::Consumed);
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.composition.chars().count(), index + 1);
        assert_eq!(snapshot.raw, bs[..=index]);
        previous = transition.composition;
    }
    assert_eq!(engine.snapshot().composition.chars().count(), 256);
    let trigger = engine.handle(Event::Text(&bs[256..=256])).unwrap();
    assert_eq!(trigger.committed.as_deref(), Some(&bs[..256]));
    assert_eq!(trigger.composition, "");
    assert_eq!(trigger.decision, Decision::PassThrough);
    assert_eq!(trigger.revision, 257);
    assert_eq!(engine.snapshot().raw, "");
    assert_eq!(engine.snapshot().composition, "");
    // Resume empty; the passed trigger was not retained or applied.
    let next = engine.handle(Event::Text("a")).unwrap();
    assert_eq!(next.composition, "a");
    assert_eq!(next.decision, Decision::Consumed);
    assert_eq!(engine.snapshot().raw, "a");
}

#[test]
fn vni_raw_cap_allows_1024_and_passes_the_1025th() {
    let mut engine = Engine::new(vni(FREE, A));
    engine.handle(Event::Text("a")).unwrap();
    // 1 + 1,022 alternating distinct tone keys = 1,023 retained events with a
    // single displayed glyph, isolating the raw cap from the glyph cap.
    for index in 0..1022 {
        let key = if index % 2 == 0 { "1" } else { "2" };
        let transition = engine.handle(Event::Text(key)).unwrap();
        assert_eq!(transition.committed, None);
        assert_eq!(transition.decision, Decision::Consumed);
    }
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.raw.chars().count(), 1023);
    assert_eq!(snapshot.composition, "\u{e0}", "last key was grave");
    // The 1,024th retained event is legal and leaves the acute tone.
    let filled = engine.handle(Event::Text("1")).unwrap();
    assert_eq!(filled.committed, None);
    assert_eq!(filled.composition, "\u{e1}");
    assert_eq!(engine.snapshot().raw.chars().count(), 1024);
    // The 1,025th attempt resolves the previous render and passes once.
    let trigger = engine.handle(Event::Text("2")).unwrap();
    assert_eq!(trigger.committed.as_deref(), Some("\u{e1}"));
    assert_eq!(trigger.composition, "");
    assert_eq!(trigger.decision, Decision::PassThrough);
    assert_eq!(engine.snapshot().raw, "");
    let next = engine.handle(Event::Text("a")).unwrap();
    assert_eq!(next.composition, "a");
    assert_eq!(engine.snapshot().raw, "a");
}

#[test]
fn vni_overflow_commits_render_or_raw_by_validation_policy() {
    for (validation, expected) in [
        (STRICT, format!("a1{}", "b".repeat(255))),
        (FREE, format!("\u{e1}{}", "b".repeat(255))),
    ] {
        let mut engine = Engine::new(vni(validation, A));
        engine.handle(Event::Text("a")).unwrap();
        let tone = engine.handle(Event::Text("1")).unwrap();
        assert_eq!(tone.composition, "\u{e1}");
        for _ in 0..255 {
            engine.handle(Event::Text("b")).unwrap();
        }
        assert_eq!(engine.snapshot().composition.chars().count(), 256);
        // The escape key would make glyph 257: the previous composition
        // resolves under its policy, and the trigger passes once.
        let trigger = engine.handle(Event::Text("b")).unwrap();
        assert_eq!(trigger.committed.as_deref(), Some(expected.as_str()));
        assert_eq!(trigger.decision, Decision::PassThrough);
        assert_eq!(engine.snapshot().raw, "");
        assert_eq!(engine.snapshot().composition, "");
    }
}

// ---------------------------------------------------------------------------
// Cross-method agreement on shared structural targets.
// ---------------------------------------------------------------------------

#[test]
fn telex_and_vni_reach_the_same_rendered_targets() {
    // The two key sets are different raw bytes but must render the same
    // independently authored target.
    for (telex_keys, vni_keys, expected) in [
        (
            vec!["t", "i", "e", "e", "s", "n", "g"],
            vec!["t", "i", "e", "6", "1", "n", "g"],
            "ti\u{1ebf}ng",
        ),
        (
            vec!["t", "i", "e", "e", "n", "g", "s"],
            vec!["t", "i", "e", "6", "n", "g", "1"],
            "ti\u{1ebf}ng",
        ),
        (
            vec!["h", "o", "a", "s"],
            vec!["h", "o", "a", "1"],
            "h\u{f3}a",
        ),
        (
            vec!["d", "d", "a", "a", "j"],
            vec!["d", "9", "a", "6", "5"],
            "\u{111}\u{1ead}",
        ),
        (
            vec!["t", "r", "u", "o", "w", "n", "g", "f"],
            vec!["t", "r", "u", "o", "n", "g", "7", "2"],
            "tr\u{1b0}\u{1edd}ng",
        ),
        (
            vec!["u", "w", "o", "w", "f"],
            vec!["u", "7", "o", "7", "2"],
            "\u{1b0}\u{1edd}",
        ),
    ] {
        let mut telex_engine = Engine::new(telex(FREE, A));
        let mut last = None;
        for key in &telex_keys {
            last = Some(telex_engine.handle(Event::Text(key)).unwrap());
        }
        assert_eq!(last.unwrap().composition, expected, "Telex {telex_keys:?}");
        assert_eq!(telex_engine.snapshot().raw, telex_keys.concat());
        let mut vni_engine = Engine::new(vni(FREE, A));
        let mut last = None;
        for key in &vni_keys {
            last = Some(vni_engine.handle(Event::Text(key)).unwrap());
        }
        assert_eq!(last.unwrap().composition, expected, "VNI {vni_keys:?}");
        assert_eq!(vni_engine.snapshot().raw, vni_keys.concat());
    }
}
