//! M3 engine integration goldens for `ponta-core`.
//!
//! Every expected composition, raw projection, commit, disposition and
//! revision in this file is authored by hand from `docs/ENGINE_SPEC.md`,
//! `docs/INPUT_METHODS.md`, `docs/ORTHOGRAPHY.md` and `docs/DECISIONS.md`
//! D-003..D-010/D-015/D-016. No expectation is produced by the crate under
//! test, and no fixture is generated from an engine run. The suite was first
//! compiled against the locked public API before the engine existed, so the
//! red baseline is a compile failure, not a behavioral pass.
//!
//! `raw` is the byte-exact retained input projection (consumed command keys
//! included, forwarded keys excluded). A passed `Text` event is never added to
//! raw; a commit never appears in the next raw projection.
//!
//! Synthetic data only: no real typed input, surrounding text or user content.
//!
//! Reproduce:
//!   cargo test -p ponta-core --locked --offline --test engine_m3

#![forbid(unsafe_code)]

use ponta_core::orthography::{TonePolicy, ValidationPolicy};
use ponta_core::unicode::Normalization;
use ponta_core::{CoreError, Decision, Engine, Event, InputMethod, Mode, Options, Transition};
use unicode_segmentation::UnicodeSegmentation as _;

// ---------------------------------------------------------------------------
// Options builders (one fresh value per call; `Options` is not assumed `Copy`).
// ---------------------------------------------------------------------------

fn telex_options() -> Options {
    Options::default()
}

fn vni_options() -> Options {
    Options {
        input_method: InputMethod::Vni,
        ..Options::default()
    }
}

fn policy_b_options() -> Options {
    Options {
        tone_policy: TonePolicy::B,
        ..Options::default()
    }
}

fn strict_options() -> Options {
    Options {
        validation: ValidationPolicy::StrictStructure,
        ..Options::default()
    }
}

fn english_options() -> Options {
    Options {
        mode: Mode::English,
        ..Options::default()
    }
}

fn english_vni_options() -> Options {
    Options {
        mode: Mode::English,
        input_method: InputMethod::Vni,
        ..Options::default()
    }
}

fn strict_b_options() -> Options {
    Options {
        validation: ValidationPolicy::StrictStructure,
        tone_policy: TonePolicy::B,
        ..Options::default()
    }
}

// Keep these enums referenced so the builders stay coupled to the typed API
// even if a future edit drops a test that uses one of them.
const _: Option<Normalization> = Some(Normalization::Nfc);

// ---------------------------------------------------------------------------
// Trace helpers.
// ---------------------------------------------------------------------------

/// One logical input, stored so the same stream can be replayed or rebuilt.
#[derive(Clone, Copy)]
enum Input<'a> {
    Text(&'a str),
    Backspace,
    Undo,
    RestoreRaw,
    Commit,
    Cancel,
    Boundary,
    SetMode(Mode),
    SetOptions(fn() -> Options),
}

impl<'a> Input<'a> {
    fn into_event(self) -> Event<'a> {
        match self {
            Input::Text(text) => Event::Text(text),
            Input::Backspace => Event::Backspace,
            Input::Undo => Event::Undo,
            Input::RestoreRaw => Event::RestoreRaw,
            Input::Commit => Event::Commit,
            Input::Cancel => Event::Cancel,
            Input::Boundary => Event::Boundary,
            Input::SetMode(mode) => Event::SetMode(mode),
            Input::SetOptions(build) => Event::SetOptions(build()),
        }
    }
}

/// Expected outcome after one successful logical event.
#[derive(Clone, Copy)]
struct Expect<'a> {
    composition: &'a str,
    raw: &'a str,
    commit: Option<&'a str>,
    consumed: bool,
}

fn kept<'a>(composition: &'a str, raw: &'a str) -> Expect<'a> {
    Expect {
        composition,
        raw,
        commit: None,
        consumed: true,
    }
}

fn kept_commit<'a>(composition: &'a str, raw: &'a str, commit: &'a str) -> Expect<'a> {
    Expect {
        composition,
        raw,
        commit: Some(commit),
        consumed: true,
    }
}

fn passed<'a>(composition: &'a str, raw: &'a str) -> Expect<'a> {
    Expect {
        composition,
        raw,
        commit: None,
        consumed: false,
    }
}

fn passed_commit<'a>(composition: &'a str, raw: &'a str, commit: &'a str) -> Expect<'a> {
    Expect {
        composition,
        raw,
        commit: Some(commit),
        consumed: false,
    }
}

/// Handle one event and check every observable field of the transition and the
/// resulting snapshot. Returns the new rendered composition.
fn check_step(
    engine: &mut Engine,
    revision: u64,
    previous_composition: &str,
    input: Input<'_>,
    expected: Expect<'_>,
) -> String {
    let transition = match engine.handle(input.into_event()) {
        Ok(transition) => transition,
        Err(_) => panic!("revision {revision}: unexpected typed error"),
    };
    assert!(
        transition.previous_revision == revision,
        "revision {revision}: previous_revision must be the pre-event revision"
    );
    assert!(
        transition.revision == revision + 1,
        "revision {revision}: every successful event advances exactly one revision"
    );
    assert!(
        transition.previous_composition == previous_composition,
        "revision {revision}: previous_composition must be the pre-event preedit"
    );
    assert!(
        transition.composition == expected.composition,
        "revision {revision}: composition mismatch"
    );
    assert!(
        transition.committed.as_deref() != Some(""),
        "revision {revision}: no commit may be Some(\"\")"
    );
    assert!(
        transition.committed.as_deref() == expected.commit,
        "revision {revision}: commit mismatch"
    );
    let disposition = if expected.consumed {
        Decision::Consumed
    } else {
        Decision::PassThrough
    };
    assert!(
        transition.decision == disposition,
        "revision {revision}: disposition mismatch"
    );

    let snapshot = engine.snapshot();
    assert!(
        snapshot.revision == transition.revision,
        "revision {revision}: snapshot revision must match the transition"
    );
    assert!(
        snapshot.composition == transition.composition,
        "revision {revision}: snapshot composition must match the transition"
    );
    assert!(
        snapshot.raw == expected.raw,
        "revision {revision}: raw projection mismatch"
    );
    transition.composition
}

