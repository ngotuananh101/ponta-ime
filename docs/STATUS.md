# PontaIME status

**Task 04 — M4 Final Implementation / V1 Orthography Profile (2026-12-12): PASS — local headless; maintainer acceptance pending.** The maintainer approved [profile alignment](DECISIONS.md#m4--approved-profile-alignment-2026-12-12) for `p`, grouped `oo+c/ng`, and `qu+êu`. D-029 retains the structural contract, the simple-`ư` rule and input preservation. The historical [orthography closure checkpoint](M4_FINAL_EVIDENCE.md#orthography-closure) predates that decision. M3 headless was accepted and fast-forwarded to `origin/main` at `9f6fd48424e1829a00c80b4a7b49955c5e71f84d`; M4 is uncommitted. D-027 replaces the former numeric corpus quotas with [rule-based coverage](M4_COVERAGE.md#approved-rule-based-acceptance). D-028 authorizes the isolated `serde_json` remediation, not a wider update or gate acceptance. No M5 or desktop work is authorized.

## V1 profile progress (D-029)

- The independent review now confirms **F1 resolved for the approved simple-`ư` rule** and **F2 remains resolved**. Tests use fixed expected validity, legal-tone coda contrasts, separate `ươp`, two methods, A/B, strict/free, exact raw restoration (including decomposed input), Commit and separate space pass-through.
- Four disjoint named-example rows add 24 structurally licensed NFC forms outside both historical sets. The positive fixture union is now 2,965 skeletons / 13,917 forms; this is **not** a complete V1 inventory. The historical 172/729 and 175/743 differences and the 14 regression-only forms remain intact.
- The [second frozen checkpoint](M4_FINAL_EVIDENCE.md#reviewed-qa-additions-and-second-frozen-workspace-checkpoint), including three reviewed QA tests, passed 28 workspace commands, with 225 discovered and 225 passed / 0 failed / 0 ignored in each of five profiles. Targeted paired suites passed 8 + 3 tests; six comparator controls passed; golden replay remained 84 cases / 404 events. The earlier 222-test snapshot and independent 19-test rerun remain separately indexed. Fuzz, latency and advisory evidence were verified for continuity, not rerun.
- The pre-alignment [finite profile](ORTHOGRAPHY_PROFILE_V1.md) generated 3,314 skeletons / 15,388 lowercase NFC forms. It corrects the editorial `uê` onset subset and includes independently attested `p`, `oo`, and reserved-`qu` anchors, including `Pác`, `Pù`, `Quới`, and `soong`. All 14,636 historical candidate forms have a separate provisional census. Historical fixtures and their positive/held distinction remain unchanged; the new forward lane separately executes the full proposal.
- The [checked-medial repair](M4_FINAL_EVIDENCE.md#checked-medial-repair-and-two-direction-conformance) added `oa+p`, `oă+p`, `uâ+c`, and `uy+p` after independent failing controls. Before final alignment, forward release conformance passed **3,314 skeletons / 15,388 lowercase NFC forms** with zero mismatches. The historical [post-repair workspace checkpoint](M4_FINAL_EVIDENCE.md#post-repair-headless-checkpoint) still failed reverse conformance.
- **Historical blocker, before approved alignment:** reverse release conformance over 474,768 derivations failed with **321 analyzer-only / 0 profile-only** skeletons. The first bounded implementation reduced the difference to 145 / 0 against the old profile, but also regressed the accepted M2 bare `ấ` Unicode case. Neither run represents final alignment. The approved profile, both conformance directions, final workspace verification, affected fuzz/benchmark reruns and final independent review must agree before the gate changes.
- **Aligned profile:** 3,460 skeletons / 16,024 lowercase NFC forms. Release reverse conformance: 474,768 derivations, 3,460 accepted, 0 parser-only / 0 profile-only. Both forward and reverse tests exited 0, and the comparison against replayed rows found zero set, segment or host differences. Forward replay had zero mismatches; its 1,472 literal-`oo` Telex exclusions remain separately counted. Final workspace gates, affected sanitizer evidence and independent review are tracked separately below.
- **Fresh alignment checks:** CI now verifies regenerated profile artifacts and generator controls before workspace tests. The separate local ASCII scope test passes strict raw commit, free rendered commit and exact restoration for `bâ`-family input. Both [pinned-database RustSec rescans](DEPENDENCIES.md#orthography-alignment-scan--2026-12-12) exited 0; no database refresh was performed. Eight frozen input files still match their retained hashes.

## Current alignment gate

- [Post-review workspace rerun](M4_FINAL_EVIDENCE.md#post-review-alignment-checkpoint): **31/31 commands exit 0**; **240** discovered and passed in each of five profiles. Paired target **13**, generator controls **19**, comparator controls **8**, golden replay **84 cases / 404 events**, stress **100,000 events / 7,846 ledger-matched commits**. The earlier 239-test checkpoint predates the ledger fixes.
- Independent review found two ledger issues: incomplete `g+i` misclassified as a spelling violation, and positive references that did not name the executed Rust test. Both were fixed and independently rechecked. Production and expected-positive TSV were unchanged by those fixes.
- [Fresh alignment benchmark](BENCHMARKS.md#orthography-alignment-measurement-2026-12-12): core P99 **3.334 µs Telex / 3.039 µs VNI**, below 10 µs. [Fresh ASan/libFuzzer](M4_FINAL_EVIDENCE.md#fresh-alignment-sanitizer-campaign): **1,000,000 long executions + 4,000 smoke**, four targets, all exits 0, no sanitizer/invariant failure or crash artifact observed. [Local headless gate](M4_FINAL_EVIDENCE.md#m4-headless-gate-result) passes; maintainer acceptance is separate. D-002 remains a release blocker. Hosted CI and `cargo deny` were not run; runtime delivery, IBus/Fcitx5, non-preedit, GTK and real desktop compatibility were not tested.

## Historical orthography closure disposition (before D-029)

- The independent [candidate ledger](M4_ORTHOGRAPHY_CLASSIFICATION.md) accounts for all 172 gap skeletons and 729 NFC forms: 0 `VALID`, 0 `INVALID`, 729 `AMBIGUOUS`. The independent review rejected the proposed promotion of 66 onsetless forms because the written lists do not independently license the combinations. The three held skeletons (14 forms) remain regression-only. The positive corpus stays at 2,961 skeletons / 13,893 forms; neither direction of the comparison with the exact expected-valid inventory can be certified.
- The [product-level paired suite](M4_ORTHOGRAPHY_MATRIX.md#product-checks-and-remaining-restriction-gaps) exercises both prior findings. F1 now drives the parser and actual Telex/VNI keys, including exact raw restoration, Commit and pass-through; the `ư+m/n/p` licensing question is still open. F2 adds `ia/ua/ưa` + ordinary `n` counterexamples paired with open and licensed closed controls. The other families have named local contrasts or explicit remaining gaps, not blanket PASS marks.
- The [final frozen run](M4_FINAL_EVIDENCE.md#final-frozen-workspace-and-closure-verification) passed all 28 workspace commands, with **221 discovered and 221 passed / 0 failed / 0 ignored** in each of five profiles. The 8 paired and 1 classified tests passed, with 1,486 exact restoration traces in the latter. The 84-case / 404-event golden replay, frozen corpus, and fresh 100,000-event stress campaign passed. Production, lockfiles, legacy fixtures and measurement inputs were unchanged; the accepted sanitizer, P99 and RustSec results were reused after continuity verification, not rerun.
- [Independent review](M4_FINAL_EVIDENCE.md#final-independent-review-and-gate-decision) confirmed F2 resolved, F1 preservation verified but coda licensing still blocked, and the exact expected inventory and some family restrictions still unverified. M4 remains **OPEN**; [pending licensing decisions](M4_FINAL_EVIDENCE.md#decisions-needed-for-closure) precede a new acceptance attempt. D-002 still blocks release. Hosted CI and `cargo deny` were not run; runtime delivery and desktop compatibility were not tested.

## Maintainer-accepted Final Gate Closure baseline

The following evidence has been accepted within its tested scope. It predates the orthography-only follow-up and does not close the remaining M4 criteria.

- **Fresh integrated local checks:** the [final frozen workspace run](M4_FINAL_EVIDENCE.md#frozen-integrated-workspace-checks) pinned 70 paths, including the acceptance criteria, and exited 0 with all 28 command exits 0. Each of five test profiles passed 212 (zero failed or ignored); 212 discovered. Targeted runs passed 31 orthography tests and 20 input tests. Golden replay: 84 cases / 404 events.
- **Fresh runtime-independent evidence:** 100,000 logical stress events with no loss or duplication observed in the checked core transitions; representative core P99 3.264 µs Telex / 3.105 µs VNI; 1,000,000 sanitizer executions plus two separate 4,000-execution smoke runs. The December 11 evidence distinguishes these from the [historical results](M4_EVIDENCE.md) that were only rechecked.
- **Coverage and review:** scoped independent review found no blocker in the [Telex/VNI matrix](M4_INPUT_MATRIX.md) or dependency remediation. The [orthography review](M4_FINAL_EVIDENCE.md#independent-orthography-review) confirmed the comparison of 14,636 envelope forms with 13,907 frozen corpus forms (729 envelope-only, zero corpus-only) but blocked acceptance. The exact valid inventory is not verified: 172 envelope-only skeletons still need classification and three held rows remain regression-only. Not every restriction has a paired product-level negative or literal-preservation test; an envelope-membership check is not a substitute.
- **Security:** the [refreshed RustSec scans](DEPENDENCIES.md#m4-final-remediation--2026-12-11) after the `serde_json 1.0.157` update found no advisories or warnings in either lockfile. D-002 remains a release blocker. Hosted CI and `cargo deny` were not run; runtime delivery, IBus/Fcitx5, non-preedit, GTK and real desktop compatibility were not tested.

## Historical gate-closure follow-up (2026-12-10)

The following results predate D-027 and D-028. They describe the prior corpus and dependency snapshot, not the current criteria or audit status.

- Reverified the dirty M4 checkout before edits: 155 passed in each locked offline all-target profile; old golden replay 84 cases / 404 events. Production sources, existing TSV/goldens and lockfiles still match the captured baseline.
- Added 18 authored structural rows, an independent ASCII command-path generator and explicit tone-before-shape scripts. The [deduplicated union](../tests/fixtures/corpus/README.md#ascii-command-paths) totals 2,964 skeletons, 13,907 lowercase NFC spellings, 27,814 case-sensitive NFC spellings, 62,609/62,633 raw Telex/VNI strings and 214,336/214,432 settings-aware scenarios. Five additional Cargo tests contain ten literal/state traces excluded from all positive counters. Each TSV fails its own FNV test after truncation or a same-length data mutation (exit 101); restoring the scratch copies passes (exit 0).
- Final local format, all-target check/Clippy, all-target debug/release tests, release build, discovery, corpus, replay, policy and proof commands exited 0 ([commands and variants](M4_EVIDENCE.md#workspace-regression-commands)). Each full test run passed 160 tests (zero failed or ignored); Cargo discovered 160. Corpus: one test, zero mismatches, 2.88 seconds. CLI: 84 cases / 404 events unchanged.
- **Former numeric criteria not met in this snapshot:** 13,907/20,000 lowercase NFC spellings and 62,609/100,000 Telex and 62,633/100,000 VNI raw strings. The written grammar's conservative 18,153-spelling ceiling does not limit the number of raw method paths. The former quotas were superseded by D-027.
- **Baseline advisory scan:** `Cargo.lock` exit 1 (three findings on `serde_json 1.0.145`); `fuzz/Cargo.lock` exit 0 (none). No dependency pins or lockfiles changed in that follow-up. See the final remediation above for the new scan results.
- Independent architecture review corroborated the canonical spelling bound. The follow-up orthography review confirmed the 18-row fixture's segmentation, hosts, byte pins and spelling count, but recommended holding `oet`, `pa` and `păng` out of the accepted positive inventory unless their written usage is better supported. The numbers above describe the tested snapshot, not an approved inventory; excluding those three would leave 13,893 lowercase NFC spellings (raw and scenario unions for that subset were not measured).
- The [follow-up integrated review](M4_EVIDENCE.md#independent-follow-up-review) found no blocking defect in the reviewed headless harness or retained evidence. It independently reproduced the spelling bound, inspected the saved gate and audit results, and recommended keeping M4 open on the unchanged corpus criteria and advisory findings. This was not a fresh workspace rerun or an acceptance decision.
- **NOT RUN in this follow-up:** fresh fuzz runs, timed benchmarks and hosted CI. Historical logs and A/B traces were inspected, not rerun. **NOT TESTED:** runtime delivery, IBus/Fcitx5, non-preedit, GTK and real desktop compatibility. No installation, service or configuration changes, commit or push.

## Original Task 04 integration evidence (2026-12-10)

The corpus and test totals in this historical section predate the [gate-closure follow-up](#historical-gate-closure-follow-up-2026-12-10); they describe a different test snapshot.

- Reverified the M3 baseline before M4 edits on Rust/Cargo `1.98.1`: format, locked offline all-target check and Clippy, debug and release all-target tests, release build, and `git diff --check` all exited 0. Both test profiles passed 138 tests (no failures or skips); the three golden replays passed 41/233, 36/148, and 7/23 cases/events, respectively (84 cases, 404 events total).
- Integrated synthetic coverage for simultaneous raw/display caps and cross-event grapheme priority, byte-exact raw restoration, tone cohort deletion, history after invalid events, mixed-case early/late Telex/VNI commands, and ordered fixture replay. The boundary, typing and CLI replay suites account for 7 tests (4 + 2 + 1), all passing. The original golden fixtures are unchanged.
- The deterministic dependency policy check exited 0 (14 reviewed product-workspace registry packages and 3 in the standalone fuzz graph). At initial integration the advisory scan was not run because the tools were absent; the follow-up above records the isolated RustSec runs. See [Dependencies](DEPENDENCIES.md). D-002 remains a release blocker.
- Initial release representative samples met the ≤10 µs core P99 target on the measured host (Telex 3.398 µs, VNI 3.287 µs). See [benchmark methodology and results](BENCHMARKS.md). These numbers exclude IPC and are not desktop or daemon evidence.
- Integrated stress: 8 targeted tests passed in each profile. The fixed seed `0x506f_6e74_6149_4d34` drove 100,000 continuous logical events (50,000 per method; 25,000 per engine), plus one reference evaluation per event. The ledger matched all 7,846 commits, including 3,992 commit-before-pass transitions. Both caps were reached on all four engines (17 display and 16 raw rollovers). The standalone release campaign (including inactive-instance snapshot checks) exited 0 in 1.27 s; `/usr/bin/time` reported peak RSS 4,484 KiB and `/proc/self/status` VmRSS at 0/25k/50k/75k/100k was 3,132/4,964/5,024/5,044/5,044 KiB. The two OS accounting paths can differ. Neither measures retained heap, and a finite run does not establish the absence of leaks.
- Coverage-guided libFuzzer + ASan completed 4,000 smoke and 1,000,000 long-campaign executions on each of the baseline and optimized core snapshots. Telex, VNI, Unicode, and mixed targets all exited 0, with no sanitizer or invariant failure reported. These are execution counts, not unique inputs. Seed, toolchain, duration and coverage are in [the fuzz guide](../fuzz/README.md).
- The frozen [authored corpus](../tests/fixtures/corpus/README.md) passed on the M4 checkout (`--release --locked --offline --test engine_m4_corpus -- --nocapture`, exit 0, 2.54 s, zero mismatches): 2,946 skeletons, 13,804 distinct lowercase NFC spellings and 27,608 case-sensitive NFC spellings. Telex/VNI respectively checked 199,880/199,976 distinct input/options scenarios, 49,530/49,554 distinct raw sequences, and 1,113,200/1,113,856 logical events. The runner separately reports 96 Telex scenario exclusions for literal `oo` stems. This snapshot did not meet the former numeric goals; see D-027 for the current criterion.
- The ASCII alphanumeric boundary fast path is the only production-source change in M4. Exact differential comparison against M3 matched 100,000 full transitions and resulting snapshots. Same-host paired release runs put Telex P99 at 3.286 → 3.147 µs and VNI at 3.229 → 3.040 µs (median of three run percentiles); the 257-event stream P99 was 1,257.550 → 353.784 µs. This is not a claim that every micro-operation improved. See [benchmarks](BENCHMARKS.md).

### Task 04 local quality commands

Rust/Cargo `1.98.1`, Linux x86_64, `CARGO_NET_OFFLINE=true`. The test runs below used the frozen corpus bytes. Counts include the 17 new M4 Cargo tests, not generated cases or executions.

| Command | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Format passed |
| `cargo check --workspace --all-targets` | 0 | Also passed with `--locked --offline` |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | Also passed with `--locked --offline` |
| `cargo test --workspace --all-targets` | 0 | 155 passed, 0 failed, 0 ignored; same with `--locked --offline` |
| `cargo test --workspace --all-targets --release` | 0 | 155 passed, 0 failed, 0 ignored; same with `--locked --offline` |
| `cargo build --workspace --release` | 0 | Also passed with `--locked --offline` |
| `cargo test --workspace --locked --offline` | 0 | 155 passed, 0 failed, 0 ignored |
| `cargo test --workspace --all-targets --locked --offline -- --list` | 0 | 155 discovered |
| `git diff --check` | 0 | Tracked diff passed; separate whitespace check passed for 18 untracked M4 files |
| Three locked offline CLI replays | 0 each | 84 cases / 404 events; existing fixtures unchanged |

### Independent Task 04 review

The integrated review found no blocking implementation issues. The lead reproduced a weak corpus guard: a scratch fixture reduced from 2,946 to 2,200 rows still passed (exit 0). With the FNV-1a byte fingerprint, length and exact count assertions, the truncated fixture now fails (exit 101) and the unchanged corpus passes (exit 0), with zero oracle mismatches. The CLI replay test also tolerates a scratch directory left by a previous run with a reused PID. The fuzz and benchmark guides now distinguish the measured snapshots, retained evidence and CPU affinity used for each run.

The focused independent re-review confirmed the corpus pins and replay cleanup, corroborated the baseline fuzz logs, and found no new blockers. The lead verified the optimized campaign logs against the matching local source snapshot; those logs are not shipped in the repository, and the reviewer did not reproduce the optimized campaign. After the fixes, the lead reran formatting, locked offline workspace all-target check and Clippy, all-target debug and release tests (155 passed, 0 failed, 0 ignored in each profile), release build, targeted corpus and M4 replay tests, and `git diff --check`. All exited 0.

### Original Task 04 acceptance status and outstanding gates

| Criterion | Status | Evidence or limit |
|---|---|---|
| Baseline and workspace checks | PASS | M3: 138 tests per profile; M4: 155 per profile |
| Independent corpus and generated transitions | PASS for tested data | Zero mismatches; no dictionary or coverage-completeness claim |
| Expanded corpus targets | NOT MET | 13,804 lowercase NFC; 49,530/49,554 distinct raw sequences |
| Properties, regressions, replay and core stress | PASS | 100,000 logical stress events, 4 engines, both caps; byte and delivery assertions |
| Coverage-guided campaign | PASS | Four targets; 1,000,000 long executions plus 4,000 smoke per snapshot; no sanitizer or invariant failure reported |
| Representative core P99 ≤10 µs | PASS on measured host | No IPC or desktop measurements; allocations not counted |
| Dependency policy and license metadata | PASS for local review | Locked offline allowlist; D-002 still blocks release |
| Known advisory scan | HISTORICAL | Workspace exit 1 (three findings), standalone fuzz exit 0; superseded by the refreshed scans at the top of this page |
| Independent integrated review | PASS for reviewed scope | Initial review and focused re-review complete; no blocking findings |
| Hosted CI | NOT RUN | Local checks only |
| Runtime delivery, non-preedit, IME adapters, desktop | NOT TESTED | Out of scope |

M4 remained open at this historical checkpoint. See the current headless result above. No M4 commit, push, or M5 work.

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

- **Historical Task 01 limits — NOT RUN:** GitHub-hosted CI, benchmarks, fuzz campaigns, and dependency advisory audit. See the Task 04 evidence above for current benchmark and fuzz results. Dependency provenance review is not release clearance.
- **Historical Task 01 limits:** its tests did not exercise orthography, Telex/VNI, runtime delivery, IBus, non-preedit, or the real desktop compatibility matrix. No IME was installed or activated, no system input defaults or services were changed, and no changes were committed or pushed.
- **Release blocker:** no project license was selected or added; MIT remains a proposal that requires maintainer approval.
- **Current gate:** Task 04 — see the current headless result at the top of this page. Do not use a core or tone-target result as proof that runtime delivery is safe.
