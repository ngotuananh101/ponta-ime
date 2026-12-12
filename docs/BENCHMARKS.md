# Core performance measurements

## Reproduce

```sh
cargo bench -p ponta-core --bench core_m4 --locked --offline -- --measure
```

For comparable local runs, pin the entire command to the same available CPU
(`taskset -c 4` was used for the A/B and repeatability runs; the very first
baseline used `taskset -c 2`), use the same compiler and release profile, and
avoid concurrent corpus/fuzz workloads. Do not change system scheduling or CPU
settings for the benchmark. `cargo test --workspace --all-targets` builds the
custom harness but does not take measurements without `--measure`.

`core_m4` is a dependency-free, non-product harness. It warms each operation before collecting `Instant` samples, reports empirical nearest-rank P50/P95/P99, and leaves the timer-inclusive measurements uncorrected. Representative per-key samples use six short, synthetic Vietnamese phrases per method, including the space boundary, with default settings apart from the chosen method. The sample only covers `Engine::handle` plus disposal of its returned transition. No `snapshot`, IPC, disk I/O, or desktop is timed. It also reports a separate batch throughput measured without per-key timer reads. The operation-specific rows use separate samples, with engine setup outside the timer except that long-stream processing intentionally times the whole stream and rollover. This is not a statistically representative sample of all real user input. No latency assertion runs in CI.

## Initial baseline

Production core at `9f6fd48`, Intel Core i5-14400, Linux x86_64 `7.3.8-300.fc45`, Rust/Cargo `1.98.1`, Cargo bench profile (`opt-level = 3`), pinned logical CPU 2. First run, no instrumentation, exit 0; 20,022 samples per method, 20,000 each for the microbenchmarks, and 200 complete long streams. Timer/black-box overhead P50/P95/P99 = 15/16/16 ns. No IPC or runtime delivery measured.

| Workload | P50 (ns) | P95 (ns) | P99 (ns) |
|---|---:|---:|---:|
| Telex / key | 491 | 2,747 | 3,398 |
| VNI / key | 470 | 2,642 | 3,287 |
| Tone relocation | 1,407 | 1,456 | 1,498 |
| Undo | 172 | 193 | 211 |
| Backspace | 1,101 | 1,138 | 1,174 |
| RestoreRaw | 289 | 319 | 335 |
| Commit | 321 | 355 | 368 |
| Orthography analysis | 900 | 1,149 | 1,176 |
| Unicode normalization | 1,265 | 1,308 | 1,370 |
| 256 glyphs + rollover (257-event stream) | 1,207,852 | 1,248,995 | 1,277,076 |

Batch throughput was 1,366,641 Telex keys/s and 1,218,107 VNI keys/s (200,032 events each), excluding setup. The ≤10 µs P99 representative core target was met in the recorded run; the 257-event row is not the latency of one rollover event. The Cargo-plus-build process peak was 144,288 KiB, **not** engine memory; see stress evidence in [status](STATUS.md) for separately measured RSS.

## Baseline repeatability

Three later runs (exit 0 each) used the same source, harness, flags and host, pinned to logical CPU 4. The P50/P95/P99 ranges were 477–487 / 2,660–2,686 / 3,314–3,348 ns for Telex and 474–476 / 2,614–2,641 / 3,294–3,316 ns for VNI. Batch throughput ranged from 1,359,846 to 1,372,736 Telex keys/s and from 1,215,033 to 1,219,458 VNI keys/s. Whole-stream P99 ranged from 1,254,409 to 1,331,264 ns. These are run-to-run ranges over the synthetic workload, not confidence intervals or an A/B comparison. No system tuning or affinity changes outside the benchmark process were made.

An additional stand-alone run of the prebuilt `core_m4` executable (`/usr/bin/time -f 'wall_s=%e peak_rss_kib=%M exit=%x' taskset -c 4 <core_m4-executable> --measure`) exited 0 in 1.44 s, with 2,916 KiB peak RSS. The executable path is reported by Cargo's `--no-run --message-format=json`. This is benchmark-process RSS including the sample vectors and allocator overhead, not retained engine heap. It excludes compilation and the Cargo process. The corresponding Telex and VNI P99 values were 3,402 and 3,253 ns.

## Integrated optimization: ASCII grapheme boundary

On the same host with both prebuilt binaries pinned to logical CPU 4, three paired runs alternated baseline/optimized order. Counts and workload are unchanged. Values below are medians across three runs of each reported statistic, **not** pooled percentiles. All six processes exited 0.