/// Run a fixed trace from revision 0 and check the final snapshot as well.
fn run(options: Options, inputs: &[Input<'_>], expected: &[Expect<'_>]) {
    assert_eq!(inputs.len(), expected.len(), "trace length mismatch");
    let mut engine = Engine::new(options);
    let mut revision = 0u64;
    let mut composition = String::new();
    for (input, expected) in inputs.iter().zip(expected) {
        composition = check_step(&mut engine, revision, &composition, *input, *expected);
        revision += 1;
    }
    let snapshot = engine.snapshot();
    assert!(
        snapshot.revision == revision,
        "final revision must equal the number of successful events"
    );
    assert!(
        snapshot.composition == composition,
        "final composition must be the last step's composition"
    );
}

/// Handle one event and return the transition, failing on a typed error.
fn drive(engine: &mut Engine, input: Input<'_>) -> Transition {
    match engine.handle(input.into_event()) {
        Ok(transition) => transition,
        Err(_) => panic!("unexpected typed error"),
    }
}

/// Invalid payloads must be atomic: same snapshot, same revision, no commit.
fn expect_invalid_text(engine: &mut Engine, input: Input<'_>) -> CoreError {
    let before = engine.snapshot();
    let error = match engine.handle(input.into_event()) {
        Ok(_) => panic!("expected CoreError::InvalidText"),
        Err(error) => error,
    };
    let after = engine.snapshot();
    assert!(
        before == after,
        "a typed error must not change any snapshot field"
    );
    assert!(
        matches!(error, CoreError::InvalidText),
        "the invalid-payload error must be CoreError::InvalidText"
    );
    error
}

/// Count displayed scalars in an ASCII-only test value (1 scalar = 1 EGC).
fn ascii_len(text: &str) -> usize {
    assert!(text.is_ascii(), "capacity probes stay ASCII: {text:?}");
    text.chars().count()
}

// ---------------------------------------------------------------------------
// Event contract: revisions, dispositions, state and control events.
// (ENGINE_SPEC "Logical API and transitions" / DECISIONS D-005.)
// ---------------------------------------------------------------------------

#[test]
fn synthetic_revision_trace_matches_spec_example() {
    // Documented trace: a → 1, s → 2, Space → 3 (commit á), empty Commit → 4,
    // then an invalid empty Text leaves revision 4 with no state change.
    let mut engine = Engine::new(telex_options());
    let mut composition = String::new();
    for (revision, (input, expect)) in [
        (Input::Text("a"), kept("a", "a")),
        (Input::Text("s"), kept("\u{e1}", "as")),
        (Input::Text(" "), passed_commit("", "", "\u{e1}")),
        (Input::Commit, kept("", "")),
    ]
    .into_iter()
    .enumerate()
    {
        composition = check_step(&mut engine, revision as u64, &composition, input, expect);
    }
    expect_invalid_text(&mut engine, Input::Text(""));
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.revision, 4, "error must not advance the revision");
    assert_eq!(snapshot.composition, "");
    assert_eq!(snapshot.raw, "");
    assert_eq!(snapshot.options, telex_options());
}

#[test]
fn english_text_passes_with_no_composition_or_commit() {
    let inputs = [
        Input::Text("n"),
        Input::Text("p"),
        Input::Text("m"),
        Input::Text(" "),
        Input::Text("1"),
        Input::Text("."),
        Input::Text("\u{e1}"),
    ];
    let expected = [
        passed("", ""),
        passed("", ""),
        passed("", ""),
        passed("", ""),
        passed("", ""),
        passed("", ""),
        passed("", ""),
    ];
    run(english_options(), &inputs, &expected);
    // English also bypasses method commands: `s` never becomes a tone.
    let inputs = [Input::Text("a"), Input::Text("s")];
    run(
        english_options(),
        &inputs,
        &[passed("", ""), passed("", "")],
    );
    run(
        english_vni_options(),
        &inputs,
        &[passed("", ""), passed("", "")],
    );
}

#[test]
fn empty_control_noops_are_consumed_without_commit() {
    for (input, expect) in [
        (Input::Commit, kept("", "")),
        (Input::Cancel, kept("", "")),
        (Input::RestoreRaw, kept("", "")),
    ] {
        // An empty composition has no owned preedit, so Backspace and an
        // Undo with no eligible checkpoint are the controls that pass.
        run(telex_options(), &[input], &[expect]);
    }
    run(telex_options(), &[Input::Undo], &[passed("", "")]);
}

#[test]
fn undo_without_checkpoint_consumes_nonempty_composition() {
    // ENGINE_SPEC: no eligible checkpoint → pass only if empty; a nonempty
    // composition consumes it as a no-op.
    run(
        telex_options(),
        &[Input::Text("b"), Input::Undo, Input::Text("b")],
        &[kept("b", "b"), kept("b", "b"), kept("bb", "bb")],
    );
}

#[test]
fn empty_backspace_passes_the_original_event() {
    run(telex_options(), &[Input::Backspace], &[passed("", "")]);
    run(
        telex_options(),
        &[Input::Text("a"), Input::Backspace, Input::Backspace],
        &[kept("a", "a"), kept("", ""), passed("", "")],
    );
}

#[test]
fn boundary_resolves_then_passes_once() {
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Boundary,
            Input::Text("x"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            passed_commit("", "", "\u{e1}"),
            kept("x", "x"),
        ],
    );
}

