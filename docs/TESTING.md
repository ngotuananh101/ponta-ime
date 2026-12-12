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

## M4 core stabilization

```sh
cargo test -p ponta-core --release --locked --offline --test engine_m4_corpus -- --nocapture
cargo test -p ponta-core --release --locked --offline --test engine_m4_stress -- --nocapture
cargo test -p ponta-core --locked --offline --test engine_m4_boundaries --test engine_m4_typing --test engine_m4_gate_controls
cargo test -p ponta-cli --locked --offline --test replay_m4
python3 -I tools/check-dependency-policy.py
python3 -I tools/m4-spelling-bound.py
cargo test -p ponta-core --release --locked --offline --test orthography_m4_coverage --test input_m4_coverage
python3 -I tools/m4-compare-spellings.py --list
python3 -I tools/m4-classify-orthography.py --check
python3 -I tools/test-m4-v1-comparison.py
python3 -I tools/test-m4-v1-profile.py
python3 -I tools/m4-v1-profile.py --check
cargo test -p ponta-core --release --locked --offline --test orthography_m4_classified --test orthography_m4_paired -- --nocapture
cargo test -p ponta-core --release --locked --offline --test orthography_m4_v1_pairs --test orthography_m4_v1_scope -- --nocapture
```

The orthography closure checks separate candidate classification from product execution. The historical classification script reproduces its ledger without calling the parser. The classified Rust target checks the public `RestoreRaw` contract for every historical gap or held spelling; it does not provide a validation oracle. Paired checks target written restrictions independently of the gap census. Under D-029, F1 asserts fixed results: `bưm`/`bưn` are complete, `bưp`/`bứp`/`bựp` are invalid, and `cướp` is complete. Matching legal checked tones in `bứp/bứt` and `bựp/bực` isolates the coda restriction. Four named D-029 skeletons absent from the frozen corpus run in a separate positive lane using the independent glyph oracle. F2 still checks `ia/ua/ưa` with and without an ordinary `n`, using the corresponding closed nucleus as a positive control. The Engine traces verify typed preedit, exact raw, `RestoreRaw`, explicit Commit and boundary pass-through in both methods; parser cases verify tone targets under both policies. A prefix result is not acceptance as a complete spelling. See the [closure evidence](M4_FINAL_EVIDENCE.md#orthography-closure).

The [orthography matrix](M4_ORTHOGRAPHY_MATRIX.md) and [input matrix](M4_INPUT_MATRIX.md) record independent expectations, test IDs, actual results and gaps. The frozen corpus replay metrics still come from the original Rust replay target. The separate Python command lists the authored envelope's distinct lowercase NFC forms and both corpus differences, without calling the analyzer. The envelope is not a substitute for the exact accepted inventory.

`tools/m4-compare-v1-profile.py` compares a separately supplied independent inventory with the non-held corpus and explicit additions. It checks both form differences and ordered A/B tone hosts and segmentation on common skeletons. `--partial` reports diagnostics only, including forms absent from the partial input without inferring their validity. `--tested-profile` may supply the actual input to a separately successful exhaustive API replay, including overlap with frozen rows. It reports reverified held spellings separately and rejects metadata drift instead of replacing frozen evidence. Do not pass an unexecuted or failing replay fixture as tested. `tools/test-m4-v1-comparison.py` supplies eight mechanical controls, including split-host swaps, partial-mode comparisons, checked tones and replay overlap. Its identity control deliberately assembles tested rows and **is not an independent spelling oracle**. A full gate comparison must use separately licensed profile data and a successful API run, not this control.

The finite [V1 profile](ORTHOGRAPHY_PROFILE_V1.md) is expanded by `tools/m4-v1-profile.py` before any historical fixture is read. `--check` verifies the two generated TSVs byte-for-byte; the census checks per-form membership, duplicate forms, and ordered hosts rather than skeleton inclusion alone. The exhaustive Rust test `v1_finite_profile_calls_product_for_every_independent_positive` is a distinct conformance lane; it reports analyzer, Telex and VNI disagreement counts by written rime. The four-cell regression `orthography_m4_v1_pairs::checked_medial_cells_require_both_a_licensed_coda_and_tone` adds explicit checked-tone and forbidden-allomorph controls. The [first runs](M4_FINAL_EVIDENCE.md#first-full-profile-conformance) failed; the [checked-medial repair](M4_FINAL_EVIDENCE.md#checked-medial-repair-and-two-direction-conformance) subsequently brought the entire forward lane to zero mismatches. A separate Rust test enumerates all one- to three-vowel runs with the written onset and coda alphabets, including the reserved `qu` and shared `gi` paths, and compares observed complete skeletons in both directions against the independent profile. It is a structural membership check, not a canonical tone-placement or text-delivery oracle. The reverse test initially failed with 325 analyzer-only skeletons after the checked-medial repair. The [post-review alignment checkpoint](M4_FINAL_EVIDENCE.md#post-review-alignment-checkpoint) passed both directions: 3,460 skeletons, 16,024 lowercase NFC forms, and zero differences over 474,768 reverse derivations. CI runs the generator check and controls before testing the Rust workspace.

The positive corpus tests an independent structural inventory, not lexical validity. Its stem feeds construct exact NFC/NFD expectations from the CPython oracle and the tone hosts declared in the corpus. They exercise both methods and allow early tone before a single-EGC coda when an authored open prefix has the same host. A separate strict NFC ASCII generator exercises vowel-shape and stroke commands, joint and incremental horns, and tone insertion before, between, or after coda letters. It takes the host for each toned prefix from the authored rows, including when policy A relocates a medial tone on closure. Four hand-authored traces per method cover tone before shape without guessing pre-shape hosts for the full inventory. The tests check bytes, revisions and ordered output independently of the core's renderer. The scenario key is raw bytes plus tone policy, output normalization and validation, per method. Raw inputs are counted separately: multiple settings for the same input do not add raw strings, and case or normalization does not add lowercase NFC spellings. Fixture integrity pins are not rule coverage. [D-027](DECISIONS.md#m4--final-gate-criteria-and-remediation-2026-12-11) makes the counts tracking metrics, not thresholds; test all mandatory groups and compare the independent expected inventory and corpus as specified in [M4 Coverage](M4_COVERAGE.md#approved-rule-based-acceptance). See [corpus provenance and exact counts](../tests/fixtures/corpus/README.md).

The gate-closure control suite has five discovered tests containing ten independently specified Telex/VNI traces. They check illegal checked-final tones at resolution, the bare `qu` guard, `gi` relocation followed by deletion, byte preservation for conflicting imported tones, and repeat escape/Undo/removal. These traces do not enter the positive spelling, raw or settings counters. The follow-up [integrity check](M4_EVIDENCE.md#corpus-data-integrity-and-test-iterations) mutates both corpus TSVs in disposable copies.

The core stress test interleaves four differently configured engines for 25,000 events each (seed `0x506f_6e74_6149_4d34`). Every step is compared with a second run and checked against a disposition/commit ledger. The ledger uses the public analyzer for strict resolution, so it checks the integration contract, not the correctness of the spelling table; separate literal scripts check strict resolution, raw bytes, edits, and history. Scripted blocks repeatedly cross both caps. Linux process RSS is sampled at quarter boundaries; to exclude Cargo from peak RSS, use `/usr/bin/time` on the prebuilt test executable with `--exact campaign_100k_interleaved --nocapture`.

Use the [fuzz development workspace](../fuzz/README.md) for sanitizer and coverage-guided runs. Keep deterministic stress event counts separate from corpus scenarios and fuzz executions. See [benchmarks](BENCHMARKS.md) for timing methodology, the [December 11 evidence](M4_FINAL_EVIDENCE.md) and [historical index](M4_EVIDENCE.md) for current and retained snapshot and log checksums, [rule coverage](M4_COVERAGE.md) for the approved matrix criteria and the historical bound, and [status](STATUS.md) for actual runs and limits. The [refreshed RustSec scan](DEPENDENCIES.md#m4-final-remediation--2026-12-11) is separate from the dependency policy check. `replay_m4` also exercises JSON serialization and deserialization, typed schema rejection, invalid UTF-8, malformed JSON, trailing data and sanitized CLI error output.

## Later gates

Runtime fault injection is M5 and real desktop compatibility is M7; neither workspace results nor mocked delivery imply desktop compatibility. Do not interpret performance targets as measurements.
