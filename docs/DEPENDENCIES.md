# Dependencies and data provenance

The project has no existing license; do not publish until the maintainer assigns one. Cargo manifests set `publish = false`. The dependency declarations below come from `cargo metadata --locked --offline --format-version 1`; an undeclared minimum is not a compatibility claim. `Cargo.lock` records registry sources, exact versions and checksums. No native GUI/IPC development libraries are needed for Task 01; verified on Linux x86-64 using the repository pin (Rust/Cargo 1.98.1).

| Package | Locked version | Declared license | Declared Rust minimum | Purpose |
|---|---|---|---|---|
| `unicode-normalization` | 0.1.24 | `MIT/Apache-2.0` (upstream notation) | 1.36 | Canonical normalization (UAX #15) |
| `unicode-segmentation` | 1.12.0 | `MIT OR Apache-2.0` | Not declared | Extended grapheme boundaries (UAX #29) |
| `tinyvec` | 1.13.3 | `Zlib OR Apache-2.0 OR MIT` | Not declared | Normalization dependency |
| `serde` | 1.0.228 | `MIT OR Apache-2.0` | 1.56 | CLI replay and test fixture deserialization |
| `serde_json` | 1.0.157 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test JSON parsing |
| `serde_core` | 1.0.228 | `MIT OR Apache-2.0` | 1.56 | CLI replay and test Serde traits |
| `serde_derive` | 1.0.228 | `MIT OR Apache-2.0` | 1.61 | CLI replay and test fixture derives |
| `itoa` | 1.0.19 | `MIT OR Apache-2.0` | 1.68 | CLI replay and test JSON numeric helper |
| `memchr` | 2.8.4 | `Unlicense OR MIT` | 1.61 | CLI replay and test JSON byte search |
| `zmij` | 1.0.23 | `MIT` | 1.71 | CLI replay and test JSON numeric formatting; replaces `ryu` |
| `proc-macro2` | 1.0.107 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test derive support |
| `quote` | 1.0.47 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test derive support |
| `syn` | 2.0.119 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test derive support |
| `unicode-ident` | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` | 1.71 | CLI replay and test derive support |

The two Unicode crates declare Unicode data version 16.0.0 in their respective tables. They are general-purpose libraries, not Vietnamese engines. Vietnamese base/mark mappings follow the implementation specification and [Unicode character data](https://www.unicode.org/Public/16.0.0/ucd/UnicodeData.txt) ([Unicode data license](https://www.unicode.org/license.txt)). Tests use synthetic strings and Unicode character mappings, not typing logs, external dictionary/corpus or code from other IMEs. The [UAX #15](https://www.unicode.org/reports/tr15/) and [UAX #29](https://www.unicode.org/reports/tr29/) algorithms are used via the pinned dependencies.

Task 03 adds the already-locked `serde` and `serde_json` to the CLI for explicit local fixture replay, and `unicode-segmentation` for splitting `convert` arguments into EGCs. No package version changes. Serde remains a development dependency only in `ponta-core`; the production core does not read files or parse JSON.

## M4 dependency review

`python3 -I tools/check-dependency-policy.py` exited 0: 14 reviewed registry packages in the product workspace, three in the standalone fuzz workspace, with the same non-development core graph. It verifies the reviewed versions and upstream license declarations, registry origin, disabled local publishing and the core dependency allowlist. The main `Cargo.lock` was unchanged from M3 in this baseline review; see the final remediation below for the current graph. Core still forbids `unsafe` and has no file, network, logging or other IME dependency. The CLI reads only explicitly specified replay fixtures; its diagnostic output is separate from requested `convert`/`unicode` text output. Fuzz links the installed LLVM compiler-rt components (LLVM Apache-2.0 with LLVM exception) for development only; the native shim and its Rust buffer adapter are not linked into the product.

The original attempt (`cargo audit --no-fetch` and `cargo deny check`) exited 101 for each missing command. The allowlist is a policy check, not RustSec evidence or legal clearance. `cargo deny` was not rerun.

### M4 gate closure RustSec scan — 2026-12-10

Provisioned official `cargo-audit 0.23.0` with `cargo +1.98.1 install cargo-audit --version '=0.23.0' --locked --root <scratch>/install` (exit 0) and isolated Cargo home/build/cache paths in `target/m4-closure/rustsec.9sAbeF`. The release crate archive SHA-256 is `956f85aedfb64db887ec38466f982fc2b1ae55de726d4a12f2fddd5b812c6446`; installed binary SHA-256 is `955e4e583a0542e1a763719ce37f5cec76ed970c0d9e25d996c0121bfab0b6cd`. **RustSec/advisory-db** tip `b6bd079d7ce4e1ea314929f0f34728f9a4bef488` was retrieved 2026-12-10; Git commit time `2026-12-10T09:44:54+01:00`. It contained 1,640 advisories at scan time. The upstream database is CC0-1.0 except where its license notices say otherwise; no advisory data is redistributed here. The explicit-path audit report leaves database commit/date fields null; `git show` on the checked-out DB supplied them. This is coverage through the pinned snapshot, not a guarantee of absence of other issues.

`CARGO_NET_OFFLINE=true <scratch>/install/bin/cargo-audit audit --no-fetch --db <scratch>/db --file <lockfile> --json` was run separately for:

| Lockfile | SHA-256 | Scanned | Exit and outcome |
|---|---|---|---|
| `Cargo.lock` | `62ad10bac87d624e14e23f70849420b8f477c7c380a60d2d98ebaf0948ab526d` | 16 packages, 14 registry crates in the baseline lock | **1**, three advisories on `serde_json 1.0.145`, no warnings |
| `fuzz/Cargo.lock` | `8e942a195e5ec8d6c47f1a1391d8f4d3e2420b54b87d02819fb8f6c3553ab5c0` | 5 packages; `tinyvec 1.13.3`, `unicode-normalization 0.1.24`, `unicode-segmentation 1.12.0` from the registry | **0**, no advisories or warnings in this snapshot |

No ignore rules; informational warning classes were unmaintained, unsound and notice. The first scans returned the same advisory counts but the isolated index lacked entries for `ryu` and/or `unicode-segmentation`, so the yanked-package check emitted diagnostics. `cargo fetch --locked` for each workspace populated the isolated index (exit 0 each); the repeated offline scans above had empty stderr. Local JSON records are `final-workspace.json` (SHA-256 `4614faef9c88b015b0d5c9a498d7be2431b83b89cc20725310125d605aa04d7c`) and `final-fuzz.json` (`94f2fc7fdb40946fb532c6cd6c7849f1cd39aa240d1c34fc1ad0dc437ef10ca7`). The final evidence check repeated both scans against the same pinned local database and reproduced the two JSON files byte for byte (`cmp`, exit 0 each; workspace exit 1, fuzz exit 0). No lockfile or manifest was changed by the follow-up.

| RustSec ID | Affected dependency behavior | Current exposure assessment | Patched version |
|---|---|---|---|
| `RUSTSEC-2026-0649` | `RawValue` deserialization from a JSON map can bypass validation | No `RawValue` use; the `raw_value` feature is not enabled | ≥1.0.157 |
| `RUSTSEC-2026-0650` | A `Value` parsing path bypasses the recursion limit and may exhaust the stack | The affected raw-value map branch in the locked `Value` parser is gated by the disabled `raw_value` feature. Production replay decodes a typed `Fixture`; one integration test explicitly reads a committed synthetic fixture into `Value` | ≥1.0.157 |
| `RUSTSEC-2026-0659` | Direct JSON deserialization with boolean map keys may cause undefined behavior | No boolean-keyed map in the replay schema | ≥1.0.156 |

Exposure statements are based on call-site/schema and `cargo tree --workspace --locked --offline -e features -i serde_json` inspection, not dynamic exploit tests, and do not remove the locked-package findings. Neither the non-dev core nor the standalone fuzz graph uses Serde JSON. The baseline workspace findings were open at this snapshot. See the patched-graph scan below. D-002 separately blocks release.

### M4 final remediation — 2026-12-11

Both exact `serde_json` constraints now pin `1.0.157`. `cargo update -p serde_json@1.0.145 --precise 1.0.157` and `cargo fetch --locked` exited 0 with an isolated Cargo home. The only lockfile changes are the JSON upgrade and its numeric formatting dependency (`ryu 1.0.23` removed, `zmij 1.0.23` added); the fuzz lockfile is byte-identical. Locked metadata reports Rust 1.71 minima for the two changed packages, below the workspace pin of 1.98.1. The default and `std` features remain enabled; `raw_value` is not enabled. JSON remains CLI replay and test-only for core; neither the non-dev core nor fuzz dependency graph includes it.

A fresh shallow clone of the official DB on 2026-12-11 returned the same latest tip `b6bd079d7ce4e1ea314929f0f34728f9a4bef488` (1,640 advisories). The explicit offline scan commands above were rerun using this clone (`target/m4-final/advisory-db`) and the same verified `cargo-audit 0.23.0`. Scans used no exceptions or suppression; stderr was empty on both patched-graph scans. An additional scan of the unpatched workspace with the refreshed DB reproduced exactly [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659) (exit 1).

| Graph | Lockfile SHA-256 | Exit and outcome | Saved report SHA-256 under `target/m4-final/` |
|---|---|---|---|
| Product workspace (16 packages) | `a520e1b188f21d7051a1116f92541fd333ed2be2150d737959df82e006ff1fda` | **0**, zero advisories or warnings | `audit-workspace.json`: `8cc69f827f0b7fb57b1147dcb024a9bcc3a690ae00d0845b114852204bdcdaa2` |
| Standalone fuzz workspace (5 packages) | `8e942a195e5ec8d6c47f1a1391d8f4d3e2420b54b87d02819fb8f6c3553ab5c0` | **0**, zero advisories or warnings | `audit-fuzz.json`: `94f2fc7fdb40946fb532c6cd6c7849f1cd39aa240d1c34fc1ad0dc437ef10ca7` |

None of the three baseline advisories matches the patched graph in this snapshot. This is an advisory scan, not a claim that the dependency is defect-free. `cargo deny` was not run.

### Orthography alignment scan — 2026-12-12

Both explicit offline audit commands were executed again with `cargo-audit 0.23.0`, the unchanged lockfiles and the same local database commit `b6bd079d7ce4e1ea314929f0f34728f9a4bef488`. Both exited **0**, with zero vulnerabilities, zero warnings and empty stderr. Reports: `target/m4-final/alignment-audit-workspace.json` and `alignment-audit-fuzz.json`. This is a fresh scan against the pinned December 10 database, **not a database refresh**; upstream changes after that snapshot were not checked. No ignore rules, dependency changes or system installation were used. D-002 remains a release blocker.