#[test]
fn unsupported_cluster_resolves_preedit_and_passes() {
    // Emoji and a foreign/unsupported cluster are not boundaries in the
    // commit: the commit contains only the owned preedit.
    run(
        telex_options(),
        &[Input::Text("a"), Input::Text("s"), Input::Text("\u{1f600}")],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            passed_commit("", "", "\u{e1}"),
        ],
    );
}

#[test]
fn identical_mode_and_options_changes_are_noops() {
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::SetMode(Mode::Vietnamese),
            Input::SetOptions(telex_options),
            Input::Text("s"),
        ],
        &[
            kept("a", "a"),
            kept("a", "a"),
            kept("a", "a"),
            kept("\u{e1}", "as"),
        ],
    );
}

#[test]
fn real_mode_change_resolves_with_old_options_then_passes() {
    // Switching to English after `as` commits `á` using the old options and
    // leaves no composition; the next English text passes through.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::SetMode(Mode::English),
            Input::Text("x"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept_commit("", "", "\u{e1}"),
            passed("", ""),
        ],
    );
}

#[test]
fn strict_options_change_resolves_old_raw_not_marked_render() {
    // Under StrictStructure the bare onset `DD` is not a complete syllable,
    // so switching to FreeMarking at that boundary commits exact raw `DD`.
    run(
        strict_options(),
        &[
            Input::Text("D"),
            Input::Text("D"),
            Input::SetOptions(telex_options),
        ],
        &[
            kept("D", "D"),
            kept("\u{110}", "DD"),
            kept_commit("", "", "DD"),
        ],
    );
    // The installed FreeMarking options now apply to the next composition.
    run(
        strict_options(),
        &[
            Input::Text("D"),
            Input::Text("D"),
            Input::SetOptions(telex_options),
            Input::Text("a"),
            Input::Text("a"),
            Input::Text("j"),
        ],
        &[
            kept("D", "D"),
            kept("\u{110}", "DD"),
            kept_commit("", "", "DD"),
            kept("a", "a"),
            kept("\u{e2}", "aa"),
            kept("\u{1ead}", "aaj"),
        ],
    );
}

#[test]
fn invalid_events_keep_state_and_usable_undo() {
    let mut engine = Engine::new(telex_options());
    assert_eq!(
        drive(&mut engine, Input::Text("a")).composition,
        "a",
        "seed composition"
    );
    assert_eq!(
        drive(&mut engine, Input::Text("s")).composition,
        "\u{e1}",
        "tone applies"
    );
    expect_invalid_text(&mut engine, Input::Text(""));
    expect_invalid_text(&mut engine, Input::Text("ab"));
    // The pre-error Undo checkpoint is still live: `á` → `a`, raw `a`.
    let transition = drive(&mut engine, Input::Undo);
    assert_eq!(transition.composition, "a");
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.raw, "a");
    assert_eq!(snapshot.revision, 3, "only successful events count");
}

#[test]
fn english_mode_never_consumes_invalid_empty_text() {
    let mut engine = Engine::new(english_options());
    expect_invalid_text(&mut engine, Input::Text(""));
    let transition = drive(&mut engine, Input::Text("q"));
    assert_eq!(transition.decision, Decision::PassThrough);
    assert_eq!(transition.composition, "");
    assert_eq!(transition.committed, None);
}

#[test]
fn nfd_output_normalization_renders_decomposed_glyphs() {
    let options = Options {
        output_normalization: Normalization::Nfd,
        ..Options::default()
    };
    run(
        options,
        &[Input::Text("a"), Input::Text("s"), Input::Commit],
        &[
            kept("a", "a"),
            kept("a\u{301}", "as"),
            kept_commit("", "", "a\u{301}"),
        ],
    );
}

#[test]
fn cross_event_join_resolves_raw_and_passes_the_mark() {
    // A combining acute supplied as its own EGC would join the rendered `á`
    // under UAX #29. The engine must not rewrite an app-owned split cluster:
    // it commits exact raw `as` and passes the mark unchanged.
    run(
        telex_options(),
        &[Input::Text("a"), Input::Text("s"), Input::Text("\u{301}")],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            passed_commit("", "", "as"),
        ],
    );
    // The next event starts a fresh, uncompounded state.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("\u{301}"),
            Input::Text("a"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            passed_commit("", "", "as"),
            kept("a", "a"),
        ],
    );
}

// ---------------------------------------------------------------------------
// Shared command decoding and targeting (INPUT_METHODS "Targets").
// ---------------------------------------------------------------------------

/// Upper/lowercase are preserved per glyph; commands match key case-insensitively.
#[test]
fn uppercase_telex_commands_target_preserving_case() {
    run(
        telex_options(),
        &[
            Input::Text("T"),
            Input::Text("I"),
            Input::Text("E"),
            Input::Text("E"),
            Input::Text("N"),
            Input::Text("G"),
            Input::Text("S"),
        ],
        &[
            kept("T", "T"),
            kept("TI", "TI"),
            kept("TIE", "TIE"),
            kept("TI\u{ca}", "TIEE"),
            kept("TI\u{ca}N", "TIEEN"),
            kept("TI\u{ca}NG", "TIEENG"),
            kept("TI\u{1ebe}NG", "TIEENGS"),
        ],
    );
    run(
        telex_options(),
        &[
            Input::Text("d"),
            Input::Text("D"),
            Input::Text("a"),
            Input::Text("A"),
            Input::Text("j"),
        ],
        &[
            kept("d", "d"),
            kept("\u{111}", "dD"),
            kept("\u{111}a", "dDa"),
            kept("\u{111}\u{e2}", "dDaA"),
            kept("\u{111}\u{1ead}", "dDaAj"),
        ],
    );
}

