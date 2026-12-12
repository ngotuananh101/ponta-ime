# Core fuzz campaign

This is a standalone development workspace, not a product dependency. It links a Rust static library instrumented with LLVM sanitizer coverage to Clang's libFuzzer and AddressSanitizer. No `RUSTC_BOOTSTRAP` or product `unsafe` is used. The FFI in `src/lib.rs` is limited to interpreting libFuzzer's borrowed, read-only byte buffer for the duration of the call. Clang compiler-rt is provided by the development environment, not vendored or shipped.

From the repository root, with an already available nightly (`rustc 1.102.0-nightly`, `4d56d8a17`, LLVM 23.1.7 in the recorded run) and Clang/LLVM compiler-rt 23.1.6:

```sh
bash fuzz/build.sh
bash fuzz/run.sh 1000
bash fuzz/run.sh 250000
```

The first run includes explicit glyph-count and raw-event-limit seeds in each target. The second is the short-input coverage-guided campaign: 250,000 runs requested per target, 128-byte input limit, seed `5084932`. Each run uses a new directory; generated coverage corpus, logs and any artifacts stay under `fuzz/target/`. An execution is not a distinct input, and a retained input file is not a count of every unique mutation. The runner prints LLVM counters, reached edges, feature counts, retained inputs, executions and wall-clock/RSS measurements. Use the printed run directory when inspecting a failure; retain only a minimized synthetic reproducer as a regression fixture.

- `telex` and `vni` fix the input method while varying the other options.
- `unicode` emphasizes shaped, decomposed, unsupported and dynamic UTF-8 graphemes. Malformed UTF-8 is rejected by the harness, distinct from valid UTF-8 with an invalid number of EGCs.
- `mixed` exercises both input methods, semantic controls, mode and configuration transitions, and deterministic replay of the **core** transition stream.

The paired engines check repeatability, not correctness on their own. Per-event contract assertions separately check revision, previous and resulting preedit, raw growth, invalid-text atomicity, explicit raw resolution, cancellation and boundary delivery. The fixed long inputs supplement the independent, stronger known-output cap regressions in the stable suite. JSON CLI replay is checked by the stable integration suites, not by this fuzzer. `cargo-fuzz` itself was not available; the commands above invoke the same coverage-guided libFuzzer runtime directly. Hosted fuzz CI was not run.

The long-campaign evidence below comes from a scratch snapshot that was verified
byte-identical to the working tree (`diff -qr` over `crates/ponta-core/src`,
`cmp` on `fuzz/src/lib.rs`). Its run logs are not in the repository, so treat the
numbers as recorded evidence, not as artifacts a fresh clone can re-inspect;
re-run `bash fuzz/run.sh 250000` to reproduce them. Each log header records the
seed, `24755 inline counters` (the optimized build) and `2 files found` (the two
short seeds per target), which is what distinguishes these runs from the
pre-optimization campaign at `24740` counters.

## Local run evidence (2026-12-10)

All figures below use seed `5084932`, `max_len=128`, and ASan leak detection. The pre-optimization campaign (`9f6fd48` core, 24,740 instrumented counters) completed all four smoke targets (1,000 executions each) and the long runs below. Each process exited 0; no sanitizer report or assertion failure was emitted.

| Target | Executions | Wall seconds | Reached coverage | Features | Retained files | Peak RSS (KiB) |
|---|---:|---:|---:|---:|---:|---:|
| Telex | 250,000 | 579.24 | 2,194 | 12,276 | 1,445 | 263,576 |
| VNI | 250,000 | 490.92 | 2,194 | 11,750 | 1,343 | 273,536 |
| Unicode | 250,000 | 439.54 | 2,200 | 12,219 | 1,400 | 278,868 |
| Mixed | 250,000 | 606.35 | 2,214 | 12,310 | 1,476 | 267,056 |

The optimized source snapshot (`engine.rs` SHA-256 `234b952a115c5bc47efb27b458e4977267a468ed7309fb3738dff43ff27a1d98`, 24,755 counters) separately completed 1,000 smoke executions per target, all exit 0:

| Target | Wall seconds | Reached coverage | Features | Retained files | Peak RSS (KiB) |
|---|---:|---:|---:|---:|---:|
| Telex | 0.78 | 1,840 | 7,306 | 217 | 93,564 |
| VNI | 1.11 | 1,812 | 7,441 | 224 | 112,080 |
| Unicode | 0.81 | 1,898 | 7,743 | 242 | 97,812 |
| Mixed | 0.78 | 1,818 | 7,283 | 240 | 94,864 |

The optimized long run used the same two short seeds per target as `bash fuzz/run.sh 250000`, with independent target processes pinned to logical CPUs 6/8/10/12 in that order. It completed **1,000,000 executions**, separate from smoke and the pre-optimization run, all exit 0. No sanitizer report or assertion failure was emitted.

| Target | Executions | Wall seconds | Reached coverage | Features | Retained files | Peak RSS (KiB) |
|---|---:|---:|---:|---:|---:|---:|
| Telex | 250,000 | 427.73 | 2,207 | 12,259 | 1,459 | 271,012 |
| VNI | 250,000 | 397.28 | 2,209 | 11,912 | 1,381 | 292,652 |
| Unicode | 250,000 | 414.67 | 2,204 | 12,079 | 1,367 | 275,396 |
| Mixed | 250,000 | 589.84 | 2,216 | 12,253 | 1,503 | 260,152 |