| Workload | Baseline P50 / P95 / P99 (ns) | Optimized P50 / P95 / P99 (ns) | Baseline → optimized batch keys/s |
|---|---:|---:|---:|
| Telex per key | 484 / 2,713 / 3,286 | 380 / 2,533 / 3,147 | 1,365,597 → 1,567,530 |
| VNI per key | 478 / 2,626 / 3,229 | 377 / 2,434 / 3,040 | 1,214,396 → 1,369,455 |
| 256 glyphs + rollover (whole stream) | 1,206,742 / 1,234,000 / 1,257,550 | 304,007 / 327,004 / 353,784 | — |

| Isolated operation | Baseline P50 / P95 / P99 (ns) | Optimized P50 / P95 / P99 (ns) |
|---|---:|---:|
| Tone relocation | 1,405 / 1,453 / 1,505 | 1,252 / 1,316 / 2,158 |
| Undo | 169 / 192 / 212 | 165 / 187 / 209 |
| Backspace | 1,093 / 1,129 / 1,173 | 1,084 / 1,122 / 1,157 |
| RestoreRaw | 282 / 320 / 338 | 274 / 299 / 342 |
| Commit | 318 / 351 / 365 | 313 / 339 / 364 |
| Orthography analysis | 899 / 1,145 / 1,174 | 895 / 1,148 / 1,252 |
| Unicode normalization | 1,265 / 1,301 / 1,328 | 1,278 / 1,334 / 1,371 |

Isolated tone relocation improved at P50 but had a higher median P99 in these runs. The unrelated analyzer and normalization call paths are unchanged in source; the table does not establish a causal regression for those operations. The measured win is on the representative Telex/VNI traces and the long stream, not every operation.

Observed per-run P99 ranges: Telex 3,248–3,299 ns baseline and 3,141–3,185 ns optimized; VNI 3,216–3,237 ns baseline and 3,028–3,057 ns optimized. Benchmark process RSS was 2,888–3,020 KiB before and 2,820–3,120 KiB after; no memory reduction is inferred from overlapping ranges. The optimization eliminates the joined-string allocation and full grapheme scan **at the proven ASCII alphanumeric boundary**; raw projection and other allocation paths remain. Allocation counts and retained heap are **NOT MEASURED**. The independent specialist's same-guard prototype trace comparison covered 160,000 events in eight settings and was byte-identical to M3. Separately, two locked offline release runs of the integrated stress generator (seed `0x506f_6e74_6149_4d34`) compared archived M3 against the exact optimized source in an isolated scratch checkout. `cmp` exited 0 on 100,000 lines (30,885,589 bytes) of synthetic full transition fields and snapshots. The integrated implementation also checks all 3,844 ASCII alphanumeric pairs and keeps pinned Unicode segmentation for everything else. No cache, `unsafe`, IPC or runtime change.

## Final M4 patched-graph measurement (2026-12-11)

A fresh locked offline benchmark on the same host and CPU 4 (`taskset -c 4 cargo bench -p ponta-core --bench core_m4 --locked --offline -- --measure`, exit 0) reported P99 **3,264 ns Telex / 3,105 ns VNI**, under 10,000 ns on the 20,022 samples per method. This is a single run on the patched workspace graph, not a new paired comparison. See [snapshot and log identity](M4_FINAL_EVIDENCE.md#fresh-latency-measurement).

## Orthography alignment measurement (2026-12-12)

Same pinned command, host (Intel Core i5-14400, Linux `7.3.8-300.fc45.x86_64`), Rust/Cargo `1.98.1`, bench release optimization and CPU 4. Exit **0**; measured before the new fuzz campaign. This is a fresh single run, not a paired comparison.

| Method | Key samples | P50 / P95 / P99 (ns) | Separate batch (200,032 events) |
|---|---:|---:|---:|
| Telex | 20,022 | 399 / 2,824 / **3,334** | 1,539,327 keys/s |
| VNI | 20,022 | 379 / 2,476 / **3,039** | 1,344,178 keys/s |

Both representative P99 values meet the 10,000 ns target. Whole 257-event stream P99: 359,184 ns (200 samples), not single-event latency. `target/m4-final/alignment-benchmark.log` SHA-256 `e7f81bfbc5bbcd7733613d6c19118dc73d18c4897acc4dfb86097811b2280402`; benchmark harness SHA-256 `92537f01136ee27324c7ee6dc18f4faf36a60301e6c565dfc12d3835ec2268ff`, aligned `orthography/tables.rs` SHA-256 `89b1c73310ccc973a9112f4056f98a50cbf43682241eb44528b5496af0e6f526`. No runtime/desktop latency or allocation measurements.