/// `d`/`đ` may be stroked only at the beginning of the owned unit.
#[test]
fn interior_d_is_not_a_stroke_target() {
    run(
        telex_options(),
        &[Input::Text("a"), Input::Text("d"), Input::Text("d")],
        &[kept("a", "a"), kept("ad", "ad"), kept("add", "add")],
    );
}

/// `g` + tone, then a vowel: `gi` onset loses its nucleus so the tone moves.
#[test]
fn gif_then_vowel_relocates_tone() {
    run(
        telex_options(),
        &[
            Input::Text("g"),
            Input::Text("i"),
            Input::Text("f"),
            Input::Text("a"),
            Input::Backspace,
        ],
        &[
            kept("g", "g"),
            kept("gi", "gi"),
            kept("g\u{ec}", "gif"),
            kept("gi\u{e0}", "gifa"),
            // Backspace deletes the tone host `a`: ENGINE_SPEC says the tone is
            // cleared when its host is deleted, and the `f` trigger's
            // provenance is exclusive to that glyph, so it leaves raw too.
            // The surviving token is not re-analyzed into a new tone.
            kept("gi", "gi"),
        ],
    );
}

/// A Telex doubling command only doubles the *immediate* displayed tail.
#[test]
fn telex_doubling_requires_the_immediate_tail() {
    run(
        telex_options(),
        &[Input::Text("a"), Input::Text("b"), Input::Text("a")],
        &[kept("a", "a"), kept("ab", "ab"), kept("aba", "aba")],
    );
}

/// VNI `9` strokes only an initial `d`; a literal digit blocks later decoding.
#[test]
fn vni_stroke_requires_initial_d_and_digits_block() {
    run(
        vni_options(),
        &[Input::Text("a"), Input::Text("d"), Input::Text("9")],
        &[kept("a", "a"), kept("ad", "ad"), kept("ad9", "ad9")],
    );
    run(
        vni_options(),
        &[Input::Text("d"), Input::Text("9"), Input::Text("9")],
        &[
            kept("d", "d"),
            kept("\u{111}", "d9"),
            // Repeating the active stroke clears it, appends the trigger
            // literally and locks the token.
            kept("d9", "d99"),
        ],
    );
}

/// Repeated tone/shape commands clear the field and lock literal input.
#[test]
fn repeat_escape_clears_and_locks_until_resolution() {
    // `aaa`/`aaaa`: shape repeat escapes and locks.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("a"),
            Input::Text("a"),
            Input::Text("a"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e2}", "aa"),
            kept("aa", "aaa"),
            kept("aaa", "aaaa"),
        ],
    );
    // `ass`/`asss`: the lock persists; a would-be command is literal.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("s"),
            Input::Text("s"),
            Input::Text("f"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("as", "ass"),
            kept("ass", "asss"),
            kept("assf", "asssf"),
        ],
    );
    // `asS` preserves the literal trigger's case.
    run(
        telex_options(),
        &[Input::Text("a"), Input::Text("s"), Input::Text("S")],
        &[kept("a", "a"), kept("\u{e1}", "as"), kept("aS", "asS")],
    );
}

/// Remove marks clears every owned mark but keeps the trigger in raw and the
/// token decodable.
#[test]
fn remove_marks_clears_all_and_does_not_lock() {
    run(
        telex_options(),
        &[
            Input::Text("d"),
            Input::Text("d"),
            Input::Text("a"),
            Input::Text("a"),
            Input::Text("j"),
            Input::Text("z"),
            Input::Text("s"),
        ],
        &[
            kept("d", "d"),
            kept("\u{111}", "dd"),
            kept("\u{111}a", "dda"),
            kept("\u{111}\u{e2}", "ddaa"),
            kept("\u{111}\u{1ead}", "ddaaj"),
            kept("da", "ddaajz"),
            kept("d\u{e1}", "ddaajzs"),
        ],
    );
    // A second removal key is literal; with no mark it is not a lock.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("z"),
            Input::Text("z"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("a", "asz"),
            kept("az", "aszz"),
        ],
    );
}

// ---------------------------------------------------------------------------
// Provenance, Undo, Backspace and strict resolution.
// ---------------------------------------------------------------------------

#[test]
fn undo_after_literal_preserves_later_literals() {
    // `as n` — `as` then a literal `n` — Undo removes only the tone command
    // (`s`), keeps the source `a` and the literal `n`, and reanalyzes.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("n"),
            Input::Undo,
            Input::Text("f"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("\u{e1}n", "asn"),
            kept("an", "an"),
            kept("\u{e0}n", "anf"),
        ],
    );
}

#[test]
fn backspace_after_underscore_style_escape_is_empty() {
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("z"),
            Input::Backspace,
            Input::Backspace,
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("a", "asz"),
            kept("", ""),
            passed("", ""),
        ],
    );
}

#[test]
fn backspace_on_escaped_token_keeps_lock_until_empty() {
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("s"),
            Input::Backspace,
            Input::Text("f"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("as", "ass"),
            // The literal trigger `s` is deleted; the `s` command before it is
            // the surviving raw entry but is not replayed, and the lock holds.
            kept("a", "as"),
            kept("af", "asf"),
        ],
    );
}

#[test]
fn restore_raw_commits_literal_escape_spelling() {
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("z"),
            Input::RestoreRaw,
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("a", "asz"),
            kept_commit("", "", "asz"),
        ],
    );
}

#[test]
fn tone_replacement_keeps_no_superseded_tone() {
    // `asf` replaces the acute; `asff` clears (escape) rather than restoring
    // the superseded acute. Then Undo walks back to the grave.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("f"),
            Input::Undo,
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "as"),
            kept("\u{e0}", "asf"),
            kept("\u{e1}", "as"),
        ],
    );
}

