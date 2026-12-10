# PontaIME status

**Task 03 — M3 Input Methods (2026-12-10): local headless acceptance gate passed.** Independent implementation review found no blocking findings and recommended acceptance. The maintainer accepted the local headless gate; M4 work is tracked separately. Baseline `c65abda` includes the accepted M0–M2 scope. Reverification before M3 source changes used Rust/Cargo `1.98.1`: format, locked offline workspace check and Clippy (all targets), test (63 passed, 0 failed, 0 ignored), release build, and `git diff --check` each exited 0. These results do not verify the new engine or CLI.

**Task 02 — M2 Orthography (2026-12-10):** local headless gate passed for the documented structural inventory. Independent re-review confirmed the blocking fixes and recommended acceptance. Known over-acceptance cases remain documented for follow-up. Task 01 (M0 Foundation and M1 Unicode) remains accepted; its evidence is retained below.

## Task 03 integration evidence (2026-12-10)

- Integrated the logical core (`event.rs`, `engine.rs`, `engine/`) and headless CLI (`src/main.rs`, `src/replay.rs`). No edits to the M1/M2 implementation or historical golden expectations. The core worker encountered an inference timeout after writing the initial implementation; the lead imported its five source files and ran the tests in the primary checkout.
- A regression reproduced whole-pair repeat erasing an imported horn (`uơww`: expected `ươw`, got `uow`; exit 101). The fix preserves existing horn origins while retaining shared raw ownership. The passing regression also checks that Backspace after `uwow` does not erase the earlier single-horn identity. See [D-019](DECISIONS.md#m3--input-methods-2026-12-10).
- A second regression reproduced an explicit shape trigger rewriting a supplied NFD vowel in an ambiguous multi-tone composition (`á` + `e\u{0300}` + `e`: expected literal `áe\u{0300}e`, got `áề`; exit 101). The shape now stays literal when it would modify a supplied toned glyph in this state. The regression passes for both methods and checks explicit removal and subsequent Undo.
- Integrated `convert` returned exact `tiếng Việt` (Telex) and `tiếng` (VNI), exit 0 each. The unchanged v1 replay returned `Passed 41 cases (233 events).` The initial release core unit filter passed 15 tests, before the two targeting regressions brought that suite to 17 M3 engine tests. Coverage includes revision exhaustion, caps, raw ownership, and debug redaction. The separate Unicode oracle test passed 576 combinations (144 glyphs × 2 methods × 2 output forms; one Cargo test).
- Format, workspace all-target check and Clippy, release build, and diff check exited 0 on the integrated source. The first requested all-target test run exited 101: the three other CLI integration tests passed, while `replay_runs_baseline_and_m3_fixtures` failed because `telex.json` had not yet been integrated. After integrating the QA success and typed-error fixtures, the exact offline and locked offline workspace checks passed (85 Cargo tests, 0 failed, 0 ignored; all 85 also passed in the locked offline release test run and were found by test discovery). Replay passed 36 success cases / 148 events and 7 error cases / 23 events, in addition to the unchanged v1 baseline. The initial v2 replay independently exposed a transcription error in the retained raw prefix for `chuyeenr` (a consumed `e` was omitted); QA corrected it from the authored event sequence without changing any rendered or baseline expectation.
- Integrated the QA handoff unchanged: 46 explicit transition tests and 7 property tests, plus the two previously imported replay fixtures (all four files verified byte-for-byte). The property campaign compares full transitions and snapshots from two fresh engines at each of 12,000 logical events per method (seed `0x506f_6e74_6149_4d33`, 48,000 engine evaluations across the paired runs). Settings retain the selected method. The QA suites specifically verify that deleting the `ì` from `gif` removes its exclusive tone event, and that VNI `d99` escapes to `d9`. Targeted QA tests exited 0 (53 passed). The workspace-wide requested commands with `CARGO_NET_OFFLINE=true` and the locked offline checks, default/all-target tests, release build/test, discovery and `git diff --check` exited 0. Both debug and release passed **138 tests**, 0 failed, 0 ignored. Replay totals remain **84 cases / 404 events**, separate from the Cargo count.
- A negative replay regression showed that v1 accepted an extra `raw: null` field (CLI exit 0; test exit 101). A present raw expectation now must be a string; version gating rejects it in v1. The CLI suite (8 tests), CLI Clippy and workspace format check then exited 0. No baseline fixture changed.

### Task 03 contract review

The architect found no public API blocker. The Undo disposition concern (a successful checkpoint revert leaving empty preedit) is unreachable with this revision's operations: every checkpoint has at least one pre-existing glyph, only an escape appends its trigger glyph, and any Backspace clears the checkpoints before another Undo. No public API expansion or change to Undo behavior was made. The later QA handoff covers the missing suites and the raw cap at 1,025 attempts; the engine regression already checks the surviving single-horn identity after `uwow` and Backspace. Fixture-to-core option mappings are documented in [Testing](TESTING.md#m3-executable-transition-fixtures).

The Vietnamese rules specialist reviewed the M2 baseline and independently derived the three deferred traces; all three match the executed v2 replay. The lead checked the design concerns against the integrated source: single-shape targeting uses the shared M2 structure or a unique M2-confirmed candidate, and the horn-pair check analyzes the exact proposed `ươ` spelling and excludes reserved glides. The existing repeat, imported-tone and shared-ownership contracts resolve the history questions without changing the M2 API or spelling table. The specialist ran the 24 M2 tests and an analyzer probe on the baseline, not the integrated engine; this is rules evidence, not the implementation review.

### Independent Task 03 implementation review

The reviewer inspected the integrated core, CLI (including the `raw: null` regression), contracts and test fixtures. In an isolated copy, locked offline workspace tests passed (138 passed, 0 failed, 0 ignored); core release tests, discovery, format, Clippy and release build also exited 0. All three replays matched the lead's 84 cases / 404 events. Additional synthetic probes covered exact raw retention, pruning, Undo disposition, commit boundaries and caps; these were not repository tests, a formal M4 campaign or performance measurements. The reviewer did not run workspace all-target tests or `git diff --check`; the lead ran both as recorded below.

No blocking findings: the reviewer recommended accepting the headless M3 gate after documenting the existing lone supplied-tone placement behavior ([D-020](DECISIONS.md#m3--input-methods-2026-12-10)). The [fixture guide](TESTING.md#m3-executable-transition-fixtures) now records the deliberate replay format allowlist. Potential allocations in grapheme boundary checks and staged composition are deferred to measurement in M4. Undo disposition needs reevaluation if a future semantic operation can remove the entire composition; no current operation can do so. No source or golden expectations changed during review closeout.

### Task 03 quality commands (Linux x86_64)

| Command | Exit | Result |
|---|---:|---|
| `rustc --version` / `cargo --version` | 0 / 0 | Both `1.98.1` |
| `cargo fmt --all -- --check` | 0 | All workspace files formatted |
| `cargo check --workspace --all-targets` | 0 | Also passed with `--locked --offline` |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | Also passed with `--locked --offline`, no suppressed warnings |
| `cargo test --workspace --all-targets` | 0 | 138 passed; also passed with `--locked --offline` |
| `cargo test --workspace --locked --offline` | 0 | 138 passed |
| `cargo build --workspace --release` | 0 | Also passed with `--locked --offline` |
| `cargo test --workspace --all-targets --release --locked --offline` | 0 | 138 passed |
| `cargo test --workspace --locked --offline -- --list` | 0 | 138 discovered |
| `git diff --check` | 0 | No tracked whitespace errors |

The unlocked commands used `CARGO_NET_OFFLINE=true`. The lockfile differs only by the CLI's edges to the already-locked Serde, Serde JSON and Unicode segmentation packages. The M1/M2 source and the v1 fixture match `c65abda`.

**NOT RUN:** hosted CI, dependency advisory audit, formal M4 corpus/fuzz campaigns and benchmarks. **NOT TESTED / out of scope:** system IME activation, runtime delivery, IBus/Fcitx5, non-preedit, GTK UI and desktop compatibility. D-002 remains a release blocker. No IME installation or system changes were made.

## Task 02 scope and evidence (2026-12-10)

- `ponta-core` now exposes read-only EGC-indexed onset/medial/nucleus/coda analysis, `CompleteValid` / `PrefixPossible` / `Invalid`, checked finals, `gi/qu`, and policy-specific tone targets. See the [rule inventory and provenance](ORTHOGRAPHY.md#m2-implementation-and-table-provenance) and [D-015/D-016](DECISIONS.md#m2--orthography-2026-12-10). No CLI behavior, dependencies, existing M0 fixtures or delivery code changed.
- Independent QA supplied 12 synthetic goldens; the lead suite now includes 12 additional tests for orthography invariants and review regressions. On the API scaffold, the QA suite exited 101 (2 passed, 10 failed) and the then-seven lead tests exited 101 (1 passed, 6 failed). The first integrated run identified a missing shared-`i` rime for `giếng` and exposed two expectation issues: `huên` is a prefix of `huênh` (use `huêm` for the negative case), and `ab` is invalid in both policies but eligible for the documented sole-vowel fallback in `FreeMarking`. The strict `ab` expectation remains no target. The initial Clippy run rejected an unnecessary closure (`bool::then`); it now uses `then_some` without suppressions.
- A further regression run exited 101 (5 passed, 2 failed) for omitted `oăm` and invalid `c` + written medial combinations. The table now allows `oăm` and requires `qu` for the `c` + onglide spelling; the targeted rerun exited 0. Checks also cover consensus when provisional ranges differ, canonical variants, and the exact 256-EGC limit.

Verified on Linux x86_64, checkout based on `864c88a`, using the existing local cache:

| Command | Exit | Result |
|---|---:|---|
| `rustc --version` / `cargo --version` | 0 / 0 | Both `1.98.1` |
| `cargo fmt --all -- --check` | 0 | Format check passed |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | No warnings |
| `cargo test --workspace --locked --offline` | 0 | 63 passed (39 M0/M1 + 24 M2), 0 failed, 0 ignored |
| `cargo build --workspace --release --locked --offline` | 0 | Release workspace built |
| `cargo test --workspace --locked --offline -- --list` | 0 | 63 tests discovered |
| `cargo test -p ponta-core --release --locked --offline --test orthography_m2 --test orthography_invariants` | 0 | 24 passed with optimization enabled |
| `git diff --check` | 0 | No whitespace errors in tracked changes |

**NOT RUN:** hosted CI, the formal M4 corpus/fuzz campaigns, dependency advisory audit and benchmarks. **NOT TESTED / out of scope:** Telex/VNI execution, raw/Undo/history, runtime/IBus, non-preedit, GTK UI and real desktop compatibility. No service, system or input-default changes. No commit or push. License D-002 remains a release blocker.

### Independent M2 review

The reviewer confirmed the sole-vowel fallback contract and the existing `c` + onglide and `oăm` fixes. The review blocked on excessive labial/`g`/`gi` onglide combinations and `qu` with multi-letter `i` rimes, and noted initial `y` with a consonant coda and the undefined empty-unit result. Three regressions reproduced these issues (exit 101, 9 passed, 3 failed). The parser now constrains those onset/rime combinations, retains documented spelling exceptions, and treats empty input as `Invalid`. `buy` is a prefix of the licensed `buýt` structure, not complete; `guơ` is recoverable only through the non-medial `ươ` spelling. Both M2 suites passed after the fixes (exit 0, 24 passed). The focused independent re-review reran them (exit 0, 24 passed), as well as all `ponta-core` tests (exit 0, 59 passed), format and core Clippy (exit 0 each). Auxiliary probes reported no out-of-range targets, invalid units with structures, or complete units without a target in 252,936 enumerated forms and 200,000 synthetic strings. These are review probes, not repository test counts or M4 evidence. The reviewer recommended acceptance with non-blocking spelling-table gaps after `qu` and `gi`; the [orthography scope](ORTHOGRAPHY.md#m2-implementation-and-table-provenance) records examples and follow-up. No code was changed after the accepted review snapshot.

## Task 01 scope delivered

- **M0:** minimal `ponta-core` and `ponta-cli` workspace, Rust/MSRV `1.98.1`, `Cargo.lock`, headless CI workflow, and engine contracts in [Decisions](DECISIONS.md), [Engine spec](ENGINE_SPEC.md), [Orthography](ORTHOGRAPHY.md), and [Input methods](INPUT_METHODS.md). [Dependencies](DEPENDENCIES.md) records versions, purpose, and provenance.
- **M1:** safe, deterministic recognition and NFC/NFD rendering of complete Vietnamese extended grapheme clusters. The typed model supports all 144 valid vowel combinations and distinct `đ`/`Đ`. Unsupported clusters are copied byte-for-byte; the whole output is not guaranteed to be in NFC or NFD. The headless `ponta-cli unicode <nfc|nfd> <text>` command exercises that implementation.
- [Testing](TESTING.md) documents fixture formats and provenance. The 41 M0 vectors are design contracts, **not executed engine cases**. Of these, 38 specify intermediate steps; three (`telex_nguyeenx`, `telex_chuyeenr`, `telex_dd_strict_raw`) defer them pending structural and transition rules.

## Local evidence

Linux x86_64, with the pinned toolchain already installed. Recorded against the integrated checkout based on `b38c737`. The initial scaffold passed with zero tests; it is not counted as acceptance evidence.

| Command | Exit | Evidence |
|---|---:|---|
| `rustc --version` | 0 | `rustc 1.98.1 (48a229cea 2026-09-01)` |
| `cargo --version` | 0 | `cargo 1.98.1 (797e8a9bc 2026-08-05)` |
| `cargo fmt --all -- --check` | 0 | Format check passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | No warnings on the final run |
| `cargo test --workspace --locked` | 0 | 39 passed, 0 failed, 0 ignored; 0 doctests |
| `cargo build --workspace --release --locked` | 0 | Release workspace build passed |
| `cargo test --workspace --locked --offline` | 0 | Same 39 tests passed from the cached dependencies |
| `cargo test --workspace --locked --offline -- --list` | 0 | Cargo discovered 39 tests |
| `git diff --check` | 0 | No whitespace errors in the tracked diff |

`cargo build --workspace --release --locked --offline` also completed with exit 0 in an empty temporary `CARGO_TARGET_DIR`. The release CLI passed synthetic NFC and NFD byte comparisons with exit 0 and empty stderr.

The 39 tests are 11 core unit, 13 Unicode integration, 11 M0 fixture/schema, and 4 CLI integration. The Unicode integration suite includes 2,000 generated cases each for mixed interleavings, idempotence, and ASCII preservation (`0x506F_6E74_6149_4D45`, SplitMix64); those cases are not separate Cargo test counts. The first integrated Clippy run rejected a parser branch (`clippy::question_mark`); the final run passed after updating the branch to use `?`, preserving rejection of unknown marks.

## Independent review

The integrated reviewer found no M1 Unicode blocker and independently checked all 144 vowel fixture rows against CPython's Unicode data and probed CLI output in both modes. The M0 review found a strict fixture that never resolved the composition and a schema gap for forwarded controls. QA replaced that strict assertion with an exact raw `DD` commit at explicit resolution, kept the free-marking `DDaaj` baseline, and distinguished physical Backspace forwarding from a synthetic unhandled control. The new assertions failed against the superseded fixtures (`cargo test -p ponta-core --locked --offline --test m0_contract_schema`, exit 101, 4 failed) and passed after the fixture correction (exit 0, 11 passed). The scoped re-review confirmed both findings were addressed, independently checked the corrected vectors, and recommended acceptance contingent on the final lead-run gates recorded above.

A later focused M0 review found unclear Telex example wording, an undocumented fixture key mapping, and an implicit toolchain selection in the CI install step. The example now records the full case-insensitive escape trace (`aasA` → `áA`, with the independent acute tone preserved). The testing guide explains the key mapping and the M3 typed-error fixture extension. CI explicitly passes the channel from `rust-toolchain.toml` to `rustup`; the install step's shell syntax and pin extraction were checked locally without installing a toolchain. GitHub-hosted CI remains untested.

## Limits and follow-up

- **Resolved handoff question (2026-12-09):** the maintainer explicitly confirmed the existing `bypassPermissions` project default. `.claude/settings.json` is unchanged. This is not a milestone blocker and grants no product, system or tool-denial exception.

- **NOT RUN:** GitHub-hosted CI, benchmarks, fuzz campaigns, and dependency advisory audit. No performance target is reported as measured. Dependency provenance review is not release clearance.
- **Historical Task 01 limits:** its tests did not exercise orthography, Telex/VNI, runtime delivery, IBus, non-preedit, or the real desktop compatibility matrix. No IME was installed or activated, no system input defaults or services were changed, and no changes were committed or pushed.
- **Release blocker:** no project license was selected or added; MIT remains a proposal that requires maintainer approval.
- **Current gate:** Task 03 — local headless gate passed and accepted by the maintainer. The next milestone is Task 04 — core stabilization. Do not use a tone-target result as proof that a commit or delivery is safe.
