# M4 final gate evidence

## Baseline and current graph

The live uncommitted M4 checkout is over `9f6fd48424e1829a00c80b4a7b49955c5e71f84d`. On December 11, reading the retained December 10 results reproduced 22 command exit lines with status 0, 160 passed/0 failed/0 ignored in each of the five workspace test profiles, and the original and supplemental TSV SHA-256 pins. This was evidence inspection, not a rerun on the former lock. The spelling ceiling was rerun (`python3 -I tools/m4-spelling-bound.py`, exit 0): 18,153; it bounds the contract's canonical spellings, not the language, raw input, or the exact independently supported inventory. [D-027](DECISIONS.md#m4--final-gate-criteria-and-remediation-2026-12-11) supersedes the quotas.

Current product lock SHA-256: `a520e1b188f21d7051a1116f92541fd333ed2be2150d737959df82e006ff1fda`; current and historical fuzz lock SHA-256: `8e942a195e5ec8d6c47f1a1391d8f4d3e2420b54b87d02819fb8f6c3553ab5c0`. `serde_json` resolves to 1.0.157 and `zmij` 1.0.23 replaces `ryu` 1.0.23; parsing the old and new locks confirmed every other package record is identical. The [fresh audits](DEPENDENCIES.md#m4-final-remediation--2026-12-11) and the locked metadata are in local `target/m4-final/`. Production Rust source is unchanged from the prior M4 candidate. Core source matches the previously measured optimized core (`diff -qr`, exit 0); the prior optimized `engine.rs` SHA-256 is `234b952a115c5bc47efb27b458e4977267a468ed7309fb3738dff43ff27a1d98`. No JSON library is in the core's normal graph or fuzz graph. The old and current fuzz scripts, sources, manifest and lock are byte-identical (`cmp`, exit 0 each).

## Fresh JSON and integrity checks

`cargo test -p ponta-cli --locked --offline --test replay_m4` first exited 101 on a test-only fixed-array type mismatch; annotating the inputs as slices corrected the test compilation. The rerun exited 0: two tests passed, including serialization and deserialization, valid ordered replay, mismatch detection, truncated and trailing JSON, field type rejection, invalid UTF-8 and unsupported schema rejection. Invalid input must exit 1 with empty stdout and exactly a sanitized diagnostic. There was no production replay change and no security exploit rehearsal.

`CARGO_NET_OFFLINE=true python3 -I target/m4-closure/check-mutations.py` reran corpus integrity in a disposable copy of the patched graph (`target/m4-closure/integrity-0ga7cywt`; summary `target/m4-final/integrity.log`). Truncation and a same-length host mutation each failed the expected byte pin in both fixtures (four exit 101 controls); restoring the copies exited 0. The driver exited 0. The live TSVs are unchanged.

## Patched-graph workspace checks before new coverage tests

`bash target/m4-final/run-gates.sh` (exit 0, 25 commands) recorded each invocation and its exit in `target/m4-final/gates.QqzFX9s2/`; `status.log` also records every exit. The `snapshot.sha256` manifest identifies its code, test fixtures and locks (manifest SHA-256 `37794f0557a236d662c9a33c2145e62ef5dc8c15f77796c74ffc1e0b5d2dd4d0`). This run includes the JSON regression and the frozen corpus and predates any new standalone coverage tests. Rust/Cargo 1.98.1, `CARGO_NET_OFFLINE=true`, using the isolated Cargo cache.

| Check | Result |
|---|---|
| `rustc --version`, `cargo --version`, `cargo fmt --all -- --check` | Exit 0 each |
| `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace --release` | Exit 0 each, also with `--locked --offline` |
| `cargo test --workspace --all-targets` in debug and release | Exit 0 in each profile, exact and `--locked --offline`: 161 passed, zero failed or ignored per run |
| `cargo test --workspace --locked --offline` and all-target discovery with `-- --list` | Exit 0 each: 161 passed in default run; 161 discovered |
| Targeted release `engine_m3_properties` and `orthography_invariants`; `engine_m4_stress`; `engine_m4_corpus` | Exit 0 each: 19, 8 and 1 Cargo tests, respectively |
| `replay_m4`; three golden CLI replays | Exit 0 each: 2 JSON tests; 84 cases / 404 events (41/233, 36/148, 7/23) |
| Dependency policy, spelling bound, `git diff --check` | Exit 0 each |

The corpus replay rechecked 13,907 lowercase NFC spellings, 62,609/62,633 distinct Telex/VNI raw strings and 214,336/214,432 settings-aware scenarios, with no mismatch. It includes the 18-row supplement as tested, not a claim that its three held rows are supported positives. The stress target executed 100,000 logical events (seed `0x506f_6e74_6149_4d34`) with 7,846 ledger-matched commits, including 3,992 before pass-through, and 17 display/16 raw rollovers. No loss or duplication was observed in those transition and ledger checks; they do not exercise runtime delivery. Rechecking the [retained M3–M4 transition traces](M4_EVIDENCE.md#historical-ab-and-stress) with `cmp` exited 0 (100,000 matching lines, 30,885,589 bytes, SHA-256 `a298a15791b2ba1c53d53cfb5f77b01f16a7b612c7fc85b200af13d4b8d0d4b6`). This comparison of logs is not a fresh A/B execution.

## Fresh latency measurement

On Linux x86_64 kernel `7.3.8-300.fc45`, Intel Core i5-14400, Rust/Cargo `1.98.1`, `taskset -c 4 cargo bench -p ponta-core --bench core_m4 --locked --offline -- --measure` exited 0. The local log `target/m4-final/benchmark.log` SHA-256 is `ca1c0391a62ad2fa3933a4cae5c69a07cf44eb4fdeff3d6954647bbda450de55`. Harness SHA-256 is `92537f01136ee27324c7ee6dc18f4faf36a60301e6c565dfc12d3835ec2268ff`. The [methodology](BENCHMARKS.md) warms with 2,350 events per method and measures 20,022 representative events per method, separately from throughput or whole-stream timing.

| Method | P50 (ns) | P95 (ns) | P99 (ns) | Core P99 target |
|---|---:|---:|---:|---|
| Telex | 387 | 2,676 | 3,264 | ≤10,000 ns |
| VNI | 370 | 2,507 | 3,105 | ≤10,000 ns |

This is one fresh timed measurement, not a new A/B series or evidence of IPC, allocations, desktop performance or compatibility.

## Sanitizer evidence: fresh long and smoke runs, retained baseline

`bash <snapshot>/fuzz/build.sh` exited 0 in `target/m4-final/fuzz-snapshot.DT5ZNYah/` using Rust `1.102.0-nightly` (`4d56d8a174171b8c8cdb218d8c633e3aa280b647`), LLVM `23.1.7`, Clang `23.1.6` and the unchanged fuzz lock (`target/m4-final/fuzz-build.log`, SHA-256 `21e83b5f6e175c6c3fb45ab3b0331120442b3be4d6e7fb3a6c31605f5e21dd6b`). Running `bash <snapshot>/fuzz/run.sh 1000` exited 0. The four targets (Telex, VNI, Unicode, mixed) each logged exit 0 and 1,000 executed units, with seed `5084932`, maximum input length 128 bytes, ASan and leak detection. Log: `target/m4-final/fuzz-smoke-standalone.log`, SHA-256 `9014663cfe24c4ecc58e575d7cb522658ee0d4b3b34157f8b1f41b2665f4f4e5`. This standalone smoke accounts for 4,000 executions.

The separate `bash <snapshot>/fuzz/run.sh 250000` campaign subsequently exited 0: **1,000,000 fresh executions** across the four targets, with the same seed, length limit and sanitizers. All four logs contain `#250000 DONE`, `stat::number_of_executed_units: 250000` and the process footer `exit=0`, with no observed sanitizer or assertion failures. The build snapshot's root manifest and lock, core manifest and source, fuzz manifest and lock, and fuzz scripts and sources all match the live inputs. The summary `target/m4-final/fuzz-long.log` SHA-256 is `1d13c038eace1afbe0a138e31a99e483d22d5ed08e7e6bf582b3534a1e5d71dc`; full logs are under that snapshot's `fuzz/target/campaign.1qs8kxci/`.

| Target | Fresh executions | Wall time (s) | Fresh long log SHA-256 |
|---|---:|---:|---|
| Telex | 250,000 | 371.27 | `cb960cbdac65b99674a0b758457ed3d662c265e521acbd82e3e886fe3156e7bc` |
| VNI | 250,000 | 370.85 | `eea5357c2bfc0aa38c4ad13f488403c207aa9b3179d3adc1ffe99b57ec144065` |
| Unicode | 250,000 | 290.72 | `5af776d30618b2229124ca1ef14eaf810f5245b7278618a85001ef1c41e94f61` |
| Mixed | 250,000 | 361.60 | `249a5615d041600a5f6072708bf8938c2ebf59c3802052b3dc45654a20eb6acf` |

A post-campaign `bash <snapshot>/fuzz/run.sh 1000` also exited 0, with a separate 4,000 executions and no reported sanitizer or assertion failures (`target/m4-final/fuzz-smoke.log`, SHA-256 `446045d77ffbecfc681bd89bc575d57179b8d6b44d541ef6b184748dbd37b96e`). Counts are executions, not unique inputs.

The [retained December 10 optimized campaign](M4_EVIDENCE.md) was inspected again against its logs and source snapshot. Verified log copies are in `target/m4-final/retained-fuzz.7eDs1RXL/`. Each log contains both `#250000 DONE` and `stat::number_of_executed_units: 250000`, with exit 0 and no reported sanitizer or assertion failure. This gives **1,000,000 retained executions**, under byte-identical production core source, fuzz harness and fuzz lock, without the workspace JSON dependency. The root and fuzz manifests also match the retained snapshot; the core manifest differs only in its development JSON pin and bench registration. The rebuilt smoke binary reported 24,759 instrumentation counters versus 24,755 in the retained logs; this comparison establishes source and fuzz graph equivalence, not byte-identical instrumented binaries or identical sampled paths.

| Target | Retained optimized log SHA-256 |
|---|---|
| Telex | `ab1e0b49464eced354f13bdad669b4a39933e76e90e6772b20104b70695ee178` |
| VNI | `65e93cc6fb9159365e113e8e191ee37178f5402d9eb7e24794af04b6083cddd6` |
| Unicode | `145be8463c2bb7f9e897d9bfb166b736c47e7e9272e377889e9849356e3319a4` |
| Mixed | `29e2915c7eadd100dabfc942c01222315985c555522f16118ebfbc342df3fac0` |

## Independent remediation review

The read-only review corroborated the minimal lock delta, metadata and enabled features, the fresh RustSec reports, the CLI fixtures and sanitized errors, and the saved pre-matrix verification results. It found no blocker within that scope. It did **not** review an integrated rule matrix or rerun the tests. It flagged that the initial workspace runner silently skipped absent coverage targets and that `git diff --check` does not inspect new untracked files. The final runner now requires both coverage targets and both matrix documents before taking its source snapshot. Its missing-artifact control exited 2 before running any workspace commands. This was a check of the guard, not a final gate run. `python3 -I target/m4-final/check-docs.py` exited 0 for the pre-matrix checkpoint: 13 documents' local link destinations, 24 untracked M4 text files' whitespace, the tracked diff and the empty index.

## Live input-matrix integration

The [Telex/VNI input matrix](M4_INPUT_MATRIX.md) is integrated. Its initial QA snapshot passed 18 targeted tests in a disposable copy. The lead added the imported-horn identity and multi-effect removal Undo traces for both methods. The first live run exited 101 because the new Undo oracle incorrectly treated a literal append as an operation; the accepted history contract requires the later literal key to survive. After correcting that new test expectation against the contract, `cargo test -p ponta-core --release --locked --offline --test input_m4_coverage` exited 0: 20 passed, zero failed or ignored. No production code or existing fixture changed. This targeted run is not the post-integration workspace gate.

The scoped independent input review resolved test and golden fixture IDs, sampled actual values against the written contracts, verified byte-exact independent trace assertions, checked corpus and glyph pins, reconciled the fresh and retained fuzz logs separately, and verified the missing-artifact guard. No blocking issue was found in the reviewed Telex/VNI scope. This is not sign-off on the outstanding orthography obligations or the final integrated gate. Reviewed SHA-256: `a5fffb1a0f3a170411548a7a495516a85e0a67d9fbb768bfc9dc46eaf29e0c0f` (input matrix) and `73a22384925b11ced3bf0c6908c06dd163b95f37dc1805dd0d3c438952bda2d5` (input tests). The reviewer inspected the run logs rather than rerunning the workspace or fuzz campaigns.

## Orthography integration and inventory comparison

The [orthography matrix](M4_ORTHOGRAPHY_MATRIX.md) compares the independently authored rule envelope with the original and supplemental TSVs. `python3 -I tools/m4-compare-spellings.py --list` exited 0 with Unicode 17.0.0. The saved full listing `target/m4-final/spelling-sets.tsv` has SHA-256 `caa4e11ca9c8cb3c24c3f9e60becbcb13d8f3cbcc99168f80e5e15b638eef291`. At skeleton level: 3,136 envelope, 2,964 corpus, 172 envelope-only, zero corpus-only. Expanding both policies and legal tones gave 14,636 envelope forms, 13,907 corpus forms, 729 envelope-only, and zero corpus-only. The regression-only rows `oet`, `pa`, `păng` are unchanged; without them the tested subset has 13,893 forms. This is not an assertion that the envelope or that subset is the exact valid inventory. The next orthography review should classify candidates from written rules or independently reviewed examples, record an explicit disposition for the held rows, and test paired accepted and rejected/literal neighbors against the product rather than counting an omission from the oracle as a rejection by the analyzer.

The first integrated invocation (`target/m4-final/integrated.umorvIjF/`, run logs `target/m4-final/gates.iI8bsTfP/`) recorded all 27 commands exiting 0, but the wrapper itself exited 1 as designed: its before/after comparison detected the orthography document edit and the addition of the spelling reporter during the run. Rust code, manifests, locks and fixtures had no drift. That run is not the final snapshot verification.

## Frozen integrated workspace checks

`bash target/m4-final/verify-integrated.sh` exited 0 on the first frozen run (`integrated.KPm3wSln/`, logs `gates.QkqkrQFf/` under `target/m4-final/`). Its manifest SHA-256 was `412f90a2af6a79034c151c8137e150ecea81d0bad4cf45a6ad554d50dffef41a`. The sole change to its pinned inputs before the next run was a prose correction in the orthography ledger, not a change to Rust, fixtures, tools or locks.

The wrapper then ran again and exited 0 (`integrated.nJNCU88x/`, logs `gates.DdbxyhpU/`; before/after manifest SHA-256 `c35ce6332990320916ca7c20812655ab5575c630e1aefb542aca22f80788a0c2`). Both runs had 28 successful commands and 212 passing tests per full profile.

After independent review and editorial corrections to the matrix, `bash -n target/m4-final/verify-integrated.sh` and `bash target/m4-final/verify-integrated.sh` exited 0. The final run extended the before/after input manifest to 70 paths, including gate criteria and the local verification scripts. `cmp` confirmed identical manifests in `target/m4-final/integrated.lWdhC3hz/` (SHA-256 `1352b73e9de9367d32c1b07a4d0f147d244bf4974f3b2d2a54beb6a63b08f595`), and `sha256sum --quiet -c` verified those paths against the live checkout. Relative to the second run, 14 paths were added to the manifest; of the existing paths, only the orthography ledger prose changed. The final 28 command logs and matching exit footers are in `target/m4-final/gates.j39kaTgx/`; all exited 0. The wrapper also verified local link destinations in 15 docs, whitespace in 30 untracked text files and the empty index. Rust/Cargo 1.98.1, `CARGO_NET_OFFLINE=true`.

| Command group | Exit and result |
|---|---|
| `rustc --version`, `cargo --version`, `cargo fmt --all -- --check` | 0 each |
| Workspace all-target `cargo check` and `cargo clippy` with `-D warnings`; workspace `cargo build --release` | 0 each, also with `--locked --offline` |
| `cargo test --workspace --all-targets` in debug and release, each with and without `--locked --offline`; `cargo test --workspace --locked --offline` | Five runs, exit 0 each; **212 passed, zero failed or ignored per run** |
| `cargo test --workspace --all-targets --locked --offline -- --list` | 0; 212 discovered |
| Locked offline release corpus, M3 properties and orthography invariants, stress | 0 each; 1, 19 and 8 tests, respectively |
| Locked offline CLI replay tests and three golden replays | 0 each; 2 JSON replay tests and 84 golden cases / 404 events |
| Locked offline release `orthography_m4_coverage` and `input_m4_coverage` | 0 each; 31 and 20 passed, respectively; zero failed or ignored |
| Dependency policy, canonical spelling bound, independent spelling comparison and `git diff --check` | 0 each; a successful comparison measures the set differences, not exact inventory coverage |

## Independent orthography review

The reviewer independently reconstructed the envelope and corpus counts, both set differences, the host comparisons and the 172-skeleton family breakdown, without using analyzer output as the oracle. They confirmed the fixture pins and inspected the first frozen run's command logs; they did not rerun Cargo, RustSec, fuzz or the benchmark. The executable orthography suite they reviewed has SHA-256 `79d4c24594e5609319691a7543964fa4473f75561d367e577e8e30be328b0e66`.

The review blocks M4 on two substantive criteria. The candidate envelope and the unclassified differences do not establish the exact independently supported inventory, and several restriction families have only membership exclusions, not product-level negative or literal assertions. For example, F1 excludes `bưm/bưn/bưp` from the envelope without asserting product rejection, and the named F2 test has no paired negative. An existing product-level rejection in another family is not evidence for these missing cases. Neither the 172 envelope-only skeletons nor the three held rows are promoted to accepted coverage by this review.

The review also flagged a narrow manifest: the older runner pinned the matrices but not the acceptance documents. The lead expanded it to include the task, specification, rule and decision documents and the local check scripts, and verified the expanded snapshot in the final run above. Status and evidence reports are outputs and remain outside that input manifest. The matrix was corrected to distinguish analyzer assertions from envelope-only assertions and to describe the `gi` and `qu` scope accurately; no executable test, source, lock or fixture changed in that correction.

## Gate boundary

| Criterion | Evidence at the integrated checkpoint |
|---|---|
| Dependency remediation and refreshed RustSec scan | Satisfied for the scanned lockfiles; scoped independent review found no blocker |
| Regressions and input preservation | Patched-graph tests, corpus replay and stress passed in the exercised headless scope; no runtime delivery tests |
| Stress and representative core latency | 100,000 fresh logical stress events; both fresh per-method P99 values below 10 µs |
| Fuzz | 1,000,000 fresh executions plus two separate 4,000-execution smoke runs; the retained 1,000,000 are separate historical evidence |
| Independent spelling inventory | **OPEN:** the measured envelope is not the exact inventory; the 172 envelope-only skeletons are not fully classified |
| Orthography restriction coverage | **OPEN:** green oracle-membership assertions do not establish that the product rejects or preserves a negative neighbor for each mandatory restriction |
| Telex/VNI rule coverage | 20 targeted tests passed and scoped review found no blocker; orthography rows in that ledger are not sign-off on the spelling inventory |
| Integrated local quality gates | 28 commands exited 0 on the frozen snapshot; 212 tests passed per full profile |
| Independent review of integrated matrices | Complete; input review found no blocker, orthography review corroborated the measurements and blocked acceptance on the two coverage criteria above |

M4 remains **OPEN** at this checkpoint. Hosted CI and `cargo deny` were not run for this closure. Runtime delivery, IBus/Fcitx5, non-preedit, GTK and real desktop compatibility were not tested. No release clearance: D-002 remains open.

## Orthography closure

The maintainer accepted the previous dependency remediation, Telex/VNI coverage, workspace, stress, fuzz and timing evidence within the scope above. This follow-up addresses only spelling inventory and product-level counterexamples. The prior 212-test run is a baseline, not a new result. The theoretical upper bound (18,153) and the candidate envelope (14,636) are neither a spelling target nor a normative grammar.

The two original TSVs remain frozen. Their union contains 13,907 lowercase NFC forms; `oet` contributes two checked forms and `pa`/`păng` contribute six ordinary forms each. All 14 are members of the candidate envelope, but are regression-only. Removing them from positive accounting gives 13,893 forms, raises the envelope-only difference from 729 to 743, and does not add any corpus-only form. These differences are candidate accounting, not the independently confirmed expected-valid differences.

The independent baseline review reconstructed those differences directly from the three TSVs under CPython Unicode 17.0.0, including matching A/B hosts and checked-coda classifications for all common rows. It did not use the product analyzer to build the sets. The architecture check found that D-025 freezes an editorial test scope, not a complete table of permitted written combinations. Missing corpus cells, including the `ư` + `m/n/p` exclusions, are not general rejection rules. Product observations and text-preservation assertions therefore cannot settle the missing spelling policy. New normative restrictions require maintainer review; no acceptance criterion changes in this follow-up.

### Classified gaps and expected-valid comparison

The [classification ledger](M4_ORTHOGRAPHY_CLASSIFICATION.md) records all 172 gap skeletons and 729 exact NFC forms: **0 VALID, 0 INVALID, 729 AMBIGUOUS**. The three held skeletons / 14 forms remain separate. Independent review rejected the initial proposal to promote 11 onsetless open skeletons / 66 forms: `uây` and `uôi` both meet the proposed condition of a listed open rime with empty onset and no coda, but the rule gave them different treatment. Listing components independently does not decide the combination. No proposed form is counted as a new positive. The classified target checks byte-exact VNI NFD `RestoreRaw` in both validation modes for all 743 forms; no parser or ordinary Commit verdict is inferred.

**Exact expected-valid − corpus and corpus − exact expected-valid: undetermined in both directions.** The non-held corpus remains 2,961 skeletons / 13,893 forms. Zero gap forms were independently established as missing positives, which does not mean no valid form is missing. The 14 held forms are outside positive accounting, not established invalids. The bounded production probe also reports 297 complete and 684 prefix cases outside the envelope, including eight previously documented complete over-acceptances; this is observed divergence, not an oracle or proof that the envelope omits no mandatory group. No exact valid inventory can be certified from these sets.

The initial disposable-copy mutation check exposed a tool-path defect: `--fixtures` selected the reference files but `--check` still compared the live ledger (wrongly exiting 0 after a scratch mutation; harness exit 1). The tool now uses the selected directory for the ledger too and compares UTF-8 bytes, not newline-normalized text. In the rerun, unchanged scratch copies and restored copies exited 0; same-length ledger mutation, LF-to-CRLF mutation, and truncation of a pinned original input each exited 1 as expected. No original fixture was modified.

### Classified workspace checkpoint

An interim run (`target/m4-final/gates.J4sQZTUg/`) executed the 28 workspace commands listed above on the classified checkout before integrating any new paired tests. All exited 0. The five full profiles each passed 213 tests, zero failed or ignored; Cargo discovered 213. The separate corpus, property/invariant, stress, replay JSON, historical orthography and input targets passed 1, 19, 8, 2, 31 and 20 tests respectively. This was not the final paired or frozen identities check.

The first paired wrapper run (`target/m4-final/orthography.FXnWkF4S/`, workspace `target/m4-final/gates.eQM8n3Tz/`) passed all 28 workspace commands and all outer checks except the snapshot comparison. Each full profile ran 221 tests, zero failed or ignored. The wrapper exited 1 as intended because the classification guide was edited during the run to clarify the scope of the `form` and `product_test` fields. That file was the only manifest difference; no source, test, fixture, dependency or configuration moved. A separate frozen run is the acceptance evidence.

### Product-level counterexamples

- **F1 — execution gap addressed; coda rule remains open.** The public analyzer observed `CompleteValid` for `bưm/bưn` and `Invalid` for `bưp/bứp/bựp`. These are not a source for expected spelling. The written checked-tone rule independently forbids `CompleteValid` for unmarked `bưp`; `búp` versus `bup` is a licensed `u+p` control. The test types `buwm/buwn/buwp` and `bu7m/bu7n/bu7p`, verifies composition and each raw prefix, then separately exercises `RestoreRaw`, explicit Commit and boundary `PassThrough`. Unmarked `bưp` commits raw in strict mode and rendered text in free mode. The strict `m/n` commit check is conditional on the actual parser status: it verifies integration, not normative `ư+m/n` licensing. All three restore their raw input exactly in both modes.
- **F2 — direct paired tests.** `mía/múa/mứa` have first-vowel hosts under both placement policies; adding ordinary `n` produces `mían/múan/mứan`, which have `Invalid` status, no structure and no strict host. Keeping the coda and acute tone but using the written closed nucleus gives `miến/muốn/mướn`, with second-vowel hosts. All nine spellings also run as Telex and VNI traces under both A/B and strict/free. Invalid composition keeps its already supplied tone, resolves to exact raw in strict mode and to rendered text in free mode, and restores exact raw on request. Space passes through separately. Neither rejecting structure nor reaching a boundary silently discards the owned unit.
- **Other families.** The [matrix](M4_ORTHOGRAPHY_MATRIX.md#product-checks-and-remaining-restriction-gaps) names the executed parser and engine checks, scope and outstanding restrictions for every family. An early draft asserted `Invalid` for `uyêm`; the paired target exited 101 (7 passed, 1 failed) because the product returned `CompleteValid`. The narrow envelope's `uyê+n/t` rows are not an independently approved complete allowlist. The unsupported expectation was withdrawn, not converted into an accepted positive or used as a production-change trigger. The exact `uyê` coda policy stays open; the finished test checks a known `uyê` control, checked-tone boundary, and malformed extra consonant separately. No historical expectation changed.

### Continuity of accepted measurements

The closure continuity check compares files against the accepted 70-path manifest and compares the core/fuzz build inputs byte-for-byte against the actual fuzz snapshot. It resolves both normal dependency graphs with `--locked --offline` and compares the result after stripping local package paths only. The check separately verifies the hashes, counts and successful terminations of the four long-campaign logs and the two smoke reports, the benchmark log and its P99 values, and the two audit reports and lockfile fingerprints. This check does not run fuzzing, measure latency or refresh the advisories.

The final continuity check exited 0: 17 production paths, 6 fuzz paths, 10 legacy-input paths, and 1 benchmark harness matched the accepted snapshot. Twenty inputs also matched the actual fuzz campaign snapshot. No production code, dependencies, original fixture expectations, or benchmark/fuzz inputs changed in the follow-up. The accepted 1,000,000 ASan executions, two separate 4,000-execution smokes, measured core P99 (3,264 ns Telex / 3,105 ns VNI), and both clean RustSec reports remain applicable in their original scope. None was rerun in this follow-up. `--all-targets` ran the benchmark executable's check path, not a new timed measurement. The stress suite was run afresh as reported below.

### Final frozen workspace and closure verification

`bash target/m4-final/verify-orthography-closure.sh` exited **0** on Rust/Cargo `1.98.1` with `CARGO_NET_OFFLINE=true` and the isolated Cargo cache. Log directory: `target/m4-final/orthography.ht0jTGGh/`; the 28 workspace invocations and their exit codes are in `target/m4-final/gates.buWHEL5F/`. The 77-path before/after manifests matched (`cmp`, exit 0); `sha256sum --quiet -c` also verified the tested inputs against the live checkout (exit 0). Manifest SHA-256: `2510da7818634d5108cc58da2c0808daeb293e01f1d78016a69b66d975856cbe`. Status and final evidence are outputs rather than hashed inputs. The input manifest covers the production sources, dependency/toolchain pins, tests, fixtures, local tools, and core acceptance and rule documents.

| Check | Exit and observed result |
|---|---|
| `rustc --version`; `cargo --version`; `cargo fmt --all -- --check` | 0 each |
| `cargo check --workspace --all-targets`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo build --workspace --release` | 0 each, also with `--locked --offline` |
| `cargo test --workspace --all-targets` and `cargo test --workspace --all-targets --release` (exact and locked/offline); `cargo test --workspace --locked --offline` | Five invocations, exit 0 each, **221 passed / 0 failed / 0 ignored** per invocation |
| `cargo test --workspace --all-targets --locked --offline -- --list` and discovery cross-check | 0 each; 221 named tests found and executed, including the 9 new orthography tests |
| Locked offline release `orthography_m4_paired`, `orthography_m4_classified`, `orthography_m2` + `orthography_invariants` | 0 each; **8**, **1**, and **24** passed respectively. Classified preservation covers 743 inputs in each of two modes, 1,486 restoration traces. |
| Locked offline release `orthography_m4_coverage`, `input_m4_coverage`, `engine_m3_properties` + `orthography_invariants` | 0 each; 31, 20, and 19 passed respectively; targeted totals include tests also counted in the full workspace runs |
| Locked offline release `engine_m4_corpus` | 0; 1 passed, 2,964 replayed skeletons / 13,907 lowercase NFC forms including held rows, zero mismatches, 2.98 s |
| Locked offline release `engine_m4_stress` | 0; 8 passed, 100,000 logical events, four engines, seed `0x506f_6e74_6149_4d34`; 7,846 ledger-matched commits (3,992 before separate pass-through); 17 display/16 raw rollovers; 1.08 s |
| Locked offline `replay_m4` and the three unchanged golden replays | 0 each; 2 CLI tests, 84 golden cases / 404 events |
| `python3 -I tools/check-dependency-policy.py`; `python3 -I tools/m4-spelling-bound.py`; `python3 -I tools/m4-compare-spellings.py`; `python3 -I tools/m4-classify-orthography.py --check` and exact membership check | 0 each; 18,153 ceiling, exact gap/held census reproduced; does not prove completeness |
| `git diff --check`, local documentation/whitespace hygiene and input continuity | 0 each; checked local link destinations in 17 documents, 35 untracked text files, and the empty index |

**NOT RUN:** hosted CI, `cargo deny`, new fuzz executions, new timed benchmarks and new advisory scans. **NOT TESTED:** runtime delivery, IBus/Fcitx5, non-preedit, GTK and real desktop compatibility. D-002 remains a release blocker. No M5 work, system changes, stage, commit or push.

### Final independent review and gate decision

`ponta-reviewer` independently expanded the three pinned TSVs using CPython Unicode 17.0.0, verified both candidate/corpus directions and compared every `(skeleton, NFC form)` in the live classification ledger. They reproduced 3,136/14,636 envelope skeletons/forms, 2,964/13,907 frozen replay, 172/729 envelope-only and zero corpus-only. With the three held rows removed, they reproduced 2,961/13,893 non-held and 175/743 envelope-only, still zero in the reverse direction. They confirmed the all-ambiguous disposition and that neither the corpus nor the envelope can supply the exact expected-valid comparison. The rules specialist independently reached the same 0/0/729 result without deriving expectations from the analyzer.

The reviewer independently ran `cargo test -p ponta-core --release --locked --offline --test orthography_m4_classified --test orthography_m4_paired -- --nocapture` (exit 0, 1 + 8 passed, 0 failed or ignored), verified the 28 workspace and 12 wrapper exits and per-profile test counts from the final logs, and checked the final 77-path manifest against the live tree. They did not rerun the whole workspace, fuzz, benchmark or RustSec. Separate verdicts:

- **F1 partially addressed, still blocking:** execution and text preservation now verified, but the `ư+m/n/p` product licensing restriction is not independently determined. The conditional strict `m/n` commit checks cannot identify an incorrectly permissive parser; a fixed expectation must follow a reviewed rule. Include the legal-tone `bứp/bựp` cases when that rule is specified.
- **F2 resolved:** the paired `ia/ua/ưa` + `n` negative and licensed closed controls isolate the written restriction. The tests check public analyzer and engine behavior with independently authored expectations.
- **Remaining families and completeness still blocking:** local pairs are valid for the asserted contrasts, but gaps in the matrix are real missing licensing evidence. A checked-tone boundary or extra-coda rejection cannot establish a narrower coda allowlist. The reviewer confirmed that observing `uyêm` as `CompleteValid` neither establishes a defect under the current written contract nor licenses it for the positive corpus.

**M4 remains OPEN.** The green local harness and retained D-028 evidence do not fulfill D-027's exact inventory and mandatory paired restriction requirements. No production edits or change to accepted rules or criteria was needed; no regression-only spelling was counted as accepted.

### Decisions needed for closure

This subsection records the pre-D-029 review; the horned-`ư` item below has since been decided in [D-029](DECISIONS.md#m4--orthography-profile-2026-12-11).

1. **Monophthong endings:** adopt an independently sourced `ư` coda rule. In particular, decide whether `m`, `n`, and `p` are licensed individually. Licensing `m`/`n` admits the six tones for each eligible ordinary cell; excluding them requires a separately sourced restriction and a literal-preservation test. Licensing `p` would allow only acute or dot below to complete the cell; excluding it would make a legal checked tone insufficient. The architecture probe observed `CompleteValid` for `bưm` and `bưn`, and `Invalid` for `bưp`. Those are reported observations, not newly approved expectations.
2. **Written licensing boundary:** settle the unresolved onset × nucleus × coda cells, notably the `gi` and reserved-`u` `qu` paths and `uy`/`uyê` families. A closed, source-backed table or equivalent set of generative rules can specify supported combinations. The maintainer can choose a narrower documented support scope with explicit exceptions or a broader independently sourced grammar. Either option must settle inclusion and exclusion explicitly, including possible in-scope forms outside the envelope. Neither a cross product of examples nor the production parser can make that choice.
3. **Regression-only cases:** keep `oet`, `pa` and `păng` in the frozen replay fixtures. Promote one to spelling coverage only with independent rule evidence and a reviewed scope decision; promotion is not needed to retain the regression checks.

## V1 profile closure

[D-029](DECISIONS.md#m4--orthography-profile-2026-12-11) separates structural validity, lexical attestation and raw text preservation. The approved simple-`ư` coda rule is now an independent F1 assertion rather than a branch that takes its strict-Commit expectation from the parser. `bứp/bứt` and `bựp/bực` use the same legal checked tones, `búp/bứp` isolate the horn, and `cướp` demonstrates the separate `ươp` family. The public core traces distinguish validation, rendered preedit, strict/free Commit, space pass-through and exact `RestoreRaw`, including decomposed raw input. F2's executable expectations are unchanged.

The historical envelope is unchanged: **3,136 skeletons / 14,636 forms**, frozen replay **2,964 / 13,907**, frozen non-held **2,961 / 13,893**. The three regression-only skeletons (`oet`, `pa`, `păng`) and all **14** forms remain in their original fixtures and outside positive coverage. Envelope minus frozen replay remains **172 / 729**; excluding held rows from replay gives **175 / 743**; the original reverse differences are empty. This arithmetic does not define the profile.

The maintainer's named simple-`ư` positives generate four disjoint rows (`bưm`, `bưn`, `hưm`, `ưm`) and 24 lowercase NFC forms, all outside the historical envelope and all replayed. Across methods, this lane checks 384 scenarios, 96 distinct raw strings and 1,760 events **per method**, with zero mismatches. It excludes no historical fixtures. The set comparison checks distinct canonical forms and agreement on segmentation/hosts of common skeletons. `--partial` is explicitly diagnostic: zero missing forms for a partial supported slice never proves totality.

### Independently reviewed D-029 intermediate checkpoint

The wrapper `bash target/m4-final/verify-v1-profile.sh tests/fixtures/corpus/m4-v1-horn.tsv --additions tests/fixtures/corpus/m4-v1-horn.tsv --partial` exited 0. Its 11 recorded stages exited 0 in `target/m4-final/profile.HZKKgiGD/status.log`; the 82-path before/after manifest was identical, SHA-256 `c50e590e79af8771dd09bc8b269bb900e583dcf47d167705f09b81ebc2fc63b3`. The inner workspace run is `target/m4-final/gates.LeErxmK3`: all 28 commands exited 0, 222 tests were discovered, and all five full profiles passed 222 / failed 0 / ignored 0. The corpus ran both historical and new horn tests; golden replay remained 84 cases / 404 events. This snapshot predates the diagnostic label clarification in the comparator and any subsequent profile/test additions; it is not final profile evidence.

The read-only `ponta-reviewer` independently reconstructed both historical comparisons and all 24 new forms without calling production APIs to select expectations. They independently reran `cargo test --manifest-path "$PWD/Cargo.toml" --target-dir "$PWD/target/m4-final/independent-d029-cargo" -p ponta-core --release --locked --offline --test orthography_m4_paired --test orthography_m4_classified --test engine_m4_corpus --test engine_m4_stress -- --nocapture`, with the isolated cached Cargo home: exit 0, 19 passed (8 + 1 + 2 + 8), none failed or ignored. They verified the frozen full-run receipts rather than rerunning all workspace commands.

Separate review verdicts: **F1 resolved for D-029/U-HORN; F2 remains resolved; inventory completeness remains blocking.** The reviewer verified strict/free resolution, exact restoration including NFD raw, and separate space pass-through. Stress again matched 7,846 commits across 100,000 synthetic logical events; its parser-dependent reference branch is not an independent spelling oracle. The comparator without `--partial` correctly exits 1 for the four-row input. A policy-host swap in `hoa` preserves the NFC union but is detected by the common-skeleton host comparison. The partial-mode absence labels were clarified to `historical-gap-not-in-partial-input`, not an inferred negative license. No complete `VALID_IN_PROFILE` / `INVALID_BY_RULE` / `OUTSIDE_V1_PROFILE` census is claimed by this checkpoint.

The reviewer also verified continuity for 17 production paths, 6 fuzz paths, 10 legacy inputs and the benchmark harness, and 20 inputs against the actual retained campaign snapshot. Both locked dependency graphs match. The retained 1,000,000 ASan executions, two separate 4,000-execution smoke runs, P99 3.264 µs Telex / 3.105 µs VNI and two clean RustSec reports remain **reused evidence**, not new executions, measurements or scans. Hosted CI and `cargo deny` remain NOT RUN; runtime delivery, IBus/Fcitx5, non-preedit, GTK and desktop compatibility remain NOT TESTED. D-002 still blocks release.

### Reviewed QA additions and second frozen workspace checkpoint

The separate `orthography_m4_v1_pairs` target adds three independently specified public-API tests: the supported `quơ` / `quốc` anchors, reserved-`u` plus single `i` with checked `t`, and minimal `c/k`, `g/gh`, `ng/ngh` spelling contrasts. The reviewer independently ran all three successfully. Coverage is deliberately bounded: `quốc` and wrong-tone marked `qui+t` variants have analyzer assertions, not full typing traces; the unmarked `quit` trace has identical rendered and raw bytes and alone cannot distinguish strict/free resolution. The [matrix](M4_ORTHOGRAPHY_MATRIX.md#product-checks-and-remaining-restriction-gaps) records the actual API coverage rather than claiming the entire families passed.

The same wrapper command completed against the integrated QA target at `target/m4-final/profile.S7n940Wh`: **12 recorded stages exited 0**, including six comparator identity/mutation controls. The before/after manifest was identical, SHA-256 `1b5c37307766fccfc07ce4bff4ec46125bf39b1adf9e5d32f9fd236aa2a00cad`. Inner run `target/m4-final/gates.qq0e1hRf` recorded **28 commands, all exit 0**, **225 discovered**, and **225 passed / 0 failed / 0 ignored in each of five full profiles**. Targeted paired runs passed 8 + 3 tests, corpus 2, properties 19, stress 8, replay JSON 2, orthography coverage 31 and input coverage 20. All three unchanged golden replays passed **84 cases / 404 events** in total. This remains a **partial inventory comparison**, not proof of the complete V1 inventory or gate acceptance.

Continuity was freshly verified in this second checkpoint for the same 17 production, 6 fuzz, 10 legacy-input and 1 benchmark paths, all 20 actual-campaign inputs and both re-resolved locked normal dependency graphs. Fuzz, latency and RustSec results above are therefore reused, not newly executed. No production source, dependency, benchmark or fuzz input was changed by these QA additions.

### First full profile conformance

The provisional [finite written profile](ORTHOGRAPHY_PROFILE_V1.md) yields 3,262 skeletons / 15,136 lower-case NFC forms. `python3 -I tools/m4-v1-profile.py --check` checks the regenerated expected inventory and 14,636-form historical census. Under this proposal all historical envelope forms are valid, including all 729 forms absent from the frozen replay. Compared with the historical positive set, the proposal contains 301 additional skeletons / 1,243 additional forms, zero in the other direction, and no disagreements on shared segmentation or ordered hosts. With the four executed horn rows included, the remaining difference is 297 skeletons / 1,219 forms in the expected-only direction and zero in reverse. The full comparison `python3 -I tools/m4-compare-v1-profile.py tests/fixtures/corpus/m4-v1-expected.tsv --additions tests/fixtures/corpus/m4-v1-horn.tsv` accordingly exited 1. No historical held fixture is counted as prior positive evidence. These are provisional membership results, not product passes.

With the isolated cached Cargo home and `CARGO_NET_OFFLINE=true`, `cargo test -p ponta-core --release --locked --offline --test engine_m4_corpus v1_finite_profile_calls_product_for_every_independent_positive -- --nocapture` twice exited **101** (0 passed / 1 failed / 2 filtered). Receipts: `target/m4-final/v1-first-conformance.log` and `target/m4-final/v1-rime-breakdown.log`. The second run added failure diagnostics only. Counts below are failed observations, not distinct spellings:

| Written rime | Distinct stems | Analyzer | Telex traces | VNI traces |
|---|---:|---:|---:|---:|
| `oa+p` | 16 | 32 | 256 | 256 |
| `oă+p` | 16 | 32 | 512 | 512 |
| `uy+p` | 16 | 32 | 256 | 256 |
| `uâ+c` | 16 | 32 | 512 | 512 |
| Total | 64 | 128 | 1,536 | 1,536 |

The first example was `choáp`, for which the proposal expects `CompleteValid`, nucleus host 3, but the analyzer returned `Invalid`. All four mismatched cells are absent from the production medial rime coda lists. `uy+n` was not among the observed mismatches. The focused `orthography_m4_v1_pairs::checked_medial_cells_require_both_a_licensed_coda_and_tone` release run also exited 101 on `hoáp` (0 passed / 1 failed / 3 filtered; `target/m4-final/v1-checked-medial-first.log`). The full runner attempted 222,320/222,416 Telex/VNI scenarios, not passing coverage. The seven profile-generator controls and both historical/new regeneration checks exited 0.

The December 12 workspace invocation, `bash target/m4-final/run-gates.sh`, exited **1** (`target/m4-final/gates.D2SWLYlB/`). Of 28 commands, 22 exited 0 and six exited 101. Both all-target debug/release commands, their locked offline variants, and the default locked offline workspace command each stopped at the new corpus conformance test: **99 passed / 1 failed / 0 ignored per run**, out of **227 discovered** (127 not run per command). The separate release corpus command reported 2 passed (historical and horn lanes) / 1 failed (provisional profile). Toolchain, format, check, Clippy with warnings denied, release build, discovery, dependency policy, historical spelling checks and tracked whitespace all exited 0. Separate locked offline targets passed 19 property/invariant, 8 stress, 2 JSON replay, 31 historical orthography and 20 input tests. The three golden CLI replays passed 84 cases / 404 events; the fresh stress run checked 100,000 synthetic logical events with 7,846 ledger-matched commits. These results do not replace the failed full gate.

`python3 -I target/m4-final/check-orthography-continuity.py` exited 0 against the cached graphs and retained evidence. The already recorded fuzz, timing and RustSec results were not rerun. No production sources or dependency pins changed in this follow-up.

A diagnostic reverse probe called the public analyzer on 30,699 synthetic acute spellings from a finite Cartesian product of 14,580 skeletons. It found 3,571 observed complete skeletons: 373 accepted only by the analyzer and the same 64 expected-only skeletons. Local receipt: `target/m4-final/v1-reverse-probe.log`. The probe uses test candidates, not a language corpus, and only measures structural membership under acute on at least one visible vowel; it is not a complete canonical tone/host audit. The 373 were differences to adjudicate, not 373 proven invalid spellings.

### Written-anchor correction (December 12)

Independent writing references for `tuệ`, `nhuệ`, `nguệch`, `quắm` and `quạu` exposed an overly narrow initial proposal. S-RHYME lists open `uê`, `uêch` and `uênh`; these now use the regular medial onset group rather than the editorial corpus's onset subset. The reserved-`u` path includes `ă+m` and open `au`; it does not admit `quạut`. The Python anchor control failed on all five examples before the proposal edit and passes afterward. The new Rust `written_medial_anchors_survive_editorial_scope_limits` test passed independently on the unchanged core (1 passed, 4 filtered; exit 0). It checks both methods, both placement and validation policies, explicit Commit, exact restoration and separate space pass-through. The two rejected neighbors are analyzer-only in that test.

Regeneration now gives **3,303 skeletons / 15,334 lowercase NFC forms**. All historical totals stay unchanged. Expected-minus-envelope is 167 skeletons / 698 forms; expected-minus-frozen-positive is 342 / 1,441; expected-minus-tested-positive (historical plus horn lane) is 338 / 1,417. The reverse fixture difference and shared metadata mismatches are zero. The full comparator still exits 1. Its separate replay lane may account for an independently replayed held spelling without retroactively counting the historical regression as positive evidence. Do not provide `--tested-profile` for a failed replay. The nine generator controls (including a RED→GREEN CRLF mutation) and eight comparator controls all exited 0.

The same focused release conformance invocation exited 101 (0 passed / 1 failed / 2 filtered; `target/m4-final/v1-conformance-attested-anchors.log`). It attempted 225,440/225,536 Telex/VNI scenarios, 55,840/55,864 distinct raw inputs and 1,258,720/1,259,376 events, with the same 96 Telex `oo` exclusions and the same 64 stems / 3,200 mismatches above. The bounded reverse probe, with the same 14,580 stems and 30,699 acute inputs, now reports 332 accepted-only stems and the same 64 expected-only stems (`target/m4-final/v1-reverse-attested-anchors.log`). This is an audit result, not a decision to reject all 332. Final profile review and product conformance remain blocking. M4 remains **OPEN**.

### Loan and reserved-glide anchor follow-up

The [written profile](ORTHOGRAPHY_PROFILE_V1.md#authority-and-provenance) now separately cites `choòng`, `goòng`, `soóc`, `voọc`, `pê`, `pi` in `pi-a-nô`, and `quào`. Each was missing from the previous proposal (generator test exit 1 before the respective correction). The generator now applies bounded `oo`/`p` compatibility and adds open `ao` after reserved `qu`; it does not generalize the loan onsets to unlicensed codas. The `gi` profile text now specifies ordinary nucleus-table inheritance, not medial-table intersection. QA's suggested accidental host overwrite could not occur because `add` rejects conflicting hosts and segmentation; the identical duplicate construction of `giêu` was nonetheless removed. A synthetic census control covers all three dispositions and verifies a rule-specific outside expectation without changing historical data. A class with a zero count in the historical census is a property of that input domain, not evidence the class cannot occur.

`python3 -I tools/m4-v1-profile.py --write --check` and `python3 -I tools/test-m4-v1-profile.py` exited 0, with 12 passing controls in the latter. With the isolated Cargo cache and offline mode, `cargo test -p ponta-core --release --locked --offline --test orthography_m4_v1_pairs written_ -- --nocapture` exited 0 (2 passed / 4 filtered), covering the medial anchors and the loans with no core edit. For `oo`, the test uses VNI tone keys and Telex imported marked NFD glyphs; these are not evidence of a Telex ASCII tone-key sequence for `oo`. The existing repeat-escape behavior remains separate.

The proposal now contains **3,310 skeletons / 15,368 lowercase NFC forms**. The frozen census counts are unchanged (14,636 provisional valid / 0 invalid / 0 outside, including all 729 candidate-only forms). The comparator without `--tested-profile` exited 1: expected-minus-envelope **174 / 732**, expected-minus-frozen-positive **349 / 1,475**, and expected-minus-tested-positive **345 / 1,451**; reverse corpus difference and shared metadata mismatches are zero (`target/m4-final/v1-compared-loan-anchors.log`). The same bounded diagnostic on the pre-repair analyzer reports **325 accepted-only / 64 expected-only** (`target/m4-final/v1-reverse-loan-anchors.log`); the seven independently licensed anchors account for the reduction from 332. These are not a full analyzer equivalence proof.

The focused locked offline release `engine_m4_corpus v1_finite_profile_calls_product_for_every_independent_positive -- --nocapture` still exited 101 (0 passed / 1 failed / 2 filtered; `target/m4-final/v1-conformance-loan-anchors.log`): 3,200 mismatches across the same 64 stems and four checked-final families. It attempted 225,672/225,896 Telex/VNI scenarios, 55,898/55,954 distinct raw strings, and 1,259,752/1,261,304 events; 224 Telex literal-`oo` stem feeds were excluded. These were attempted scenarios, not passing coverage on that snapshot.

### Checked-medial repair and two-direction conformance

The independent paired test reproduced the missing checked codas before any production change. The repair adds `p` to `oa`, `oă`, and `uy`, and `c` to `uâ` in `tables.rs`; it does not change onset gates, tone targets, or input commands. The locked offline release `orthography_m4_v1_pairs -- --nocapture` target exited 0 (6 passed). It checks legal acute and dot tones, recoverable grave examples, blocked onset controls, and selected Telex/VNI raw restoration and commit paths. The historical matrix and F1/F2 pair targets exited 0 (31 + 8 passed). The historical fixtures remain unchanged; the bounded observation test now records 80 additional recoverable spellings outside that envelope, while its complete count outside the reviewed corpus remains 387.

The same forward release corpus filter exited 0 after repair (1 passed / 3 filtered, 2.89 s): **3,310 skeletons / 15,368 lowercase NFC forms**, 30,736 cased forms, the same scenario/event counts above, and **zero mismatches**. The comparator with `--tested-profile tests/fixtures/corpus/m4-v1-expected.tsv` exited 0 after that replay: no form or ordered host/segmentation differences in the tested positive lane. The 14 held forms are still not counted as historical positives; their current forward replay is separate.

The new `v1_analyzer_accepts_no_complete_skeleton_outside_the_written_profile` release filter enumerated 474,768 onset/vowel-run/coda derivations through public `analyze` (untouched neutral spelling for nonchecked codas, acute for checked codas). The test failed both before and after the repair; after repair it exited 101 (0 passed / 1 failed / 3 filtered, 0.52 s): **325 analyzer-only / 0 profile-only**. Local receipt: `target/m4-final/v1-full-reverse-after-checked.log`. These are distinct skeletons, not a verdict that all 325 are invalid Vietnamese. The reverse comparison remains a blocker. The production change invalidates the earlier fuzz and benchmark continuity; those measurements and the final full workspace gate have not been repeated on this snapshot.

### Written-name and variant audit

Independent [written anchors](ORTHOGRAPHY_PROFILE_V1.md#authority-and-provenance) `Pác Bó`, `Pù Luông`, `Bình Quới`, and Vietnamese `soong` exposed four further omissions from the proposed finite scope. The generator test failed in all four subcases before correction; after adding the structural cells `pac`, `pu`, `quơi`, and `soong`, generator regeneration/check and all 13 controls exited 0. No further production change was needed. The focused `written_name_and_loan_variants_preserve_explicit_marks` release test exited 0 (1 passed / 6 filtered), checking both methods and policies/modes, exact restoration, Commit and separate boundary delivery. This is synthetic input, not collected typing.

The forward release corpus filter exited 0 (1 passed / 3 filtered, 2.88 s): **3,314 skeletons / 15,388 lowercase NFC / 30,776 cased NFC**, **225,848 / 226,120** Telex/VNI scenarios, **55,942 / 56,010** distinct raw strings, **1,260,656 / 1,262,536** events, and **zero mismatches**. There are 272 Telex literal-`oo` scenario exclusions. The post-replay comparator exited 0 with both tested-positive form differences and ordered metadata mismatches zero. Expected-minus-envelope is 178 skeletons / 752 forms; expected-minus-frozen-positive is 353 / 1,495. Historical candidate, held and gap totals are unchanged.

The reverse release test still exited 101 (0 passed / 1 failed / 3 filtered, 0.53 s) with **321 analyzer-only / 0 profile-only** across the same 474,768 derivations. Full discrepancy output is retained at `target/m4-final/v1-full-reverse-current.log`. Format check exited 0; an interim diagnostic edit produced Rust E0658 (`str_as_str`) before being replaced by stdout-only output, with no filesystem side effects inside the test. The evidence above follows the corrected compiled runner. The full headless wrapper completed with exit 1; see the next checkpoint. M4 remains **OPEN**.

### Post-repair headless checkpoint

`bash target/m4-final/run-gates.sh` completed in `target/m4-final/gates.eSESX5dc`: **22 commands exited 0; 6 exited 101**. The five full test commands each completed **100 passed / 1 failed / 0 ignored** before stopping at `engine_m4_corpus`; **231 tests were discovered**, so this is not 231 passing tests. The separate corpus command completed 3 passed / 1 failed. Every failure was `v1_analyzer_accepts_no_complete_skeleton_outside_the_written_profile` (321 analyzer-only / 0 profile-only), not a hidden forward failure.

Rust/Cargo version checks, formatting, both all-target check/Clippy variants, both release builds, discovery, 19 property/invariant tests, 8 stress tests, 2 CLI JSON tests, all three golden replays (84 cases / 404 events), 31 orthography matrix tests, 20 input matrix tests, dependency policy, spelling bound, historical spelling comparison, and whitespace checks exited 0. The fresh stress run processed 100,000 logical events across four engines, with 1,976 + 1,889 + 1,963 + 2,018 = **7,846** commits exactly matching the ledger. This checkpoint does not replace the unexecuted remainder of each stopped workspace test command or settle the profile scope.

## Approved V1 profile alignment — December 12

[Approved scope](DECISIONS.md#m4--approved-profile-alignment-2026-12-12) supersedes the provisional loan rows and resolves the 321-skeleton discrepancy by explicit rules, not by importing the parser's output. The finite profile licenses ordinary nonmedial `p` plus `poa`, groups the onsets for `oo+c/ng`, and adds only the reserved-`u` `qu+êu` cell. The bounded parser prevents unrelated complete matches (`uô+p`, onset-specific open `â`/`y`, `uya/uyu`, `uyê` and reserved-`u` scope). The first repair regressed bare NFD `ấ`; the unchanged M2 contract now passes with only zero-onset open `â` and separately licensed `quâ` allowed. The targeted M2/scope results were 12 + 3 tests; the historical orthography matrix passed 31 tests. Eight frozen historical fixture hashes remained unchanged.

### Fresh profile and input receipts

- `python3 -I tools/m4-v1-profile.py --write --check` and `python3 -I tools/test-m4-v1-profile.py` exited 0; 17 generator controls. The pre-repair controls exposed missing licenses for `píp/piên`, `moóc/voong/gioong/poóc`, `quêu` and bare `â`. The earlier filtered unittest invocation selected zero tests and exited 5; it is not evidence of a pass.
- Under locked offline Cargo, `cargo test -p ponta-core --release --locked --offline --test engine_m4_corpus v1_ -- --nocapture` exited 0, **2 passed / 2 filtered**. Reverse: **474,768 derivations; 3,460 accepted and expected; 0 parser-only / 0 profile-only**. The reverse checks complete skeletons, not arbitrary noncanonical imports or command sequences.
- Forward: **3,460 skeletons / 16,024 lowercase NFC / 32,048 cased NFC**, **233,840 / 235,312** Telex/VNI scenarios, **57,940 / 58,308** distinct raw strings, **1,301,632 / 1,311,896** events, **0 mismatches**. The **1,472** Telex exclusions are literal-double-`o` stem-feed scenarios, not omitted VNI spellings; explicit Telex shape, escape and marked-import controls cover the distinction.
- `python3 -I tools/m4-compare-v1-profile.py tests/fixtures/corpus/m4-v1-expected.tsv --tested-profile tests/fixtures/corpus/m4-v1-expected.tsv` exited 0 after the successful replay: zero differences in both directions and zero metadata differences. All **14,636** historical forms have independent structural licenses; **729** of those are the original gap. Historical held provenance stays **14** forms. Expected-minus-envelope is **324 / 1,388** skeletons/forms; expected-minus-frozen-positive is **499 / 2,131**. An earlier comparator invocation using an unsupported `--expected` flag exited 2, before the corrected comparison.
- `cargo test -p ponta-core --locked --offline --test orthography_m4_v1_pairs` exited 0, **12 passed**. The five new tests cover eight ASCII shape/tone/coda order traces for `oă+p/uâ+c`, required `p` examples, grouped `oo` and D-008 resolution, all six `quêu` tones with uppercase/NFC/NFD and both methods, and typed replacement/Undo/Backspace/exact restoration. Both A/B and strict/free are exercised where applicable. Input is synthetic.

| Artifact | SHA-256 |
|---|---|
| `tools/m4-v1-profile.py` | `4b7042f34ed3f621491fa9af792029630c3e6c7ffcd98d259b2e5e05890c040a` |
| `m4-v1-expected.tsv` | `4e99e03f78485dec5789e655a7fb11fb07d13d497dd16827e071f269a0774116` |
| `m4-v1-classification.tsv` | `5b456bcae8e9fd4a4d42056f6ea40491d7a30227688962d005d484b184b19f47` |
| `target/m4-final/alignment-v1-forward-reverse.log` | `653fb12c9a3968726395f34275f9ece8d09c3ab164a7414239bd77b462766dc2` |
| `target/m4-final/alignment-v1-comparison.log` | `9e19e13379b5a1d2e88b55c560ccad7506dbe179f4d708699fbb58c67eab5580` |

Fresh benchmark P99: **3.334 µs Telex / 3.039 µs VNI** on the [recorded host and toolchain](BENCHMARKS.md). Both [RustSec scans](DEPENDENCIES.md#orthography-alignment-scan--2026-12-12) exited 0 with the same pinned database, without a database refresh. Neither result establishes desktop compatibility or release readiness.

### Fresh alignment workspace checks

- First `bash target/m4-final/run-gates.sh` run (`gates.X181NnFS`) exited 1: **30 of 31** commands exited 0; all five Rust test commands passed, but `cargo fmt --all -- --check` exited 1. Some tests had been formatted with standalone Rust 2021 settings rather than the workspace's Rust 2024 settings. `cargo fmt --all` corrected the test formatting without changing the production hashes.
- Full rerun (`target/m4-final/gates.F5HkPW4f`) exited 0: **31 of 31** commands exited 0. Rust/Cargo 1.98.1; format, all-target check and Clippy (`-D warnings`, locked and unlocked, offline), release build (both variants), and the five workspace test profiles ran. All-target debug/release (locked and unlocked) and default locked workspace each passed **239 / 0 failed / 0 ignored**; **239 discovered**. Every command line and final exit is retained in the run directory. `snapshot.sha256`: `66d59d7730287a9d2e04b935e4529c18077a9315c486b36da631856bcab13302`; `status.log`: `95bde5ae613611e7f5f4f12631679b1e9daceec75ca780da463341d1df594630`.
- Separate targets: corpus **4**, properties/invariants **19**, stress **8**, CLI JSON **2**, orthography **31**, input **20**, all passed. Generator **17** and comparator **8** controls passed. Golden CLI replays passed **41/233**, **36/148**, **7/23** (cases/events), total **84 / 404**. Stress executed **100,000** logical events and found **7,846** exact ledger-matched commits across four engines. The spelling-bound and frozen comparison/policy checks exited 0; the separate historical classification check still regenerates the original **172 / 729** ledger exactly. Hosted CI and `cargo deny` were not run.

### Post-review alignment checkpoint

Independent review blocked on the diagnostic classification of incomplete written `gi` before a consonant: the ordinary front-vowel allomorph rule incorrectly marked `gíc/gịc` invalid instead of outside the complete V1 inventory. It also found that positive census references named a pending check, not the executed test. The lead reproduced both findings (`alignment-review-red.log`, exit 1, two failures of 19 controls), fixed `V1-GI-SCOPE` and the references, and regenerated the classification TSV. This did not change the expected-positive TSV or production. The Rust regression distinguishes `gíc/gịc` from `gích/gịch` and checks raw resolution followed by completion with `h` in each method; the paired target passed 13 tests. The focused independent re-review confirmed both fixes and ran the one `gi` regression successfully; it did not rerun the full workspace, benchmark or sanitizer campaign. No blocking implementation finding remained in the reviewed scope.

`bash target/m4-final/run-gates.sh` exited 0 at `target/m4-final/gates.tsCba0B1`. All **31** commands exited 0. All **240** discovered tests passed in each of the five workspace profiles (zero failed/ignored); generator **19** and comparator **8** controls passed. Separate corpus **4**, properties/invariants **19**, stress **8**, CLI JSON **2**, orthography **31** and input **20** passed; golden CLI replay was **84 cases / 404 events**. Stress again matched **7,846** commits in **100,000** events. Forward and reverse corpus output repeated the results above, including zero mismatches in 474,768 structural derivations. The post-replay comparator exited 0 with the same set/metadata counts and byte-identical output. Before ledger-only documentation changes, all 89 pinned inputs matched the pre-run capture.

| Artifact | SHA-256 |
|---|---|
| `tools/m4-v1-profile.py` | `93c82c30775e4eccf85943dd17544461c6e81f023ef4cd3262af64ee7dd8b740` |
| `m4-v1-expected.tsv` (unchanged) | `4e99e03f78485dec5789e655a7fb11fb07d13d497dd16827e071f269a0774116` |
| `m4-v1-classification.tsv` | `9a3a06e11eb76c0e364af9fe7f0ce212a1a3c053dccb87a0f39ef9850183f553` |
| `test-inputs.5KtngW4C/alignment.json` | `48b09f1b6699bf12b060a8000997f1e29476b8ef0d8883bb7d9dd7e77c83a686` |
| `gates.tsCba0B1/snapshot.sha256` | `af770ef49e4888ca07dbb75c7880bc7ff48fb594cc6a69c60b5792d518273112` |
| `gates.tsCba0B1/status.log` | `95bde5ae613611e7f5f4f12631679b1e9daceec75ca780da463341d1df594630` |
| `gates.tsCba0B1/corpus.log` | `3bf3f67c969d580017338fc1140e0deba9bc4f8b24e2c67d461025844002d3cc` |
| `gates.tsCba0B1/stress.log` | `c48c2ce1ab18b97224d028c1e608ac6369e19e3caa0552493596b104b3af2992` |

### Fresh alignment sanitizer campaign

`bash target/m4-final/run-alignment-fuzz.sh` exited 0, with build, smoke and long phases all exiting 0. The first build attempt exited 101 because its scratch copy omitted the manifest-declared benchmark source; the complete snapshot below was built and measured afresh. No executions from the failed attempt are counted. Smoke ran **1,000 executions per target (4,000 total)**; long ran **250,000 per target (1,000,000 total)**. These are executions, not unique inputs. All eight logs report the exact `DONE` count and exit 0; no sanitizer or invariant failure or crash artifact was observed.

Rust `1.102.0-nightly (4d56d8a17 2026-12-09)`, LLVM `23.1.7`, Clang `23.1.6`, ASan/libFuzzer, seed `5084932`, `max_len=128`. Snapshot `target/m4-final/alignment-fuzz.Z8RbA0Vy`: `inputs.sha256` SHA-256 `036de117b1b061a69b7a3d4305206714e2a7f193ecaf2a6f8cd74dc1417cb8dc` and `receipts.sha256` SHA-256 `14fc344554db12c9a90c3f5415dab9080bb97551dd0f30262938d653c047e6e4`. The verifier exited 0 for the receipts and for both snapshot and live input hashes. This is a fresh run on the aligned production code, not reuse of the checked-medial campaign. The later review fixes affect only test/ledger inputs, not fuzz inputs.

| Target | Long wall time (s) | Long `run.log` SHA-256 (`fuzz/target/campaign.VwyjGQYY/<target>/run.log` within snapshot) |
|---|---:|---|
| Telex | 360.97 | `72711986e0439b66d1be5406527362362ea28a117cf4bfcdc6ca5f4fb281d4d1` |
| VNI | 324.58 | `6c25db5e3954b012d4634959a8f715893c2fa0f1538aa7cb3c09de9203080322` |
| Unicode | 337.14 | `e87f3ddf70141bfc4009f5ebf403ccfd83e792a6af58ef40c83473686a301ae2` |
| Mixed | 360.09 | `bccea2d4d452a4ce0b09ddabd572c53852350a2a4ca986fe906666b725ed3d16` |

### M4 headless gate result

**PASS — local headless, ready for maintainer acceptance.** D-027 mandatory rule families have [named product controls](M4_INPUT_MATRIX.md#6-structural-inventory-and-corpus-comparison); D-029 finite profile and the parser agree in both tested directions. Workspace, stress, sanitizer and representative core P99 checks meet their criteria. Both D-028 lockfile audits are clean on the pinned RustSec DB. The independent review and focused re-review have no outstanding blockers in this scope. This is not maintainer acceptance, release approval or a claim that all possible input orders were tested.

**NOT RUN:** hosted CI, `cargo deny`. **NOT TESTED:** runtime delivery, sensitive-field behavior, IBus/Fcitx5, non-preedit, GTK, real desktop compatibility and IPC latency. D-002 still blocks release. No M5, staging, commit, push, installation or system changes.