#[test]
fn imported_single_tone_is_preserved_and_can_host_a_command() {
    // An imported precomposed tone is a legal host: a *different* tone
    // replaces it, and RestoreRaw still uses the original bytes.
    run(
        telex_options(),
        &[Input::Text("\u{e9}"), Input::Text("f"), Input::RestoreRaw],
        &[
            kept("\u{e9}", "\u{e9}"),
            kept("\u{e8}", "\u{e9}f"),
            kept_commit("", "", "\u{e9}f"),
        ],
    );
}

#[test]
fn imported_nfd_bytes_survive_undo_and_backspace() {
    // `a` + U+0301 (NFD acute) is recognized output but raw keeps the exact
    // decomposed bytes. Undo returns to the unmarked base and restores them.
    run(
        telex_options(),
        &[
            Input::Text("a\u{301}"),
            Input::Text("s"),
            Input::Undo,
            Input::Text("f"),
        ],
        &[
            kept("\u{e1}", "a\u{301}"),
            // The same-tone command is literal: imported marks are not
            // method-applied, so `s` cannot be a repeat escape.
            kept("\u{e1}s", "a\u{301}s"),
            // Undo here has no live checkpoint (only literal appends), so it
            // is a consumed no-op on the nonempty composition.
            kept("\u{e1}s", "a\u{301}s"),
            // A grave command replaces the imported acute; the literal `s`
            // survives after the host and is never re-decoded.
            kept("\u{e0}s", "a\u{301}sf"),
        ],
    );
}

#[test]
fn imported_marks_are_not_method_applied() {
    // Two supplied tones (on distinct visible glyphs) stay verbatim; no new
    // tone may be invented, no tone may be silently deleted.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Text("\u{e9}"),
            Input::Text("o\u{300}"),
            Input::Text("s"),
            Input::RestoreRaw,
        ],
        &[
            kept("a", "a"),
            kept("a\u{e9}", "a\u{e9}"),
            kept("a\u{e9}o\u{300}", "a\u{e9}o\u{300}"),
            // A same-value tone on an ambiguous multi-tone token is literal.
            kept("a\u{e9}o\u{300}s", "a\u{e9}o\u{300}s"),
            kept_commit("", "", "a\u{e9}o\u{300}s"),
        ],
    );
}

#[test]
fn tone_policy_b_applies_in_free_and_strict_modes() {
    // Policy B places the tone on the second vowel of open `oa`; strict mode
    // still commits the rendered form because `hoa` is a complete syllable.
    run(
        policy_b_options(),
        &[
            Input::Text("h"),
            Input::Text("o"),
            Input::Text("a"),
            Input::Text("s"),
        ],
        &[
            kept("h", "h"),
            kept("ho", "ho"),
            kept("hoa", "hoa"),
            kept("ho\u{e1}", "hoas"),
        ],
    );
    run(
        strict_b_options(),
        &[
            Input::Text("h"),
            Input::Text("o"),
            Input::Text("a"),
            Input::Text("s"),
            Input::Commit,
        ],
        &[
            kept("h", "h"),
            kept("ho", "ho"),
            kept("hoa", "hoa"),
            kept("ho\u{e1}", "hoas"),
            kept_commit("", "", "ho\u{e1}"),
        ],
    );
}

#[test]
fn tone_before_and_after_coda_never_duplicates() {
    for (sequence, expected) in [
        (["t", "i", "e", "e", "n", "g", "s"], "ti\u{1ebf}ng"),
        (["t", "i", "e", "e", "s", "n", "g"], "ti\u{1ebf}ng"),
    ] {
        // Raw is exactly the accepted key sequence; no key is dropped and the
        // tone key is not moved in the projection even when it moves the tone.
        let raw = sequence.concat();
        let inputs: Vec<Input<'_>> = sequence.iter().map(|key| Input::Text(key)).collect();
        let mut engine = Engine::new(telex_options());
        let mut composition = String::new();
        for (revision, input) in inputs.iter().enumerate() {
            let revision = revision as u64;
            if revision + 1 != inputs.len() as u64 {
                // Intermediates are asserted structurally by the fixtures; here
                // only the final transition plus the invariant fields are
                // checked for the earlier keys.
                let transition = drive(&mut engine, *input);
                assert_eq!(transition.previous_revision, revision);
                assert_eq!(transition.revision, revision + 1);
                assert_eq!(transition.previous_composition, composition);
                assert_eq!(transition.committed, None);
                composition = transition.composition;
                continue;
            }
            let expect = Expect {
                composition: expected,
                raw: &raw,
                commit: None,
                consumed: true,
            };
            composition = check_step(&mut engine, revision, &composition, *input, expect);
        }
        assert_eq!(composition, expected);
    }
}

#[test]
fn strict_checked_coda_needs_acute_or_dot_below() {
    // `bat` is an incomplete checked syllable in strict mode: commit is raw.
    run(
        strict_options(),
        &[
            Input::Text("b"),
            Input::Text("a"),
            Input::Text("t"),
            Input::Commit,
        ],
        &[
            kept("b", "b"),
            kept("ba", "ba"),
            kept("bat", "bat"),
            kept_commit("", "", "bat"),
        ],
    );
    // `batj` completes it; rendered text is committed.
    run(
        strict_options(),
        &[
            Input::Text("b"),
            Input::Text("a"),
            Input::Text("t"),
            Input::Text("j"),
            Input::Commit,
        ],
        &[
            kept("b", "b"),
            kept("ba", "ba"),
            kept("bat", "bat"),
            kept("b\u{1ea1}t", "batj"),
            kept_commit("", "", "b\u{1ea1}t"),
        ],
    );
}

// ---------------------------------------------------------------------------
// Bounds and overflow (ENGINE_SPEC "Bounds and overflow", DECISIONS D-007).
// Caps: 256 displayed EGCs and 1,024 retained raw `Text` events per
// composition; equality is legal, the prospective result is assessed first.
// ---------------------------------------------------------------------------

