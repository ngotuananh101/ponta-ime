//! Execute synthetic logical-event fixtures without duplicating engine rules.

use std::{collections::BTreeSet, fmt};

use ponta_core::{
    CoreError, Decision, Engine, Event, InputMethod, Mode, Options,
    orthography::{TonePolicy, ValidationPolicy},
    unicode::Normalization,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture<'a> {
    schema_version: u32,
    fixture: &'a str,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    mode: FixtureMode,
    input_method: FixtureMethod,
    options: FixtureOptions,
    events: Vec<FixtureEvent>,
    expected_steps: Option<Vec<ExpectedStep>>,
    expected_final: ExpectedFinal,
}

#[derive(Clone, Copy, Deserialize)]
enum FixtureMode {
    Vietnamese,
    English,
}

impl From<FixtureMode> for Mode {
    fn from(mode: FixtureMode) -> Self {
        match mode {
            FixtureMode::Vietnamese => Self::Vietnamese,
            FixtureMode::English => Self::English,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FixtureMethod {
    Telex,
    Vni,
    None,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureOptions {
    validation: Validation,
    tone_policy: Placement,
    output_normalization: Form,
}

impl FixtureOptions {
    fn into_options(self, mode: FixtureMode, method: FixtureMethod) -> Option<Options> {
        let input_method = match method {
            FixtureMethod::Telex => InputMethod::Telex,
            FixtureMethod::Vni => InputMethod::Vni,
            FixtureMethod::None if matches!(mode, FixtureMode::English) => InputMethod::Telex,
            FixtureMethod::None => return None,
        };
        Some(Options {
            mode: mode.into(),
            input_method,
            validation: match self.validation {
                Validation::FreeMarking => ValidationPolicy::FreeMarking,
                Validation::StrictStructure => ValidationPolicy::StrictStructure,
            },
            tone_policy: match self.tone_policy {
                Placement::First => TonePolicy::A,
                Placement::Second => TonePolicy::B,
            },
            output_normalization: match self.output_normalization {
                Form::Nfc => Normalization::Nfc,
                Form::Nfd => Normalization::Nfd,
            },
        })
    }
}

#[derive(Clone, Copy, Deserialize)]
enum Validation {
    FreeMarking,
    StrictStructure,
}

#[derive(Clone, Copy, Deserialize)]
enum Placement {
    #[serde(rename = "first_on_open_oa_oe_uy")]
    First,
    #[serde(rename = "second_on_open_oa_oe_uy")]
    Second,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Form {
    Nfc,
    Nfd,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum FixtureEvent {
    Text {
        text: String,
    },
    Control {
        control: Control,
        #[serde(default)]
        external: bool,
    },
    SetMode {
        mode: FixtureMode,
    },
    SetOptions {
        mode: FixtureMode,
        input_method: FixtureMethod,
        options: FixtureOptions,
    },
}

impl FixtureEvent {
    fn logical(&self, version: u32) -> Option<Event<'_>> {
        Some(match *self {
            Self::Text { ref text } => Event::Text(text),
            Self::Control { control, .. } => match control {
                Control::Backspace => Event::Backspace,
                Control::Undo => Event::Undo,
                Control::RestoreRaw => Event::RestoreRaw,
                Control::Commit => Event::Commit,
                Control::Cancel => Event::Cancel,
                Control::Boundary if version == 2 => Event::Boundary,
                Control::Boundary => return None,
            },
            Self::SetMode { mode } if version == 2 => Event::SetMode(mode.into()),
            Self::SetOptions {
                mode,
                input_method,
                options,
            } if version == 2 => Event::SetOptions(options.into_options(mode, input_method)?),
            _ => return None,
        })
    }

    fn forwarded(&self) -> Option<Delivery<'_>> {
        match self {
            Self::Text { text } => Some(Delivery::Pass {
                text: text.as_str().into(),
            }),
            Self::Control {
                control,
                external: true,
            } => Some(Delivery::PassControl { control: *control }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Control {
    Backspace,
    Undo,
    RestoreRaw,
    Commit,
    Cancel,
    Boundary,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ExpectedStep {
    Success(Success),
    Error(ErrorStep),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Success {
    revision: u64,
    composition: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    commit: Option<String>,
    consumed: bool,
    #[serde(default, deserialize_with = "present_raw")]
    raw: Option<String>,
}

// Absence is legal in v1, but an explicitly present expectation must be
// a string. Treating null as absence would silently accept an extra v1 field.
fn present_raw<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Option<String>, D::Error> {
    String::deserialize(de).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ErrorStep {
    expected_error: ExpectedError,
    revision: u64,
    composition: String,
    raw: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum ExpectedError {
    InvalidText,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpectedFinal {
    preedit: String,
    delivered: Vec<Delivery<'static>>,
}

#[derive(PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Delivery<'a> {
    Commit { text: std::borrow::Cow<'a, str> },
    Pass { text: std::borrow::Cow<'a, str> },
    PassControl { control: Control },
}

pub(super) struct ReplayReport {
    pub cases: usize,
    pub events: usize,
}

/// These diagnostics never include an input string, path or fixture ID.
#[derive(Debug)]
pub(super) struct ReplayError {
    reason: &'static str,
    case: Option<usize>,
    step: Option<usize>,
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.reason)?;
        if let Some(case) = self.case {
            write!(f, " (case {case}")?;
            if let Some(step) = self.step {
                write!(f, ", step {step}")?;
            }
            f.write_str(")")?;
        }
        Ok(())
    }
}

pub(super) fn run(input: &str) -> Result<ReplayReport, ReplayError> {
    let bad_file = |reason| ReplayError {
        reason,
        case: None,
        step: None,
    };
    let fixture: Fixture<'_> =
        serde_json::from_str(input).map_err(|_| bad_file("invalid fixture JSON or fields"))?;
    let errors = match (fixture.schema_version, fixture.fixture) {
        (1, "m0_golden_contract") | (2, "telex") => false,
        (2, "engine_errors") => true,
        _ => return Err(bad_file("unsupported fixture format")),
    };
    if fixture.cases.is_empty() {
        return Err(bad_file("fixture has no cases"));
    }
    let mut ids = BTreeSet::new();
    let mut events = 0;
    for (index, case) in fixture.cases.iter().enumerate() {
        let case_error = |reason| ReplayError {
            reason,
            case: Some(index + 1),
            step: None,
        };
        if case.id.is_empty() || !ids.insert(&case.id) {
            return Err(case_error("empty or duplicate case ID"));
        }
        run_case(case, fixture.schema_version, errors, index + 1)?;
        events += case.events.len();
    }
    Ok(ReplayReport {
        cases: fixture.cases.len(),
        events,
    })
}

fn run_case(case: &Case, version: u32, errors: bool, index: usize) -> Result<(), ReplayError> {
    let fail = |reason, step| ReplayError {
        reason,
        case: Some(index),
        step,
    };
    let options = case
        .options
        .into_options(case.mode, case.input_method)
        .ok_or_else(|| fail("invalid initial options", None))?;
    if version == 1
        && matches!(case.mode, FixtureMode::English)
            != matches!(case.input_method, FixtureMethod::None)
    {
        return Err(fail("invalid v1 mode and method combination", None));
    }
    let deferred = version == 1
        && matches!(
            case.id.as_str(),
            "telex_nguyeenx" | "telex_chuyeenr" | "telex_dd_strict_raw"
        );
    if case.events.is_empty()
        || !match &case.expected_steps {
            Some(steps) => steps.len() == case.events.len(),
            None => deferred,
        }
    {
        return Err(fail("missing or mismatched event expectations", None));
    }
    let mut engine = Engine::new(options);
    // Compare in delivery order, without accumulating another copy of the text.
    let mut delivered = case.expected_final.delivered.iter();
    let mut saw_error = false;
    for (step, input) in case.events.iter().enumerate() {
        let bad_step = |reason| fail(reason, Some(step + 1));
        let event = input
            .logical(version)
            .ok_or_else(|| bad_step("invalid event for fixture version"))?;
        let expected = case.expected_steps.as_ref().map(|steps| &steps[step]);
        let before = engine.snapshot();
        let result = engine.handle(event);
        let after = engine.snapshot();
        if let Some(ExpectedStep::Error(expected)) = expected {
            if !errors
                || !matches!(event, Event::Text(_))
                || !matches!(expected.expected_error, ExpectedError::InvalidText)
                || !matches!(result, Err(CoreError::InvalidText))
                || before != after
                || before.revision != expected.revision
                || before.composition != expected.composition
                || before.raw != expected.raw
            {
                return Err(bad_step("expected error or unchanged snapshot mismatch"));
            }
            saw_error = true;
            continue;
        }
        let transition = result.map_err(|_| bad_step("unexpected core error"))?;
        let expected_options = match event {
            Event::SetMode(mode) => Options {
                mode,
                ..before.options
            },
            Event::SetOptions(options) => options,
            _ => before.options,
        };
        if after.options != expected_options
            || before.revision.checked_add(1) != Some(after.revision)
            || transition.previous_revision != before.revision
            || transition.previous_composition != before.composition
            || transition.revision != after.revision
            || transition.composition != after.composition
            || transition.committed.as_deref() == Some("")
        {
            return Err(bad_step("transition and snapshot mismatch"));
        }
        if let Some(ExpectedStep::Success(expected)) = expected {
            if expected.raw.is_some() != (version == 2) {
                return Err(bad_step("raw expectation does not match fixture version"));
            }
            if transition.revision != expected.revision
                || transition.composition != expected.composition
                || transition.committed != expected.commit
                || (transition.decision == Decision::Consumed) != expected.consumed
                || expected.raw.as_ref().is_some_and(|raw| *raw != after.raw)
            {
                return Err(bad_step("success expectation mismatch"));
            }
        }
        if let Some(text) = transition.committed.as_deref()
            && delivered.next() != Some(&Delivery::Commit { text: text.into() })
        {
            return Err(bad_step("ordered commit mismatch"));
        }
        if transition.decision == Decision::PassThrough
            && let Some(forwarded) = input.forwarded()
            && delivered.next() != Some(&forwarded)
        {
            return Err(bad_step("ordered pass-through mismatch"));
        }
    }
    if errors && !saw_error {
        return Err(fail("error case has no expected error", None));
    }
    if engine.snapshot().composition != case.expected_final.preedit || delivered.next().is_some() {
        return Err(fail("final preedit or remaining delivery mismatch", None));
    }
    Ok(())
}
