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
- `tests/fixtures/golden/m0_contract.json`: future engine cases have `id`, `mode`, `input_method`, `options`, and `events`. `mode` is `Vietnamese` or `English`; method is `telex`, `vni`, or `none` for the fixture's English bypass. Options specify `validation`, `tone_policy`, and `output_normalization`. An event is a `text` item containing one extended grapheme cluster, or a `control` item with a command name. Control items are synthetic by default; set `external: true` if a real adapter would have an original event to forward. `expected_steps`, when authored, contains one `{revision, composition, commit, consumed}` item per event; `commit` is null for no commit. `expected_final` separates the final `preedit` from `delivered`, an ordered array of `commit` and `pass` items (each with `text`) and `pass_control` items (with `control`). An unconsumed synthetic control has no original to forward. Cases run from an empty composition at revision 0 with no implicit final commit. A null `expected_steps` defers intermediate expectations pending structural rules; the final expectation remains specified. Provisional `uye` analysis affects `nguyeenx` and `chuyeenr`. The strict `DD` case explicitly commits a bare onset as exact raw input; author its intermediate preedit after M2 to distinguish raw fallback from an implementation that never transformed the onset. The M0 schema test validates data shape, authored event accounting, and baseline case coverage; it does not invoke an engine.

The handoff's `expected_commit` and `expected_consumed` correspond to `expected_steps[].commit` and `expected_steps[].consumed` in v1. The final `delivered` list separately anchors observable output order. V1 covers successful transitions only. Before M3 tests typed errors, extend the fixture format with a distinct expected error outcome (not a normal transition) and assert that the full state and revision remain unchanged. Keep invalid payload vectors separate from v1's valid-event schema.

Write fixtures using synthetic input only. Do not record app text, keys, surrounding text, or sensitive-field output. Keep expectations separate from the implementation and retain regression fixtures after fixing the relevant code.

## M2 orthography checks

Run `cargo test -p ponta-core --locked --offline --test orthography_m2 --test orthography_invariants`. The independent QA goldens assert hand-authored statuses, layout and tone targets against the public analyzer; the regression suite adds boundary, rime and onset-spelling cases. Neither suite takes its expected values from the production tables. Coverage includes NFC/NFD, complete versus recoverable spelling, invalid inputs, both tone policies, and free versus strict target eligibility. Results and any corrections to the QA expectations are recorded in [status](STATUS.md) and [decisions](DECISIONS.md).

## Later gates

M3 executes transition goldens including intermediate output, commit order, pass-through, revisions, history, and limits. M4 measures core behavior and adds corpus/fuzz coverage. Runtime fault injection is M5, and real desktop compatibility is M7; neither workspace results nor mocked delivery imply desktop compatibility. Do not interpret performance targets as measurements.