/// Feed one `b` key and require a fully consumed literal append with no commit.
fn feed_b(engine: &mut Engine, bs: &str, index: usize, revision: u64) {
    let transition = drive(engine, Input::Text(&bs[index..=index]));
    assert_eq!(
        transition.revision,
        revision + 1,
        "revision {revision}: a retained key advances exactly once"
    );
    assert_eq!(
        transition.previous_revision, revision,
        "revision {revision}: previous_revision"
    );
    assert_eq!(
        transition.committed, None,
        "revision {revision}: filling the buffer never commits"
    );
    assert_eq!(
        transition.decision,
        Decision::Consumed,
        "revision {revision}: a literal key is consumed in preedit"
    );
}

#[test]
fn displayed_cap_allows_256_and_rolls_the_257th_over() {
    let bs = "b".repeat(257);
    let mut engine = Engine::new(telex_options());
    for (index, revision) in (0..256).enumerate() {
        let revision = revision as u64;
        feed_b(&mut engine, &bs, index, revision);
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.raw, bs[..=index], "exact raw up to 256 keys");
        assert_eq!(
            ascii_len(&snapshot.composition),
            index + 1,
            "displayed EGCs equal the admitted keys"
        );
        assert_eq!(snapshot.revision, revision + 1);
    }
    let revision = 256u64;
    assert_eq!(
        ascii_len(&engine.snapshot().composition),
        256,
        "cap is legal"
    );

    // The 257th key would be glyph 257: the previous composition resolves
    // (not the incoming key) and the trigger passes exactly once.
    let transition = drive(&mut engine, Input::Text(&bs[256..=256]));
    assert_eq!(
        transition.committed.as_deref(),
        Some(&bs[..=255]),
        "commit is exactly the previous 256-glyph composition"
    );
    assert_eq!(transition.previous_composition, bs[..=255]);
    assert_eq!(transition.composition, "");
    assert_eq!(transition.decision, Decision::PassThrough);
    assert_eq!(transition.revision, revision + 1);
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.raw, "", "history is empty after rollover");
    assert_eq!(snapshot.composition, "");
    assert_eq!(snapshot.revision, revision + 1);

    // Resume empty; the next event starts a new composition and the passed
    // trigger was never retained or applied.
    let next = drive(&mut engine, Input::Text("a"));
    assert_eq!(next.composition, "a");
    assert_eq!(next.previous_revision, revision + 1);
    assert_eq!(engine.snapshot().raw, "a");
    assert_eq!(engine.snapshot().composition, "a");
}

#[test]
fn displayed_cap_reclaimed_by_backspace() {
    let bs = "b".repeat(256);
    let mut engine = Engine::new(telex_options());
    for index in 0..bs.len() {
        feed_b(&mut engine, &bs, index, index as u64);
    }
    assert_eq!(ascii_len(&engine.snapshot().composition), 256);
    let transition = drive(&mut engine, Input::Backspace);
    assert_eq!(transition.composition, bs[..255]);
    assert_eq!(transition.decision, Decision::Consumed);
    assert_eq!(engine.snapshot().raw, bs[..255]);
    // One reclaimed glyph means the next key is legal again, not a rollover.
    let transition = drive(&mut engine, Input::Text("b"));
    assert_eq!(transition.committed, None);
    assert_eq!(transition.composition, bs[..=255]);
    assert_eq!(transition.decision, Decision::Consumed);
    assert_eq!(engine.snapshot().raw, bs[..=255]);
}

#[test]
fn raw_event_cap_allows_1024_and_passes_the_1025th() {
    // `a` then alternating distinct tone commands: one displayed EGC, so the
    // retained-event cap is isolated from the glyph cap.
    let mut engine = Engine::new(telex_options());
    let transition = drive(&mut engine, Input::Text("a"));
    assert_eq!(transition.composition, "a");
    for (index, revision) in (0..1023u64).enumerate() {
        let key = if index % 2 == 0 { "s" } else { "f" };
        let transition = drive(&mut engine, Input::Text(key));
        assert_eq!(transition.committed, None, "no implicit resolution");
        assert_eq!(transition.decision, Decision::Consumed);
        assert_eq!(transition.revision, revision + 2);
    }
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.revision, 1024);
    assert_eq!(
        snapshot.raw.chars().count(),
        1024,
        "exactly 1,024 retained raw events is legal"
    );
    // 1 + 1,023 keys, last of which is the acute, leaves preedit `á`.
    assert_eq!(snapshot.composition, "\u{e1}");
    assert_eq!(
        snapshot.composition.graphemes(true).count(),
        1,
        "a single displayed EGC"
    );

    // The 1,025th retained attempt resolves the previous render and passes.
    let transition = drive(&mut engine, Input::Text("f"));
    assert_eq!(transition.committed.as_deref(), Some("\u{e1}"));
    assert_eq!(transition.previous_composition, "\u{e1}");
    assert_eq!(transition.composition, "");
    assert_eq!(transition.decision, Decision::PassThrough);
    assert_eq!(transition.revision, 1025);
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.raw, "", "no retained history after rollover");
    assert_eq!(snapshot.composition, "");
    // A later key begins a fresh composition; the passed `f` is not replayed.
    let next = drive(&mut engine, Input::Text("a"));
    assert_eq!(next.composition, "a");
    assert_eq!(next.decision, Decision::Consumed);
    assert_eq!(engine.snapshot().raw, "a");
}

