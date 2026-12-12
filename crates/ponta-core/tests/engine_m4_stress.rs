//! M4 dev-only continuous stress campaign for `ponta-core`.
//!
//! Synthetic logical events only. No real keys, application text, surrounding
//! text or user content is read, stored or printed; every literal below is an
//! authored fixture. No platform code and no production change.
//!
//! Two concerns stay separate:
//!
//! * **Fixed expectations**: literal contract values and authored scripted
//!   traces with exact per-event composition, raw and commit.
//! * **Invariants**: revision is exactly +1, a commit is never `Some("")`,
//!   consumed `Text` never commits, a nonempty render is projected from
//!   retained raw, and neither retained raw nor displayed EGCs exceed the
//!   public limits.
//!
//! The campaign is one continuous stream of 100,000 logical events,
//! interleaved round-robin over four independent engines (25,000 each). Each
//! engine keeps its own method/validation/tone profile. The stream is
//! generated streaming (no 100k buffer) and replayed simultaneously into a
//! second set of four engines; every transition and snapshot is compared.
//!
//! The expected *journal* is a per-event contract ledger (`ledger`), not a
//! second transformation engine. It predicts disposition and exact commit
//! from the observable pre-state using rules the engine contract states
//! unconditionally. Commit text for a resolution uses the public orthography
//! analyzer for strict fallback, exactly as the contract's validation rule
//! states; it never inspects engine internals. That makes the ledger a
//! cross-component property (engine core vs. public `analyze`), **not an
//! independent orthography oracle**: if the analyzer's spelling tables were
//! wrong the ledger would agree with the engine. Independently authored
//! scripts at the end of this file pin strict-valid and strict-fallback
//! commits as literals. Every campaign step is ledger checked; no entry is
//! skipped or marked unknown.
//!
//! Scripted blocks inside the campaign force both caps repeatedly: a display
//! block appends 256 literal `b` glyphs and a raw block appends 1,023
//! alternating tone commands to one vowel. The ledger checks the over-cap
//! trigger is passed exactly once and commits the prior composition.
//!
//! Reproduce (locked, offline):
//!
//! ```text
//! cargo test -p ponta-core --locked --offline --test engine_m4_stress
//! cargo test -p ponta-core --release --locked --offline --test engine_m4_stress
//! ```
//!
//! Peak process RSS can be measured externally against the standalone prebuilt
//! test binary, for example:
//!
//! ```text
//! cargo test -p ponta-core --release --locked --offline --test engine_m4_stress --no-run
//! /usr/bin/time -v <the reported target/release/deps/engine_m4_stress-*> \
//!     --exact campaign_100k_interleaved --nocapture
//! ```
//!
//! On Linux the standalone campaign also reports `/proc/self/status` VmRSS at
//! quarter boundaries, when available. These samples include the test, its
//! reference engines, and allocator overhead. They do not measure live heap
//! allocations. No performance budget is claimed.

#![forbid(unsafe_code)]

use std::collections::VecDeque;

use ponta_core::orthography::{SyllableStatus, TonePolicy, ValidationPolicy, analyze};
use ponta_core::{
    CoreError, Decision, Engine, Event, InputMethod, Mode, Options, Snapshot, Transition,
};
use unicode_segmentation::UnicodeSegmentation;

/// Campaign seed for this file (deliberately distinct from M3's `...4d33`).
const SEED: u64 = 0x506f_6e74_6149_4d34;

const ENGINES: usize = 4;
const EVENTS_PER_ENGINE: usize = 25_000;
const TOTAL_EVENTS: usize = ENGINES * EVENTS_PER_ENGINE;

const DISPLAY_LIMIT: usize = 256;
const RAW_LIMIT: usize = 1_024;

// Invariants may not silently follow an implementation change.
const _: () = assert!(TOTAL_EVENTS >= 100_000);
const _: () = assert!(ENGINES >= 2);

// ---------------------------------------------------------------------------
// Deterministic PRNG (SplitMix64), no crate, no clock, no entropy source.
// ---------------------------------------------------------------------------

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}

// ---------------------------------------------------------------------------
// Synthetic vocabulary, profiles and options.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    Text(&'static str),
    Backspace,
    Undo,
    RestoreRaw,
    Commit,
    Cancel,
    Boundary,
    Mode(Mode),
    Options(Options),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// A key that decodes to no command in either method (literal append).
    Literal,
    /// Any other generated key.
    Normal,
}

