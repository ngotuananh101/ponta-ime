# PontaIME status

**Task 01 — M0 Foundation and M1 Unicode (2026-12-09):** local implementation and tests passed. The independent integrated re-review accepted the M0 fixture and M1 code changes. A pre-existing project permission setting remains an open handoff blocker (see below). Task 02 (M2 Orthography) has not started.

## Scope delivered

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

- **Open handoff blocker (pre-existing):** `.claude/settings.json` in the baseline and working tree sets the default to `bypassPermissions`, contrary to `CLAUDE.md` and the handoff description in `README_CLAUDE.md`. This repository setting was not changed in Task 01. Restore normal prompts with explicit maintainer approval before the next coding-agent task. This finding concerns project configuration, not the Unicode runtime or the local test results.

- **NOT RUN:** GitHub-hosted CI, benchmarks, fuzz campaigns, and dependency advisory audit. No performance target is reported as measured. Dependency provenance review is not release clearance.
- **NOT TESTED / out of scope:** Telex/VNI execution, orthography, runtime delivery, IBus, non-preedit, and the real desktop compatibility matrix. No IME was installed or activated, no system input defaults or services were changed, and no changes were committed or pushed.
- **Release blocker:** no project license was selected or added; MIT remains a proposal that requires maintainer approval.
- **Next gate, only on request:** Task 02 — orthography tables with provenance, prefix/complete/invalid analysis, and independent tone-placement fixtures. Before starting, re-run the locked workspace gate and verify the tracked fixtures and branch against this evidence.