#[test]
fn raw_cap_reclaimed_by_undo_and_backspace() {
    // Build the same single-glyph 1,024-event composition, then reclaim a raw
    // slot with Undo and verify a further key does not roll over.
    let mut engine = Engine::new(telex_options());
    let _ = drive(&mut engine, Input::Text("a"));
    for index in 0..1023 {
        let key = if index % 2 == 0 { "s" } else { "f" };
        let _ = drive(&mut engine, Input::Text(key));
    }
    assert_eq!(engine.snapshot().raw.chars().count(), 1024);
    let transition = drive(&mut engine, Input::Undo);
    assert_eq!(transition.committed, None);
    assert_eq!(engine.snapshot().composition, "\u{e0}", "previous tone");
    assert_eq!(
        engine.snapshot().raw.chars().count(),
        1023,
        "Undo removed the trigger from raw"
    );
    // Filling the reclaimed slot again is legal; no premature rollover.
    let transition = drive(&mut engine, Input::Text("s"));
    assert_eq!(transition.committed, None);
    assert_eq!(transition.composition, "\u{e1}");
    assert_eq!(engine.snapshot().raw.chars().count(), 1024);
    assert_eq!(transition.decision, Decision::Consumed);

    // Backspace deletes the only glyph and its exclusive raw entries.
    let transition = drive(&mut engine, Input::Backspace);
    assert_eq!(transition.composition, "");
    assert_eq!(engine.snapshot().raw, "");
    let _ = drive(&mut engine, Input::Text("a"));
    assert_eq!(engine.snapshot().raw, "a");
}

#[test]
fn strict_overflow_commits_previous_raw_not_render() {
    let mut engine = Engine::new(strict_options());
    let _ = drive(&mut engine, Input::Text("a"));
    let _ = drive(&mut engine, Input::Text("s"));
    assert_eq!(engine.snapshot().composition, "\u{e1}");
    let bs = "b".repeat(255);
    for index in 0..255 {
        feed_b(&mut engine, &bs, index, index as u64 + 2);
    }
    let expected_raw = format!("as{bs}");
    assert_eq!(engine.snapshot().raw, expected_raw);
    // 257th displayed glyph: strict mode is not CompleteValid, so the commit
    // is the exact retained raw, not the marked render.
    let transition = drive(&mut engine, Input::Text("b"));
    assert_eq!(transition.committed.as_deref(), Some(expected_raw.as_str()));
    assert_eq!(transition.composition, "");
    assert_eq!(transition.decision, Decision::PassThrough);
    assert_eq!(engine.snapshot().raw, "");
    assert_eq!(engine.snapshot().composition, "");
    // A fresh composition starts from the passed trigger never being applied.
    let next = drive(&mut engine, Input::Text("a"));
    assert_eq!(next.composition, "a");
}

#[test]
fn free_overflow_commits_rendered_previous_composition() {
    let mut engine = Engine::new(telex_options());
    let _ = drive(&mut engine, Input::Text("a"));
    let _ = drive(&mut engine, Input::Text("s"));
    let bs = "b".repeat(255);
    for index in 0..255 {
        feed_b(&mut engine, &bs, index, index as u64 + 2);
    }
    // Escaping the acute would append glyph 257: the previous render resolves.
    let transition = drive(&mut engine, Input::Text("s"));
    let expected_render = format!("\u{e1}{bs}");
    assert_eq!(
        transition.committed.as_deref(),
        Some(expected_render.as_str())
    );
    assert_eq!(transition.decision, Decision::PassThrough);
    assert_eq!(transition.composition, "");
    assert_eq!(engine.snapshot().raw, "");
    assert_eq!(engine.snapshot().composition, "");
}

#[test]
fn unsupported_clusters_pass_through_without_capacity() {
    // Unsupported EGCs never enter raw or the displayed composition, so a
    // stream longer than both caps still passes each event exactly once.
    let mut engine = Engine::new(telex_options());
    for index in 0..300u64 {
        let transition = drive(&mut engine, Input::Text("\u{1f600}"));
        assert_eq!(transition.composition, "");
        assert_eq!(transition.committed, None);
        assert_eq!(transition.decision, Decision::PassThrough);
        assert_eq!(transition.revision, index + 1);
    }
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.raw, "");
    assert_eq!(snapshot.revision, 300);
    let next = drive(&mut engine, Input::Text("a"));
    assert_eq!(next.composition, "a");
}

#[test]
fn boundary_forwarded_at_most_once_per_event() {
    // Consecutive boundaries: the first resolves and forwards; the second has
    // no commit and still forwards exactly once. No duplicate commit appears.
    run(
        telex_options(),
        &[
            Input::Text("a"),
            Input::Boundary,
            Input::Boundary,
            Input::Boundary,
        ],
        &[
            kept("a", "a"),
            passed_commit("", "", "a"),
            passed("", ""),
            passed("", ""),
        ],
    );
    // Undo after a rollover has no checkpoint and passes on an empty buffer.
    let mut engine = Engine::new(telex_options());
    let _ = drive(&mut engine, Input::Text("a"));
    let rolled = drive(&mut engine, Input::Boundary);
    assert_eq!(rolled.committed.as_deref(), Some("a"));
    let undo = drive(&mut engine, Input::Undo);
    assert_eq!(undo.committed, None);
    assert_eq!(undo.decision, Decision::PassThrough);
}

// ---------------------------------------------------------------------------
// Horn pair, removal and VNI counterparts (INPUT_METHODS "Targets").
// ---------------------------------------------------------------------------

#[test]
fn horn_pair_precedence_and_extension_match_telex_and_vni() {
    // `uow` and `uo7` act on the structural pair; `uwow`/`u7o7` extend the
    // earlier single horn into the same pair rather than escaping.
    for (options, keys) in [
        (telex_options(), vec!["t", "r", "u", "o", "w"]),
        (vni_options(), vec!["t", "r", "u", "o", "7"]),
    ] {
        let inputs: Vec<Input<'_>> = keys.iter().map(|key| Input::Text(key)).collect();
        let mut engine = Engine::new(options);
        for (revision, input) in inputs.iter().enumerate() {
            let transition = drive(&mut engine, *input);
            assert_eq!(transition.previous_revision, revision as u64);
            if revision + 1 == inputs.len() {
                assert_eq!(transition.composition, "tr\u{1b0}\u{1a1}", "pair result");
                assert_eq!(engine.snapshot().raw, keys.concat(), "exact raw");
            }
        }
    }
    for (options, keys) in [
        (telex_options(), vec!["t", "r", "u", "w", "o", "w"]),
        (vni_options(), vec!["t", "r", "u", "7", "o", "7"]),
    ] {
        let inputs: Vec<Input<'_>> = keys.iter().map(|key| Input::Text(key)).collect();
        let mut engine = Engine::new(options);
        let mut composition = String::new();
        for input in &inputs {
            composition = drive(&mut engine, *input).composition;
        }
        assert_eq!(composition, "tr\u{1b0}\u{1a1}", "extended single horn");
    }
}

