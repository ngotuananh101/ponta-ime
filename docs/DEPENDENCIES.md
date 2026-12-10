# Dependencies and data provenance

The project has no existing license; do not publish until the maintainer assigns one. Cargo manifests set `publish = false`. The dependency declarations below come from `cargo metadata --locked --offline --format-version 1`; an undeclared minimum is not a compatibility claim. `Cargo.lock` records registry sources, exact versions and checksums. No native GUI/IPC development libraries are needed for Task 01; verified on Linux x86-64 using the repository pin (Rust/Cargo 1.98.1).

| Package | Locked version | Declared license | Declared Rust minimum | Purpose |
|---|---|---|---|---|
| `unicode-normalization` | 0.1.24 | `MIT/Apache-2.0` (upstream notation) | 1.36 | Canonical normalization (UAX #15) |
| `unicode-segmentation` | 1.12.0 | `MIT OR Apache-2.0` | Not declared | Extended grapheme boundaries (UAX #29) |
| `tinyvec` | 1.13.3 | `Zlib OR Apache-2.0 OR MIT` | Not declared | Normalization dependency |
| `serde` | 1.0.228 | `MIT OR Apache-2.0` | 1.56 | CLI replay and test fixture deserialization |
| `serde_json` | 1.0.145 | `MIT OR Apache-2.0` | 1.61 | CLI replay and test JSON parsing |
| `serde_core` | 1.0.228 | `MIT OR Apache-2.0` | 1.56 | CLI replay and test Serde traits |
| `serde_derive` | 1.0.228 | `MIT OR Apache-2.0` | 1.61 | CLI replay and test fixture derives |
| `itoa` | 1.0.19 | `MIT OR Apache-2.0` | 1.68 | CLI replay and test JSON numeric helper |
| `memchr` | 2.8.4 | `Unlicense OR MIT` | 1.61 | CLI replay and test JSON byte search |
| `ryu` | 1.0.23 | `Apache-2.0 OR BSL-1.0` | 1.71 | CLI replay and test JSON numeric helper |
| `proc-macro2` | 1.0.107 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test derive support |
| `quote` | 1.0.47 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test derive support |
| `syn` | 2.0.119 | `MIT OR Apache-2.0` | 1.71 | CLI replay and test derive support |
| `unicode-ident` | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` | 1.71 | CLI replay and test derive support |

The two Unicode crates declare Unicode data version 16.0.0 in their respective tables. They are general-purpose libraries, not Vietnamese engines. Vietnamese base/mark mappings follow the implementation specification and [Unicode character data](https://www.unicode.org/Public/16.0.0/ucd/UnicodeData.txt) ([Unicode data license](https://www.unicode.org/license.txt)). Tests use synthetic strings and Unicode character mappings, not typing logs, external dictionary/corpus or code from other IMEs. The [UAX #15](https://www.unicode.org/reports/tr15/) and [UAX #29](https://www.unicode.org/reports/tr29/) algorithms are used via the pinned dependencies.

Task 03 adds the already-locked `serde` and `serde_json` to the CLI for explicit local fixture replay, and `unicode-segmentation` for splitting `convert` arguments into EGCs. No package version changes. Serde remains a development dependency only in `ponta-core`; the production core does not read files or parse JSON.

This is an inventory, not legal clearance or an advisory scan. Before release, confirm the project license, required notices, and then-current dependency advisories.