impl Input {
    fn event(self) -> Event<'static> {
        match self {
            Self::Text(value) => Event::Text(value),
            Self::Backspace => Event::Backspace,
            Self::Undo => Event::Undo,
            Self::RestoreRaw => Event::RestoreRaw,
            Self::Commit => Event::Commit,
            Self::Cancel => Event::Cancel,
            Self::Boundary => Event::Boundary,
            Self::Mode(mode) => Event::SetMode(mode),
            Self::Options(options) => Event::SetOptions(options),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Profile {
    method: InputMethod,
    validation: ValidationPolicy,
    tone_policy: TonePolicy,
}

const PROFILES: [Profile; ENGINES] = [
    Profile {
        method: InputMethod::Telex,
        validation: ValidationPolicy::FreeMarking,
        tone_policy: TonePolicy::A,
    },
    Profile {
        method: InputMethod::Vni,
        validation: ValidationPolicy::FreeMarking,
        tone_policy: TonePolicy::B,
    },
    Profile {
        method: InputMethod::Telex,
        validation: ValidationPolicy::StrictStructure,
        tone_policy: TonePolicy::A,
    },
    Profile {
        method: InputMethod::Vni,
        validation: ValidationPolicy::StrictStructure,
        tone_policy: TonePolicy::B,
    },
];

fn options(profile: Profile) -> Options {
    Options {
        input_method: profile.method,
        tone_policy: profile.tone_policy,
        validation: profile.validation,
        ..Options::default()
    }
}

/// A settings payload for an arbitrary profile at the default mode/policy.
fn options_payload(profile: Profile, validation: ValidationPolicy) -> Options {
    Options {
        validation,
        ..options(profile)
    }
}

/// Weighted synthetic stream; letters and command keys dominate so a campaign
/// mostly composes and rewrites rather than resetting.
const STREAM_KEYS: &[(&str, usize)] = &[
    ("a", 3),
    ("e", 1),
    ("i", 1),
    ("o", 2),
    ("u", 2),
    ("y", 1),
    ("n", 1),
    ("g", 1),
    ("h", 1),
    ("b", 1),
    ("s", 2),
    ("f", 2),
    ("r", 1),
    ("x", 1),
    ("j", 1),
    ("w", 1),
    ("d", 1),
    ("1", 1),
    ("2", 1),
    ("3", 1),
    ("4", 1),
    ("5", 1),
    ("6", 1),
    ("7", 1),
    ("8", 1),
    ("0", 1),
    ("9", 1),
    (" ", 1),
    ("\r\n", 1),
    ("\u{1f600}", 1),
];

const CONTROLS: [Input; 8] = [
    Input::Backspace,
    Input::Backspace,
    Input::Undo,
    Input::Undo,
    Input::RestoreRaw,
    Input::Commit,
    Input::Cancel,
    Input::Boundary,
];

fn settings(profile: Profile, rng: &mut SplitMix64) -> Input {
    match rng.below(4) {
        0 => Input::Mode(Mode::English),
        1 => Input::Mode(Mode::Vietnamese),
        2 => Input::Options(options_payload(profile, ValidationPolicy::StrictStructure)),
        _ => Input::Options(options_payload(profile, ValidationPolicy::FreeMarking)),
    }
}

fn is_literal_key(value: &str) -> bool {
    matches!(value, "b" | "n" | "g" | "h" | " " | "\r\n" | "\u{1f600}")
}

fn is_admitted(value: &str) -> bool {
    matches!(value.as_bytes(), [only] if only.is_ascii_alphanumeric())
}

/// Streaming per-engine generator: mostly random events, with recurring
/// scripted cap blocks so both limits are crossed more than once.
struct Generator {
    rng: SplitMix64,
    profile: Profile,
    until_block: usize,
    next_block_display: bool,
    block: VecDeque<(Input, Phase)>,
}

impl Generator {
    fn new(profile: Profile, seed: u64) -> Self {
        let mut rng = SplitMix64(seed);
        let until_block = 1_500 + rng.below(1_500);
        Self {
            rng,
            profile,
            until_block,
            next_block_display: true,
            block: VecDeque::new(),
        }
    }

    fn next(&mut self) -> (Input, Phase) {
        if let Some(event) = self.block.pop_front() {
            return event;
        }
        if self.until_block == 0 {
            self.until_block = 1_500 + self.rng.below(1_500);
            self.push_cap_block();
            return self.block.pop_front().expect("cap block is nonempty");
        }
        self.until_block -= 1;
        let total: usize = STREAM_KEYS.iter().map(|(_, weight)| weight).sum();
        let mut pick = self.rng.below(total);
        let mut chosen = STREAM_KEYS.last().expect("nonempty alphabet").0;
        for (key, weight) in STREAM_KEYS {
            if pick < *weight {
                chosen = key;
                break;
            }
            pick -= weight;
        }
        if self.rng.below(6) == 0 {
            let control = CONTROLS[self.rng.below(CONTROLS.len())];
            return (control, Phase::Normal);
        }
        if self.rng.below(10) == 0 {
            return (settings(self.profile, &mut self.rng), Phase::Normal);
        }
        let phase = if is_literal_key(chosen) {
            Phase::Literal
        } else {
            Phase::Normal
        };
        (Input::Text(chosen), phase)
    }

    /// `Cancel`, reset to the profile's Vietnamese context, then a cap block.
    fn push_cap_block(&mut self) {
        self.block.push_back((Input::Cancel, Phase::Normal));
        // A random stream may have left English mode; the modes/options events
        // are consumed and the ledger predicts any commit they cause.
        self.block
            .push_back((Input::Mode(Mode::Vietnamese), Phase::Normal));
        self.block.push_back((
            Input::Options(options_payload(self.profile, self.profile.validation)),
            Phase::Normal,
        ));
        if self.next_block_display {
            for _ in 0..DISPLAY_LIMIT {
                self.block.push_back((Input::Text("b"), Phase::Literal));
            }
            self.block.push_back((Input::Text("b"), Phase::Literal));
            self.block.push_back((Input::Text("b"), Phase::Literal));
            self.block.push_back((Input::Cancel, Phase::Normal));
        } else {
            self.block.push_back((Input::Text("a"), Phase::Normal));
            let commands = match self.profile.method {
                InputMethod::Telex => ["s", "f"],
                InputMethod::Vni => ["1", "2"],
            };
            for step in 0..(RAW_LIMIT - 1) {
                self.block
                    .push_back((Input::Text(commands[step % 2]), Phase::Normal));
            }
            // Raw is now exactly at the cap; this trigger is rejected.
            self.block
                .push_back((Input::Text(commands[1]), Phase::Normal));
            self.block.push_back((Input::Cancel, Phase::Normal));
        }
        self.next_block_display = !self.next_block_display;
    }
}

// ---------------------------------------------------------------------------
// Per-event contract ledger: exact disposition and exact commit text.
// ---------------------------------------------------------------------------

fn egcs(value: &str) -> usize {
    value.graphemes(true).count()
}

/// Resolution under the contract: strict structure commits exact raw unless
/// the rendered unit is complete valid; free marking commits the render.
fn resolved(before: &Snapshot, strict: bool) -> String {
    if strict && analyze(&before.composition).status() != SyllableStatus::CompleteValid {
        before.raw.clone()
    } else {
        before.composition.clone()
    }
}

fn nonempty_commit(before: &Snapshot, strict: bool) -> Option<String> {
    (!before.composition.is_empty()).then(|| resolved(before, strict))
}

/// Exact expected `(decision, committed)` for one event, derived from the
/// observable pre-state. Panics if a campaign event reaches a state the
/// ledger cannot predict, so no entry is silently skipped.
fn ledger(
    before: &Snapshot,
    input: Input,
    phase: Phase,
    step: usize,
) -> (Decision, Option<String>) {
    let strict = before.options.validation == ValidationPolicy::StrictStructure;
    match input {
        Input::Cancel => (Decision::Consumed, None),
        Input::Commit => (Decision::Consumed, nonempty_commit(before, strict)),
        Input::RestoreRaw => (
            Decision::Consumed,
            (!before.raw.is_empty()).then(|| before.raw.clone()),
        ),
        Input::Boundary => (Decision::PassThrough, nonempty_commit(before, strict)),
        Input::Mode(mode) => {
            let changed = mode != before.options.mode;
            (
                Decision::Consumed,
                changed.then(|| nonempty_commit(before, strict)).flatten(),
            )
        }
        Input::Options(next) => {
            let changed = next != before.options;
            (
                Decision::Consumed,
                changed.then(|| nonempty_commit(before, strict)).flatten(),
            )
        }
        Input::Backspace | Input::Undo => (
            if before.composition.is_empty() {
                Decision::PassThrough
            } else {
                Decision::Consumed
            },
            None,
        ),
        Input::Text(value) => {
            if before.options.mode == Mode::English || !is_admitted(value) {
                return (Decision::PassThrough, nonempty_commit(before, strict));
            }
            // A raw-cap trigger is rejected before command decoding.
            if egcs(&before.raw) == RAW_LIMIT {
                return (Decision::PassThrough, nonempty_commit(before, strict));
            }
            // A display-cap trigger is rejected only for a literal append.
            if egcs(&before.composition) == DISPLAY_LIMIT {
                assert_eq!(
                    phase,
                    Phase::Literal,
                    "step {step}: command key reached the display cap unpredicted"
                );
                return (Decision::PassThrough, nonempty_commit(before, strict));
            }
            (Decision::Consumed, None)
        }
    }
}

// ---------------------------------------------------------------------------
// Campaign run: invariants, ledger, counts, duplicate replay.
// ---------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
struct Counts {
    events: usize,
    consumed: usize,
    passed: usize,
    commits: usize,
    passed_commits: usize,
    ledger_commits: usize,
    display_rollovers: usize,
    raw_rollovers: usize,
    max_display: usize,
    max_raw: usize,
}

fn check_step(
    step: usize,
    before: &Snapshot,
    transition: &Transition,
    after: &Snapshot,
    input: Input,
) {
    assert_eq!(
        transition.previous_revision, before.revision,
        "step {step}: prior revision"
    );
    assert_eq!(
        transition.revision,
        before.revision + 1,
        "step {step}: one revision"
    );
    assert_eq!(
        transition.previous_composition, before.composition,
        "step {step}: prior render"
    );
    assert_eq!(
        after.revision, transition.revision,
        "step {step}: snapshot revision"
    );
    assert_eq!(
        after.composition, transition.composition,
        "step {step}: snapshot render"
    );
    assert_ne!(
        transition.committed.as_deref(),
        Some(""),
        "step {step}: empty commit"
    );
    if matches!(input, Input::Text(_)) && transition.decision == Decision::Consumed {
        assert!(
            transition.committed.is_none(),
            "step {step}: consumed Text commits"
        );
    }
    assert!(
        egcs(&transition.composition) <= DISPLAY_LIMIT,
        "step {step}: display cap"
    );
    assert!(egcs(&after.raw) <= RAW_LIMIT, "step {step}: raw cap");
}

struct Campaign {
    engines: [Engine; ENGINES],
    duplicates: [Engine; ENGINES],
    counts: [Counts; ENGINES],
}

fn observe(campaign: &mut Campaign, engine_index: usize, step: usize, input: Input, phase: Phase) {
    let Campaign {
        engines,
        duplicates,
        counts,
    } = campaign;
    let engine = &mut engines[engine_index];
    let duplicate = &mut duplicates[engine_index];
    let before = engine.snapshot();
    let duplicate_before = duplicate.snapshot();
    assert_eq!(
        before, duplicate_before,
        "step {step}: duplicate prior state"
    );

    let transition = engine
        .handle(input.event())
        .unwrap_or_else(|error| panic!("step {step}: unexpected typed error {error:?}"));
    let mirror = duplicate
        .handle(input.event())
        .expect("duplicate engine accepts the same event");
    let after = engine.snapshot();

    check_step(step, &before, &transition, &after, input);
    assert_eq!(
        mirror.previous_revision, transition.previous_revision,
        "step {step}"
    );
    assert_eq!(mirror.revision, transition.revision, "step {step}");
    assert_eq!(
        mirror.previous_composition, transition.previous_composition,
        "step {step}"
    );
    assert_eq!(mirror.composition, transition.composition, "step {step}");
    assert_eq!(mirror.committed, transition.committed, "step {step}");
    assert_eq!(mirror.decision, transition.decision, "step {step}");
    assert_eq!(duplicate.snapshot(), after, "step {step}: duplicate result");

    let (expected_decision, expected_commit) = ledger(&before, input, phase, step);
    assert_eq!(
        transition.decision, expected_decision,
        "step {step}: ledger decision"
    );
    assert_eq!(
        transition.committed, expected_commit,
        "step {step}: ledger commit"
    );
    // Raw projection per step: a consumed `Text` appends exactly its spelling;
    // a passed `Text` resolves and leaves no retained raw. This is the exact
    // projection property, not just a length bound.
    if let Input::Text(value) = input {
        let expected_raw = match transition.decision {
            Decision::Consumed => format!("{}{}", before.raw, value),
            Decision::PassThrough => String::new(),
        };
        assert_eq!(after.raw, expected_raw, "step {step}: raw projection");
    }

    let expected_options = match input {
        Input::Mode(mode) => Options {
            mode,
            ..before.options
        },
        Input::Options(options) => options,
        _ => before.options,
    };
    assert_eq!(after.options, expected_options, "step {step}: options");
    let resolved = match input {
        Input::Cancel | Input::Commit | Input::RestoreRaw | Input::Boundary => true,
        Input::Text(_) => expected_decision == Decision::PassThrough,
        Input::Mode(_) | Input::Options(_) => expected_options != before.options,
        Input::Undo | Input::Backspace => false,
    };
    if resolved {
        assert_state(&after, "", "", "after resolution");
    }

    let counts = &mut counts[engine_index];
    counts.events += 1;
    match transition.decision {
        Decision::Consumed => counts.consumed += 1,
        Decision::PassThrough => counts.passed += 1,
    }
    if transition.committed.is_some() {
        counts.commits += 1;
        counts.passed_commits += usize::from(transition.decision == Decision::PassThrough);
    }
    if expected_commit.is_some() {
        counts.ledger_commits += 1;
    }
    if egcs(&before.composition) == DISPLAY_LIMIT
        && transition.decision == Decision::PassThrough
        && transition.committed.is_some()
    {
        counts.display_rollovers += 1;
    }
    if egcs(&before.raw) == RAW_LIMIT
        && transition.decision == Decision::PassThrough
        && transition.committed.is_some()
    {
        counts.raw_rollovers += 1;
    }
    counts.max_display = counts.max_display.max(egcs(&transition.composition));
    counts.max_raw = counts.max_raw.max(egcs(&after.raw));
}

fn report_rss(events: usize) {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status")
        && let Some(rss) = status.lines().find_map(|line| line.strip_prefix("VmRSS:"))
    {
        println!(
            "campaign after {events} logical events: VmRSS {}",
            rss.trim()
        );
    }
}

#[test]
fn campaign_100k_interleaved() {
    let mut campaign = Campaign {
        engines: std::array::from_fn(|index| Engine::new(options(PROFILES[index]))),
        duplicates: std::array::from_fn(|index| Engine::new(options(PROFILES[index]))),
        counts: [Counts::default(); ENGINES],
    };
    let mut generators: [Generator; ENGINES] = std::array::from_fn(|index| {
        Generator::new(
            PROFILES[index],
            SEED ^ (index as u64).wrapping_mul(0x9E37_79B9),
        )
    });
    let mut mirrors: [Generator; ENGINES] = std::array::from_fn(|index| {
        Generator::new(
            PROFILES[index],
            SEED ^ (index as u64).wrapping_mul(0x9E37_79B9),
        )
    });

    report_rss(0);
    for step in 0..TOTAL_EVENTS {
        let engine_index = step % ENGINES;
        let (input, phase) = generators[engine_index].next();
        let (mirror_input, mirror_phase) = mirrors[engine_index].next();
        assert_eq!(input, mirror_input, "step {step}: generator determinism");
        assert_eq!(phase, mirror_phase, "step {step}: generator determinism");
        let inactive = std::array::from_fn::<_, ENGINES, _>(|index| {
            (index != engine_index).then(|| campaign.engines[index].snapshot())
        });
        observe(&mut campaign, engine_index, step, input, phase);
        for (index, before) in inactive.iter().enumerate() {
            if let Some(before) = before {
                assert_eq!(
                    &campaign.engines[index].snapshot(),
                    before,
                    "step {step}: engine {index} changed without an event"
                );
            }
        }
        if (step + 1).is_multiple_of(TOTAL_EVENTS / 4) {
            report_rss(step + 1);
        }
    }

    for (index, count) in campaign.counts.iter().enumerate() {
        assert_eq!(count.events, EVENTS_PER_ENGINE, "engine {index}: events");
        assert_eq!(count.consumed + count.passed, count.events);
        assert!(count.consumed > 0, "engine {index}: no consumed events");
        assert!(count.passed > 0, "engine {index}: no pass-through events");
        assert!(count.commits > 0, "engine {index}: no commits");
        assert!(
            count.passed_commits > 0,
            "engine {index}: no commit-before-pass"
        );
        assert!(
            count.ledger_commits > 0,
            "engine {index}: ledger never committed"
        );
        assert!(
            count.display_rollovers > 0,
            "engine {index}: display cap not crossed"
        );
        assert!(
            count.raw_rollovers > 0,
            "engine {index}: raw cap not crossed"
        );
        assert!(
            count.max_display > DISPLAY_LIMIT - 2,
            "engine {index}: display cap unreached"
        );
        assert!(count.max_raw <= RAW_LIMIT, "engine {index}: raw invariant");
        println!(
            "engine {index} ({:?}/{:?}/{:?}): {} events, {} consumed, {} passed, \
             {} commits ({} commit-before-pass), {} ledger commits, \
             display rollovers {}, raw rollovers {}, max display {}, max raw {}",
            PROFILES[index].method,
            PROFILES[index].validation,
            PROFILES[index].tone_policy,
            count.events,
            count.consumed,
            count.passed,
            count.commits,
            count.passed_commits,
            count.ledger_commits,
            count.display_rollovers,
            count.raw_rollovers,
            count.max_display,
            count.max_raw
        );
    }
    let total: usize = campaign.counts.iter().map(|count| count.events).sum();
    assert_eq!(total, TOTAL_EVENTS, "campaign total");
    println!("campaign total: {total} logical events across {ENGINES} engines");
}

// ---------------------------------------------------------------------------
// Short exact scripts (authored per-event expectations).
// ---------------------------------------------------------------------------

fn telex_free() -> Options {
    engine_for_free(InputMethod::Telex)
}

fn engine_for_free(method: InputMethod) -> Options {
    options(Profile {
        method,
        validation: ValidationPolicy::FreeMarking,
        tone_policy: TonePolicy::A,
    })
}

fn run_script(initial: Options, inputs: &[Input]) -> (Vec<Transition>, Snapshot) {
    let mut engine = Engine::new(initial);
    let mut transitions = Vec::with_capacity(inputs.len());
    for (step, input) in inputs.iter().enumerate() {
        let before = engine.snapshot();
        let transition = engine
            .handle(input.event())
            .unwrap_or_else(|error| panic!("script step {step}: {error:?}"));
        let after = engine.snapshot();
        check_step(step, &before, &transition, &after, *input);
        transitions.push(transition);
    }
    (transitions, engine.snapshot())
}

fn assert_state(snapshot: &Snapshot, composition: &str, raw: &str, context: &str) {
    assert_eq!(snapshot.composition, composition, "{context}: composition");
    assert_eq!(snapshot.raw, raw, "{context}: raw");
}

#[test]
fn scripted_telex_vni_progress_and_delivery_order() {
    let (transitions, snapshot) = run_script(
        telex_free(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text(" "),
            Input::Text("x"),
            Input::Commit,
        ],
    );
    assert_eq!(transitions[0].composition, "a");
    let expected = [
        ("a", None, Decision::Consumed),
        ("\u{e1}", None, Decision::Consumed),
        ("", Some("\u{e1}"), Decision::PassThrough),
        ("x", None, Decision::Consumed),
        ("", Some("x"), Decision::Consumed),
    ];
    for (step, (render, commit, decision)) in expected.iter().enumerate() {
        let transition = &transitions[step];
        assert_eq!(&transition.composition, render, "step {step}");
        assert_eq!(transition.committed.as_deref(), *commit, "step {step}");
        assert_eq!(transition.decision, *decision, "step {step}");
    }
    assert_state(&snapshot, "", "", "after commit");

    let mut engine = Engine::new(telex_free());
    engine.handle(Event::Text("a")).unwrap();
    engine.handle(Event::Text("s")).unwrap();
    assert_state(&engine.snapshot(), "\u{e1}", "as", "telex raw");
    engine.handle(Event::Cancel).unwrap();

    let vni = options(Profile {
        method: InputMethod::Vni,
        validation: ValidationPolicy::FreeMarking,
        tone_policy: TonePolicy::A,
    });
    let (transitions, _) = run_script(vni, &[Input::Text("a"), Input::Text("1"), Input::Commit]);
    assert_eq!(transitions[1].composition, "\u{e1}");
    assert_eq!(transitions[2].committed.as_deref(), Some("\u{e1}"));
    assert_eq!(transitions[2].decision, Decision::Consumed);
}

#[test]
fn scripted_undo_backspace_and_restore_raw() {
    let (transitions, snapshot) = run_script(
        telex_free(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("n"),
            Input::Undo,
            Input::RestoreRaw,
            Input::Text("f"),
        ],
    );
    assert_eq!(transitions[2].composition, "\u{e1}n");
    assert_eq!(transitions[3].composition, "an");
    assert_eq!(transitions[3].decision, Decision::Consumed);
    assert_eq!(transitions[3].committed, None);
    assert_eq!(transitions[4].committed.as_deref(), Some("an"));
    assert_eq!(transitions[4].decision, Decision::Consumed);
    assert_state(&snapshot, "f", "f", "fresh after RestoreRaw");

    let (transitions, snapshot) = run_script(
        telex_free(),
        &[Input::Text("a"), Input::Text("s"), Input::Backspace],
    );
    assert_eq!(transitions[2].decision, Decision::Consumed);
    assert_state(&snapshot, "", "", "backspace clears one glyph");
}

#[test]
fn scripted_raw_unicode_classification_and_bytes() {
    // Explicit classification: admitted single recognized glyphs retain raw
    // bytes; unsupported clusters are forwarded and retain nothing.
    let cases = [
        ("a\u{301}", true, "\u{e1}"),
        ("\u{e1}", true, "\u{e1}"),
        ("\u{111}", true, "\u{111}"),
        ("e\u{302}\u{301}", true, "\u{1ebf}"),
        ("\u{1ec7}", true, "\u{1ec7}"),
        ("\u{1f600}", false, ""),
        ("\r\n", false, ""),
        (" ", false, ""),
    ];
    for (supplied, admitted, render) in cases {
        let mut engine = Engine::new(telex_free());
        let transition = engine.handle(Event::Text(supplied)).unwrap();
        let expected_decision = if admitted {
            Decision::Consumed
        } else {
            Decision::PassThrough
        };
        assert_eq!(transition.decision, expected_decision, "{supplied:?}");
        let expected_raw = if admitted { supplied } else { "" };
        assert_eq!(
            engine.snapshot().raw,
            expected_raw,
            "{supplied:?}: raw bytes"
        );
        assert_eq!(
            engine.snapshot().composition,
            render,
            "{supplied:?}: render"
        );
        let restored = engine.handle(Event::RestoreRaw).unwrap();
        let expected_commit = (!expected_raw.is_empty()).then_some(expected_raw);
        assert_eq!(
            restored.committed.as_deref(),
            expected_commit,
            "{supplied:?}"
        );
    }
}

#[test]
fn scripted_mode_and_options_resolution() {
    let english = Input::Mode(Mode::English);
    let (transitions, snapshot) = run_script(
        telex_free(),
        &[
            Input::Text("a"),
            Input::Text("s"),
            english,
            Input::Text("a"),
            Input::Mode(Mode::Vietnamese),
        ],
    );
    assert_eq!(transitions[2].committed.as_deref(), Some("\u{e1}"));
    assert_eq!(transitions[2].decision, Decision::Consumed);
    assert_eq!(snapshot.options.mode, Mode::Vietnamese);
    assert_eq!(transitions[3].decision, Decision::PassThrough);
    assert_eq!(transitions[3].committed, None);
    assert_eq!(transitions[4].committed, None);

    let telex_strict = options(Profile {
        method: InputMethod::Telex,
        validation: ValidationPolicy::StrictStructure,
        tone_policy: TonePolicy::A,
    });
    let (transitions, snapshot) = run_script(
        telex_free(),
        &[
            Input::Text("D"),
            Input::Text("D"),
            Input::Options(telex_strict),
            Input::Text("a"),
            Input::Text("s"),
            Input::Text("q"),
            Input::Commit,
        ],
    );
    assert_eq!(transitions[1].composition, "\u{110}");
    assert_eq!(transitions[2].committed.as_deref(), Some("\u{110}"));
    assert_eq!(transitions[2].decision, Decision::Consumed);
    assert_eq!(transitions[6].committed.as_deref(), Some("asq"));
    assert_state(&snapshot, "", "", "strict invalid commit");
}

#[test]
fn scripted_strict_valid_commit_and_strict_fallback_are_literal() {
    // Independently authored: no `analyze()` call here. These literals pin
    // the contract's validation rule and would fail even if the ledger and
    // the public analyzer were wrong in the same way.
    let telex_strict = options(Profile {
        method: InputMethod::Telex,
        validation: ValidationPolicy::StrictStructure,
        tone_policy: TonePolicy::A,
    });
    // Complete valid syllable: `tieesng` renders `tiếng`; commit is the render.
    let mut engine = Engine::new(telex_strict);
    for key in ["t", "i", "e", "e", "s", "n", "g"] {
        engine.handle(Event::Text(key)).unwrap();
    }
    assert_state(
        &engine.snapshot(),
        "ti\u{1ebf}ng",
        "tieesng",
        "strict valid render",
    );
    let valid = engine.handle(Event::Commit).unwrap();
    assert_eq!(valid.committed.as_deref(), Some("ti\u{1ebf}ng"));
    assert_eq!(valid.decision, Decision::Consumed);

    // Same keys in a trailing-consonant-invalid unit: strict commits exact raw.
    let mut engine = Engine::new(telex_strict);
    for key in ["t", "i", "e", "e", "s", "n", "g", "q"] {
        engine.handle(Event::Text(key)).unwrap();
    }
    assert_state(
        &engine.snapshot(),
        "ti\u{1ebf}ngq",
        "tieesngq",
        "strict invalid render",
    );
    let fallback = engine.handle(Event::Commit).unwrap();
    assert_eq!(fallback.committed.as_deref(), Some("tieesngq"));
    assert_eq!(fallback.decision, Decision::Consumed);

    // Free marking commits the render for the same invalid unit.
    let free = engine_for_free(InputMethod::Telex);
    let mut engine = Engine::new(free);
    for key in ["t", "i", "e", "e", "s", "n", "g", "q"] {
        engine.handle(Event::Text(key)).unwrap();
    }
    let rendered = engine.handle(Event::Commit).unwrap();
    assert_eq!(rendered.committed.as_deref(), Some("ti\u{1ebf}ngq"));
    assert_eq!(rendered.decision, Decision::Consumed);
}

#[test]
fn scripted_undo_without_checkpoint_is_consumed_noop_or_passes_when_empty() {
    // ENGINE_SPEC history rule: "No eligible checkpoint: consume as no-op if
    // composition is nonempty, otherwise pass through." Literal appends create
    // no checkpoint, so Undo on a literal preedit is a consumed no-op that
    // leaves the composition untouched; it does not pass the key through.
    let mut engine = Engine::new(telex_free());
    for key in ["b", "n"] {
        engine.handle(Event::Text(key)).unwrap();
    }
    assert_state(&engine.snapshot(), "bn", "bn", "literal-only preedit");
    let undo = engine.handle(Event::Undo).unwrap();
    assert_eq!(undo.decision, Decision::Consumed);
    assert_eq!(undo.committed, None);
    assert_state(
        &engine.snapshot(),
        "bn",
        "bn",
        "undo no-op keeps a literal preedit",
    );

    // A command with no applicable target is also literal and creates no
    // checkpoint: Undo remains a consumed no-op on the nonempty preedit.
    engine.handle(Event::Text("s")).unwrap();
    assert_state(&engine.snapshot(), "bns", "bns", "literal command key");
    let still_noop = engine.handle(Event::Undo).unwrap();
    assert_eq!(still_noop.decision, Decision::Consumed);
    assert_state(&engine.snapshot(), "bns", "bns", "no checkpoint yet");

    // With a real checkpoint, Undo reverts it and consumes.
    let mut engine = Engine::new(telex_free());
    for key in ["b", "a", "s"] {
        engine.handle(Event::Text(key)).unwrap();
    }
    assert_state(&engine.snapshot(), "b\u{e1}", "bas", "checkpoint applied");
    let revert = engine.handle(Event::Undo).unwrap();
    assert_eq!(revert.decision, Decision::Consumed);
    assert_eq!(revert.committed, None);
    assert_state(
        &engine.snapshot(),
        "ba",
        "ba",
        "undo reverts the tone trigger",
    );

    // Empty composition: Undo has no checkpoint and passes through.
    let mut engine = Engine::new(telex_free());
    let empty = engine.handle(Event::Undo).unwrap();
    assert_eq!(empty.decision, Decision::PassThrough);
    assert_eq!(empty.committed, None);
}

#[test]
fn scripted_invalid_atomicity_and_single_delivery() {
    let mut engine = Engine::new(telex_free());
    engine.handle(Event::Text("a")).unwrap();
    engine.handle(Event::Text("s")).unwrap();
    let before = engine.snapshot();
    for payload in ["", "ab", "abc", "a\u{301}b", "\r\n\r\n"] {
        assert_eq!(
            engine.handle(Event::Text(payload)),
            Err(CoreError::InvalidText)
        );
        assert_eq!(engine.snapshot(), before, "{payload:?}: atomic");
    }
    // A boundary forwards the original exactly once and commits the prior
    // composition exactly once; the boundary is never inside the commit.
    let boundary = engine.handle(Event::Boundary).unwrap();
    assert_eq!(boundary.decision, Decision::PassThrough);
    assert_eq!(boundary.committed.as_deref(), Some("\u{e1}"));
    assert_eq!(boundary.composition, "");
    let empty = engine.handle(Event::Commit).unwrap();
    assert_eq!(empty.committed, None);
    assert_eq!(empty.decision, Decision::Consumed);
}
