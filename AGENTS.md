# PontaIME — Repository instructions for coding agents

Read `PontaIME_IMPLEMENTATION_SPEC.md` and existing repository instructions before any edits. This file is a root-level handoff; preserve existing local instructions and user work if integrating it into a nonempty repository.

## Non-negotiable requirements

- Implement an independent Vietnamese input method from scratch in Rust. No Bamboo Core, UniKey, Ngó Sen or other Vietnamese engine dependencies; no copying or translating their source. General-purpose Unicode libraries are allowed. Record provenance/licenses for all data.
- Absolutely no product AI/ML/LLM, prediction, tone guessing, suggestions, autocomplete, semantic autocorrection, learning user behavior, model/API integration, telemetry, or keystroke collection. No optional flags or stubs for those features. Offline runtime only.
- `ponta-core`: safe Rust (`#![forbid(unsafe_code)]`), deterministic, platform independent. No GTK, OS APIs, network, time-dependent behavior, transport, or async runtime in core. Keep runtime and platform adapters separate.
- Do not silently drop raw input or erase outside a verified owned span. No blind retry of destructive or uncertain operations. Separate desired/sent/verified state; enforce context ID, focus epoch and event ordering. Preedit is the safe default; non-preedit opt-in only until compatibility gates pass.
- Pass through sensitive input; never record real keys, raw text, surrounding text or committed text. Only synthetic test fixtures and metadata-only diagnostics. No root at runtime, global hooks, `/dev/input`, clipboard delivery or compositor hacks.
- Preserve user changes. Inspect git status, current license, existing modules and tests first. No force push, rewriting history, destructive cleanup, overwriting other IMEs, or changing system input defaults.

## Work discipline

1. Determine active milestone from `docs/STATUS.md` or repository evidence. If starting from scratch, M0–M1 only in first task. Scope each PR to its assigned milestone and update status. Never claim work is done based on stubs or docs alone.
2. Document API/behavior changes and uncertain cases in `docs/DECISIONS.md`; preserve literal input for unhandled cases. Do not silently redefine requirements or modify fixtures merely to pass a broken implementation.
3. Prefer readable reference algorithms first; add optimizations only after correctness and measurements. Keep dependencies small, pin stable Rust/MSRV and Cargo.lock, record license and native build requirements.
4. Write real unit, golden, property, regression and fault-injection tests as relevant. Verify tests are discovered by Cargo. Use deterministic synthetic fixtures, reproducible seeds. Separate headless mock validation from real desktop validation.
5. No AI features at any milestone. Do not add out-of-scope platforms or UI in core milestones. Avoid concurrent changes to shared contracts/root manifests/lockfile.
6. If preexisting repo license differs, do not replace it. MIT is proposed for greenfield; maintainer approval required before release.

## Checks (after initial workspace and lockfile exist)

```sh
rustc --version
cargo --version
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Add supported feature/native checks when introduced. Core checks must work without graphical desktop dependencies. Use `cargo fetch --locked` in setup if needed; dependency fetching during development is distinct from offline runtime. If tools or network are unavailable, report exact failed command and blocker; do not mark checks PASS if not run. No suppression of relevant warnings, failing tests, or quality gates to obtain a green result.

## Completion report (mandatory)

- Milestone(s), scope, files changed and behavior implemented.
- Actual commands, exit statuses, test counts, failures, benchmark environment/results if measured.
- Explicit NOT RUN/NOT TESTED for unexecuted checks, especially desktop matrix in headless Cloud.
- Decisions/deviations, risks, unresolved blockers, next milestone, and recommended review steps.

Keep `docs/STATUS.md` current so a new coding-agent task can continue without repeating completed work.
