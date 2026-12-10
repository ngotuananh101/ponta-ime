# Testing PontaIME

## Run the headless workspace checks

Use the pinned toolchain and commands in [README](../README.md). Run `cargo test --workspace --locked -- --list` to see what Cargo discovered. `cargo test --workspace --locked --offline` verifies that dependency resolution and tests work without registry access once `cargo fetch --locked` has populated the cache. See [status](STATUS.md) for actual runs.

## Task 01 test boundaries

- Unit tests exercise the typed Unicode model and its parser and renderer. The core accepts UTF-8 Rust strings, not arbitrary bytes.
- Integration tests in `crates/ponta-core/tests/` exercise the public API with independent Unicode expectations, including legal vowel/shape/tone/case combinations, round trips, malformed mark sequences, and exact preservation of unsupported graphemes. Neither canonical equivalence nor visual equality substitutes for comparing the exact expected output.
- Integration tests in `crates/ponta-cli/tests/` execute the actual binary. They cover NFC/NFD output, unsupported text and CRLF preservation, empty text, no implicit newline, help, usage errors, and invalid UTF-8 arguments on Unix.
- M1 fixtures exercise Unicode only. Future engine vectors cover sequence semantics from [the engine contract](ENGINE_SPEC.md); standalone fixture/schema checks do not prove Telex, VNI, history, or orthography behavior.

## Fixture formats (version 1)

- `tests/fixtures/unicode/glyphs.json`: one row per base/diacritic/tone/case tuple with literal `nfc` and `nfd`, a separate `dstroke` table, and cases for rejection, canonical equivalence and preservation. Literal vowel forms were generated with CPython `unicodedata` (Unicode 17.0.0), independent of the Rust implementation; the product dependencies use Unicode 16.0.0. The vowel data tested here agree on both versions.
- `tests/fixtures/unicode/mixed_text.json`: each case has an `id`, input `text`, and exact `expected_nfc` and `expected_nfd`. Some cases intentionally remain decomposed in NFC mode or composed in NFD mode; unsupported text is not subject to any normalization.
- `tests/fixtures/golden/m0_contract.json`: the original M0 contract cases have `id`, `mode`, `input_method`, `options`, and `events`. `mode` is `Vietnamese` or `English`; method is `telex`, `vni`, or `none` for the fixture's English bypass. Options specify `validation`, `tone_policy`, and `output_normalization`. An event is a `text` item containing one extended grapheme cluster, or a `control` item with a command name. Control items are synthetic by default; set `external: true` if a real adapter would have an original event to forward. `expected_steps`, when authored, contains one `{revision, composition, commit, consumed}` item per event; `commit` is null for no commit. `expected_final` separates the final `preedit` from `delivered`, an ordered array of `commit` and `pass` items (each with `text`) and `pass_control` items (with `control`). An unconsumed synthetic control has no original to forward. Cases run from an empty composition at revision 0 with no implicit final commit. A null `expected_steps` defers intermediate expectations pending structural rules; the final expectation remains specified. The three historical deferrals (`nguyeenx`, `chuyeenr`, and strict `DD`) are unchanged in v1. The v2 fixture asserts their intermediate preedits, including the `Đ` prior to strict raw resolution. The M0 schema test validates data shape, authored event accounting, and baseline case coverage; it does not invoke an engine.

The handoff's `expected_commit` and `expected_consumed` correspond to `expected_steps[].commit` and `expected_steps[].consumed` in v1. The final `delivered` list separately anchors observable output order. V1 covers successful transitions only; see the separate v2 typed-error fixtures below.

Write fixtures using synthetic input only. Do not record app text, keys, surrounding text, or sensitive-field output. Keep expectations separate from the implementation and retain regression fixtures after fixing the relevant code.

## M2 orthography checks

Run `cargo test -p ponta-core --locked --offline --test orthography_m2 --test orthography_invariants`. The independent QA goldens assert hand-authored statuses, layout and tone targets against the public analyzer; the regression suite adds boundary, rime and onset-spelling cases. Neither suite takes its expected values from the production tables. Coverage includes NFC/NFD, complete versus recoverable spelling, invalid inputs, both tone policies, and free versus strict target eligibility. Results and any corrections to the QA expectations are recorded in [status](STATUS.md) and [decisions](DECISIONS.md).

## M3 executable transition fixtures

```sh
cargo run --locked --offline -p ponta-cli -- replay --fixture tests/fixtures/golden/m0_contract.json
cargo run --locked --offline -p ponta-cli -- replay --fixture tests/fixtures/golden/telex.json
cargo run --locked --offline -p ponta-cli -- replay --fixture tests/fixtures/golden/engine_errors.json
cargo test -p ponta-core --locked --offline --test engine_m3 --test engine_m3_properties
```

The CLI runs the actual core. It compares each transition with its surrounding snapshots, including the prior and resulting revisions and preedits. It checks expected intermediate fields and ordered commits and forwarded originals separately. The historical v1 file is unchanged: all cases have final expectations, and the three named deferrals have intermediate expectations in `telex.json` instead.

Version 2 keeps the case and final shapes and requires one expectation per event. A success step includes `raw` (exact retained text) in addition to the v1 fields. In addition to the v1 events, v2 accepts the `boundary` control, `{ "kind": "set_mode", "mode": ... }`, and `{ "kind": "set_options", "mode": ..., "input_method": ..., "options": ... }`. A boundary control with an external original is forwarded only when the engine returns `PassThrough`. Fixture values `first_on_open_oa_oe_uy` and `second_on_open_oa_oe_uy` map to core policies `A` and `B`. `none` is English fixture metadata, not a third engine method; the runner uses the default Telex method behind the English bypass if no method is named.

M3 replay deliberately recognizes only these top-level `(schema_version, fixture)` pairs: `(1, "m0_golden_contract")`, `(2, "telex")`, and `(2, "engine_errors")`. These are JSON identifiers, not filename checks. Add cases to the matching fixture format; a new top-level identifier or schema version requires explicit runner support.

The separate `engine_errors.json` fixture uses `{ "expected_error": "invalid_text", "revision": ..., "composition": ..., "raw": ... }` for an invalid `Text` event. The runner requires an error, an unchanged full snapshot including options and revision, and no delivery for the rejected event. Revision exhaustion is a core unit test; the replay format exposes no revision setter. Each case starts fresh and replay never injects a final commit.

The independent Rust traces check the exact raw projection, effect ownership, Undo/Backspace follow-up, Unicode fallback, and both overflow thresholds. The paired synthetic stream uses seed `0x506f_6e74_6149_4d33` and 12,000 logical events per input method; compare full transitions and snapshots at each step. This is not the formal M4 fuzz or corpus campaign.

Replay exits 0 only when all cases match; unreadable files, invalid fixtures and mismatches exit 1. Error messages identify the category and, where applicable, the numeric case and step, without printing fixture text. Fixture case counts and deterministic stream lengths are reported separately from Cargo test counts in [status](STATUS.md).

## Later gates

M4 measures core behavior and adds formal corpus/fuzz coverage. Runtime fault injection is M5, and real desktop compatibility is M7; neither workspace results nor mocked delivery imply desktop compatibility. Do not interpret performance targets as measurements.