#[test]
fn joint_horn_undo_restores_surviving_single_horn() {
    // `uwow` → `ươ`; Undo removes the pair trigger and restores the earlier
    // single horn with the later literal `o` intact.
    run(
        telex_options(),
        &[
            Input::Text("u"),
            Input::Text("w"),
            Input::Text("o"),
            Input::Text("w"),
            Input::Undo,
        ],
        &[
            kept("u", "u"),
            kept("\u{1b0}", "uw"),
            kept("\u{1b0}o", "uwo"),
            kept("\u{1b0}\u{1a1}", "uwow"),
            kept("\u{1b0}o", "uwo"),
        ],
    );
}

#[test]
fn removing_one_pair_partner_keeps_the_surviving_horn() {
    // Backspace deletes the final displayed glyph (`ơ`); the surviving `ư`
    // keeps its horn and the earlier shared raw trigger.
    run(
        telex_options(),
        &[
            Input::Text("u"),
            Input::Text("o"),
            Input::Text("w"),
            Input::Backspace,
            Input::Text("w"),
        ],
        &[
            kept("u", "u"),
            kept("uo", "uo"),
            kept("\u{1b0}\u{1a1}", "uow"),
            kept("\u{1b0}", "uw"),
            // The earlier single-horn action is still live for `ư`; a further
            // `w` would repeat it, so the trigger stays literal and locks.
            kept("\u{1b0}w", "uww"),
        ],
    );
}

#[test]
fn vni_compound_tone_and_removal_counterparts() {
    // `tie6ng1` and `d9a8ng5` share the Telex targets through VNI digits.
    run(
        vni_options(),
        &[
            Input::Text("t"),
            Input::Text("i"),
            Input::Text("e"),
            Input::Text("6"),
            Input::Text("n"),
            Input::Text("g"),
            Input::Text("1"),
        ],
        &[
            kept("t", "t"),
            kept("ti", "ti"),
            kept("tie", "tie"),
            kept("ti\u{ea}", "tie6"),
            kept("ti\u{ea}n", "tie6n"),
            kept("ti\u{ea}ng", "tie6ng"),
            kept("ti\u{1ebf}ng", "tie6ng1"),
        ],
    );
    run(
        vni_options(),
        &[
            Input::Text("d"),
            Input::Text("9"),
            Input::Text("a"),
            Input::Text("8"),
            Input::Text("n"),
            Input::Text("g"),
            Input::Text("5"),
        ],
        &[
            kept("d", "d"),
            kept("\u{111}", "d9"),
            kept("\u{111}a", "d9a"),
            kept("\u{111}\u{103}", "d9a8"),
            kept("\u{111}\u{103}n", "d9a8n"),
            kept("\u{111}\u{103}ng", "d9a8ng"),
            kept("\u{111}\u{1eb7}ng", "d9a8ng5"),
        ],
    );
    // VNI `0` removes marks like Telex `z`, and leaves the token decodable.
    run(
        vni_options(),
        &[
            Input::Text("a"),
            Input::Text("1"),
            Input::Text("0"),
            Input::Text("2"),
        ],
        &[
            kept("a", "a"),
            kept("\u{e1}", "a1"),
            kept("a", "a10"),
            kept("\u{e0}", "a102"),
        ],
    );
}

#[test]
fn vni_escape_and_literal_fallback() {
    // `a11`: repeating the acute escapes to literal `a1` and locks.
    run(
        vni_options(),
        &[Input::Text("a"), Input::Text("1"), Input::Text("1")],
        &[kept("a", "a"), kept("\u{e1}", "a1"), kept("a1", "a11")],
    );
    // `u7o7`: first `7` horns `u`, second extends to the pair, no escape.
    run(
        vni_options(),
        &[
            Input::Text("u"),
            Input::Text("7"),
            Input::Text("o"),
            Input::Text("7"),
        ],
        &[
            kept("u", "u"),
            kept("\u{1b0}", "u7"),
            kept("\u{1b0}o", "u7o"),
            kept("\u{1b0}\u{1a1}", "u7o7"),
        ],
    );
    // `qu7` has no eligible horn target in the reserved glide: literal.
    run(
        vni_options(),
        &[Input::Text("q"), Input::Text("u"), Input::Text("7")],
        &[kept("q", "q"), kept("qu", "qu"), kept("qu7", "qu7")],
    );
}

#[test]
fn tie6ng1_and_telex_agree_but_case_is_per_glyph() {
    // Mixed-case VNI keeps per-glyph case: `Tie6ng1` → `Tiếng`.
    run(
        vni_options(),
        &[
            Input::Text("T"),
            Input::Text("i"),
            Input::Text("e"),
            Input::Text("6"),
            Input::Text("n"),
            Input::Text("g"),
            Input::Text("1"),
        ],
        &[
            kept("T", "T"),
            kept("Ti", "Ti"),
            kept("Tie", "Tie"),
            kept("Ti\u{ea}", "Tie6"),
            kept("Ti\u{ea}n", "Tie6n"),
            kept("Ti\u{ea}ng", "Tie6ng"),
            kept("Ti\u{1ebf}ng", "Tie6ng1"),
        ],
    );
}
