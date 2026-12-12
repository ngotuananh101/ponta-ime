# M4 gate closure evidence

This page indexes the December 10 gate-closure follow-up. Its numeric shortfall and unpatched audit are historical; D-027 superseded the quotas and the [December 11 scans](DEPENDENCIES.md#m4-final-remediation--2026-12-11) superseded the advisory results. See [Status](STATUS.md) for the current gate.

## Snapshot identity and baseline

The subject is the live, dirty M4 checkout over M3 commit `9f6fd48424e1829a00c80b4a7b49955c5e71f84d`. A clean checkout of that commit is not M4. The only prior M4 production change is the ASCII alphanumeric grapheme-boundary fast path. The baseline SHA-256 of `crates/ponta-core/src/engine.rs` is `0b1ff1a7bb649a58d047a8181b43533e48587349683b63fd0a2e9ac3fd760276` at M3 and `234b952a115c5bc47efb27b458e4977267a468ed7309fb3738dff43ff27a1d98` with the fast path. The follow-up baseline manifest is local at `target/m4-closure/baseline.sha256` (includes production, corpus, goldens, harnesses and lockfiles). Corpus data and generator provenance are in [the corpus guide](../tests/fixtures/corpus/README.md); audit details are in [dependencies](DEPENDENCIES.md). Comparison against the manifest matched 22 paths, including all listed production sources, lockfiles, the original corpus TSV, the Unicode oracle and all three golden fixtures. Only the expected corpus runner and its guide differed among the original paths.

Baseline reruns before edits: `cargo test --workspace --all-targets --locked --offline` and the same command with `--release` exited 0 (155 passed, zero failed or ignored per profile). `cargo test -p ponta-core --test engine_m4_corpus --release --locked --offline -- --nocapture` exited 0 (2.53 seconds, 2,946 skeletons / 13,804 lowercase NFC / 49,530 Telex raw / 49,554 VNI raw, no mismatches). The three locked offline CLI replay commands in [Testing](TESTING.md) exited 0 with 41/233, 36/148 and 7/23 cases/events (84/404 total). Rust `1.98.1 (48a229cea 2026-09-01)` and Cargo `1.98.1 (797e8a9bc 2026-08-05)` were used on Linux x86_64.

## Corpus data integrity and test iterations

In the final disposable copy (`target/m4-closure/integrity-8vditt3e`), run `cargo test -p ponta-core --release --locked --offline --test engine_m4_corpus -- --nocapture` for each independent mutation. For each TSV, delete the last data row; then restore it and change its `host_a` digit to `0` (or `1` if it was `0`) without changing the byte length. The four altered copies each exited 101 with the corresponding FNV diagnostic before TSV parsing. The final run with both files restored exited 0. No live TSV was edited by this check. The local driver is `target/m4-closure/check-mutations.py`.

The first compile of the new control traces exited 101 because the test diagnostic attempted to format `Event`, which intentionally lacks `Debug`. The first executed control suite exited 101 (four passed, one failed): its multi-tone oracle expected configured NFC instead of the exact unchanged supplied bytes required by D-018. The expectation was corrected against the pre-existing decision, not inferred as a new rule. The locked offline release rerun of `engine_m4_corpus` and `engine_m4_gate_controls` exited 0 (six Cargo tests, no failures or skips). An interim locked offline all-target Clippy run exited 101 for `clone_on_copy` in the control driver; the unnecessary clone was removed. The first lint of the integrated ASCII generator exited 101 for eight `byte_char_slices` diagnostics. The key templates now use byte strings, and the locked offline lint rerun exited 0 without suppressions.

The 31-row supplemental trial passed but was narrowed on independent spelling support, not test failures. The final v1 addendum and authored key templates are documented in the [corpus guide](../tests/fixtures/corpus/README.md). Follow-up harness SHA-256: `engine_m4_corpus.rs` `7da7d0c9e784fbea5924203315f2d557c1f11d6eff8a092836c1e18beaa3dba0`; `support/m4_paths.rs` `668cc333a48ff61688498e4b9332fcc97455236959adb496d20af42bad14b2c2`; `engine_m4_gate_controls.rs` `3ad136b2a80f4b7e6496584bc92de13f7e71d4f7da6d88b009c02e577885c209`.

## Workspace regression commands

The lead ran the following commands from the live checkout, not a clean M3 snapshot. The local runner `target/m4-closure/run-gates.sh` exports `CARGO_NET_OFFLINE=true`, records each command's exit independently and retains output in `target/m4-closure/final-*.log`. All 22 commands exited 0 on the final pinned candidate. Each of the four all-target test runs and the default locked offline run passed 160 tests (zero failed or ignored). Cargo listed 160 tests. The targeted release corpus reported zero mismatches (one Cargo test, 2.88 seconds); the three replays reported 41/233, 36/148 and 7/23 cases/events. These gates do not include the independently reported RustSec workspace exit 1. The per-command exit lines are in the local session capture `bb1qoaqj7.output`, not in the individual `final-*.log` files. A separate CPython check using the two TSVs and key-order rules (no analyzer or engine) reproduced both spelling counts, both raw/settings unions and the 1,703-case stem/ASCII intersection in each dimension per method. That checker was not retained for independent reproduction; the corpus runner asserts the union and overlap directly.

| Command | Variants |
|---|---|
| `rustc --version`, `cargo --version`, `cargo fmt --all -- --check` | Pinned toolchain, no network |
| `cargo check --workspace --all-targets` | Exact and `--locked --offline` |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exact and `--locked --offline` before `--` |
| `cargo test --workspace --all-targets` | Debug and `--release`, each exact and `--locked --offline` |
| `cargo build --workspace --release` | Exact and `--locked --offline` |
| `cargo test --workspace --locked --offline` | Default workspace target selection |
| `cargo test --workspace --all-targets --locked --offline -- --list` | Cargo test discovery |
| `cargo test -p ponta-core --test engine_m4_corpus --release --locked --offline -- --nocapture` | Exact deduplicated counters and fold-in assertions |
| `cargo run --locked --offline -p ponta-cli -- replay --fixture tests/fixtures/golden/<fixture>.json` | `m0_contract`, `telex`, `engine_errors` individually |
| `python3 -I tools/check-dependency-policy.py`, `python3 -I tools/m4-spelling-bound.py`, `git diff --check` | Separate policy, proof and tracked whitespace checks |

## Independent follow-up review

The reviewer inspected the live M4 patch and the retained evidence for the 18-row supplement. They independently reproduced the spelling ceiling (18,153) and the frozen stem raw counts (49,530 Telex / 49,554 VNI), checked the union arithmetic against the saved corpus run, and found no blocking defect in the reviewed harness or evidence. They did not recompute the full raw union independently or rerun the workspace suite. The reviewer recommended keeping M4 open: the numeric corpus criteria are unmet and the workspace has three open RustSec findings. The separate orthography review's holds on `oet`, `pa` and `păng` still apply to the proposed positive inventory.

Non-blocking follow-ups: retain per-command exits with future run logs; consider versioning the independent recount; and report the case and normalization breakdown alongside the raw totals. Those totals include upper-case and decomposed input bytes when byte-distinct; settings alone do not earn raw credit. The TSVs have in-test byte pins, whereas the test harnesses are identified by the SHA-256 values above and checked through code review. A harness self-hash was suggested but not added: it identifies a snapshot, not whether assertions still detect a regression.

## Historical fuzz logs — inspected, not rerun

The log roots below are machine-local; none is included in a fresh clone. Each file is `<root>/<target>/run.log`. All 16 logs have libFuzzer `DONE`, `stat::number_of_executed_units` and a `/usr/bin/time` footer with `exit=0` (not inferred from the libFuzzer markers). Inspection found no AddressSanitizer, LeakSanitizer, libFuzzer error or Rust panic diagnostic in the indexed logs. No fuzzing was executed during the follow-up.

| Snapshot / run | Local root | Executions per target | LLVM inline counters |
|---|---|---:|---:|
| M3 core smoke | `fuzz/target/campaign.nBLy26cm` | 1,000 | 24,740 |
| M3 core long | `fuzz/target/campaign.XP2xRN6U` | 250,000 | 24,740 |
| Optimized core smoke | `/tmp/ponta-m4-fuzz-final.z0Mm8Le7/fuzz/target/campaign.zvtNeF9L` | 1,000 | 24,755 |
| Optimized core long | `/tmp/ponta-m4-fuzz-final.z0Mm8Le7/fuzz/target/final-campaign` | 250,000 | 24,755 |

| Target | M3 smoke SHA-256 | M3 long SHA-256 | Optimized smoke SHA-256 | Optimized long SHA-256 |
|---|---|---|---|---|
| Telex | `725d62e2284a2eeab9286738de49ad41ac1fc466817b5086b2b178cb8f0ef8fb` | `1715dc4b5c2e5eaf3465fcb0e9b9d8b17c4e00fea66769d35ef04acbc646476a` | `04ce6218b414cefaa073ecbb079d82e6eeddb496b70c4497b4bb50ac27aa4297` | `ab1e0b49464eced354f13bdad669b4a39933e76e90e6772b20104b70695ee178` |
| VNI | `787f6dddf3653ab6a4d1ee9c2cd71ca6d4b06199f934e459d042503e71b304ff` | `f324962e06f87b808900ca6e521406e58c1063bb5c4bcca5bfcae8724f098538` | `dd5337eb4a13cd067f69bd21eaf49ebb63ac6dbd24fedf8f9b57a8d0abbc3aa1` | `65e93cc6fb9159365e113e8e191ee37178f5402d9eb7e24794af04b6083cddd6` |
| Unicode | `369964cacdd39baded5f8a1473042d956bdec55b1610a81ccbc1c73ff21bf3d1` | `cb84f2b7e53149d8c18c7f0772cf8d0ecca119212347262ff2b8f2efaba02975` | `bc422917b677d6d00ed1e5914df889e189d95ef503ce7c68f42294bc4af4dd96` | `145be8463c2bb7f9e897d9bfb166b736c47e7e9272e377889e9849356e3319a4` |
| Mixed | `6261a33b7f5ca3df8c62778a5b402d43d9a4cf9e793bddd266ca700537661cd8` | `f8e83a88b3ff94b60ea7e608dc7abc41d39381880b859212a4bd5f9046643cd7` | `0b3b5d665e2cdecd1cdda4225e1682d151217d675e1963a8433c3cd4a4e2c073` | `29e2915c7eadd100dabfc942c01222315985c555522f16118ebfbc342df3fac0` |

All runs use seed `5084932` and `max_len=128`; smoke inputs include explicit capacity seeds, separate from the long-run two-file seeds. In Telex/VNI/Unicode/mixed order, the historical per-process wall seconds are `1.45/2.12/2.13/2.93` (M3 smoke), `579.24/490.92/439.54/606.35` (M3 long), `0.78/1.11/0.81/0.78` (optimized smoke) and `427.73/397.28/414.67/589.84` (optimized long). These different run configurations are not a paired performance comparison. The dev library uses Rust nightly `1.102.0` (`4d56d8a17`, LLVM 23.1.7), Clang/compiler-rt 23.1.6, LLVM coverage, libFuzzer and ASan with leak detection. Historical commands: `bash fuzz/build.sh` and `bash fuzz/run.sh 1000` or `bash fuzz/run.sh 250000`; the optimized long campaign used equivalent parameters in independent processes pinned to CPUs 6/8/10/12. The follow-up `diff -qr` on the optimized scratch core sources and `cmp` on `fuzz/src/lib.rs` each exited 0 against the live baseline. The latter file's SHA-256 is `7c520e8b7cbe79046146e8c2f3b88f574882a7d2d983e6ce87142424cc9ab95e`. The optimized scratch `fuzz/{Cargo.toml,Cargo.lock,build.sh,run.sh,entry.cc}` files also matched (`cmp`, exit 0 each). SHA-256 for `build.sh`, `run.sh`, `entry.cc` respectively: `5fbbfc82cdbf6f33c93e3ca8a552bc99828ff515551605b48fe34681ca3b87ba`, `300d5705c61589540a9a28200326a95c9f9d3ce05e9b9cfe0844b033db149262`, `e715760194a3d216b8b94b677b0094a743c6c2fc46059eb7e4077bbd764e5f81`. Logs corroborate the recorded M3 campaign attribution via counters and run metadata; no pre-optimization fuzz binary was rebuilt for this follow-up.

The currently retained executable files are separately inventoried below. These are file hashes from the follow-up, not hashes embedded in the historical logs; counters, scratch source identity and run metadata corroborate attribution. The follow-up did not rebuild or execute these files.

| Target | `fuzz/target/<target>` SHA-256 | Optimized scratch `fuzz/target/<target>` SHA-256 |
|---|---|---|
| Telex | `ee706a320d55daa3cd390edc0e40220ed72669a5ff2fcaf75c03c2d60fcba5e5` | `4b0e76bb47a4386c7d8d328b18c09036616222e859edc005102a0bd20b7ad844` |
| VNI | `1543c33c1c28be27feb17f2e019ceb5a7d03010f130b4886992b1d9ac77b4747` | `beb0f12071c58398beae6f7dc620935453f0baa947327d8078e6de4943e06420` |
| Unicode | `7f47ca9c70e9359d3ca4c79b6bca780287f337ba38f1aea4aaed1344043e9549` | `37f4794c3ff51d78044d88d1abb994121988f0dba9097be2bbf246b157772d56` |
| Mixed | `f4f31a7bae14c6f34759a4f837bb96f8464d823cb50bc92d00be9ae3f2f118c0` | `fa439d3ebc230a116eb691a96b036982b3468a34c7697afdc9f6edd48217236b` |

## Historical A/B and stress

In `/tmp/ponta-m4-exact-ab.idkbiHRk`, `cmp baseline.trace optimized.trace` exited 0: both traces contain 100,000 lines / 30,885,589 bytes, SHA-256 `a298a15791b2ba1c53d53cfb5f77b01f16a7b612c7fc85b200af13d4b8d0d4b6`. The corresponding local logs have SHA-256 `6f866e8766ca1ae30701ca6e0b218ab31db4c04fabf7bdd796956c8455cf7a12` and `2ddbbd10cff1fa93d751d2b5fce103ff7083af5c48917141c5bf2fb2210ec15a`. The retained scratch `engine_m4_stress.rs` (SHA-256 `d5430fdef107b44ee2fc42b113533399b328df98a98278fa7bd464c30e8db7b6`) adds only the `TRACE` print of the transition/snapshot tuple. The original two runs used `cargo test -p ponta-core --test engine_m4_stress --release --locked --offline -- campaign_100k_interleaved --nocapture`, first with archived M3 core and then the optimized core; the trace lines were extracted from each log before comparison. The optimized scratch sources still match the live core (`diff -qr`, exit 0). These are synthetic transition comparison artifacts, not new latency observations. The release benchmark harness (`crates/ponta-core/benches/core_m4.rs`, SHA-256 `92537f01136ee27324c7ee6dc18f4faf36a60301e6c565dfc12d3835ec2268ff`) measures 20,022 representative events per method, native `Instant` samples and nearest-rank percentiles. Each representative pass warms up with 50 batches of 47 events (2,350), then samples 426 of those batches. The separate throughput pass uses 200,032 events per method without per-key timers. Operation-specific warm-up is `min(2,000, sample count)` outside the retained samples. The [benchmark report](BENCHMARKS.md) records the i5-14400 / Linux `7.3.8-300.fc45` / Rust 1.98.1 environment, CPU 4 paired-run affinity, six successful process exits and aggregation over three alternating pairs; Telex/VNI optimized P99 were 3.147/3.040 µs. Allocation counts, IPC and desktop behavior were not measured. No new timed latency measurement is claimed for the follow-up; the workspace all-target runs also execute the benchmark target in its default, non-measurement mode.

The six retained paired measurement logs in `/tmp/ponta-m4-ab.0mrPH5Zy` record process exit 0 each. Recomputing the median of their per-run P99s reproduced the documented Telex 3,286 → 3,147 ns, VNI 3,229 → 3,040 ns and stream 1,257,550 → 353,784 ns. SHA-256 in pair order:

| Pair | `N-baseline.log` | `N-optimized.log` |
|---|---|---|
| 1 | `45cd897b72935226da2816d9bdeda724ef66f3a09ac21eaac8e6920afd9eb684` | `e70278befb945abc3d5814b348bd2bc5519753fcd88cc9d57da08ed49b79b646` |
| 2 | `107533140e31194997f4fb114f95f53369766597a472b063fc0e9b2b1700cffe` | `808f124e946773e85bfd8bab90449254092fc85aa88609ee31e3b96750aea78c` |
| 3 | `3b4498c68b7fc8e05156a661d2a9baf7f8d02ba2a7254b20714c6eba53f3ef49` | `f11fdf2494f0bfe01062a57c7a612a2af9a7592e521f10b656b4ac467a04555b` |

The historical standalone stress run used seed `0x506f_6e74_6149_4d34`: four interleaved engines, 25,000 logical events each plus a separate reference evaluation per event, both methods, both caps. Original run: exit 0, 7,846 commits (3,992 before pass-through), 17 display and 16 raw rollovers, 1.27 seconds and peak RSS 4,484 KiB. RSS is not retained heap. The same stress integration target is also exercised by the fresh workspace tests; this does not reproduce historical RSS or timing.

## December 10 verification boundary

No follow-up production-source changes were made. The December 10 workspace tests included the deterministic stress target and the benchmark binary's non-measurement entry point. Fresh fuzzing, timed benchmarks, hosted CI and `cargo deny` were not run in that follow-up. Runtime, adapters, non-preedit, GTK and real desktop input were not tested. The numeric shortfall and RustSec findings in that snapshot do not describe the December 11 acceptance criteria or patched graph.
