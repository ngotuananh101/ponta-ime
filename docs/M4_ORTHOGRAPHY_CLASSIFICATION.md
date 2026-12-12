# M4 orthography classification ledger

Historical pre-D-029 checkpoint; this ledger is preserved to reproduce the old census, not as the V1 profile.

Scope: independent adjudication of the **172 envelope-only skeletons** and their
**729 NFC forms** measured by [M4_ORTHOGRAPHY_MATRIX.md](M4_ORTHOGRAPHY_MATRIX.md#missing--excluded-classes),
plus the three held regression rows. This document and its generated fixture
are decision support. They do not advance the M4 gate, do not change production
spelling semantics, and do not promote an ambiguous form to a product
requirement.

## Reproduce

The reviewed inputs are not duplicated in this directory. Run the tool against
an existing pinned copy (normally the repository's own fixtures):

```sh
python3 -I tools/m4-classify-orthography.py --fixtures tests/fixtures/corpus            # counts, exit 0
python3 -I tools/m4-classify-orthography.py --fixtures tests/fixtures/corpus --write    # rewrite the TSV
python3 -I tools/m4-classify-orthography.py --fixtures tests/fixtures/corpus --check    # byte-exact regeneration, exit 0
```

Without `--fixtures` the tool reads the repository's `tests/fixtures/corpus`.
The isolated specialist used `--fixtures` to read the same pinned bytes from
the live checkout; the integrated `--check` reproduced the ledger exactly.

The tool refuses to run if the three reviewed input fixtures do not match their
pinned SHA-256 bytes:

| Input | SHA-256 |
|---|---|
| `tests/fixtures/corpus/m4-orthography-envelope.tsv` | `20666e262d03f0ebc219a33c34894caa957299edd03da7c42845653ff03a67b8` |
| `tests/fixtures/corpus/m4.tsv` | `6cc50bea241d43d852dab06ba8644508fc40a2aa7f2e501af618c8a4e693c1da` |
| `tests/fixtures/corpus/m4-supplement.tsv` | `2a6c120808314e33bbcf688194df2ea0f15a5ac2cb1df94688deb5130739aa77` |

Provenance: the classification model is transcribed from
[Orthography](ORTHOGRAPHY.md), the [corpus README](../tests/fixtures/corpus/README.md),
the [orthography matrix](M4_ORTHOGRAPHY_MATRIX.md) and decisions D-015, D-016,
D-025. The production analyzer, `crates/ponta-core/src/orthography/tables.rs`,
`analyze()` output and the ceiling script are **not** imported or consulted.
The tool uses only the CPython standard library (`unicodedata`, `hashlib`).

## Result

| Metric | Count |
|---|---:|
| Gap skeletons classified | 172 |
| Gap NFC forms expanded | 729 |
| `VALID` skeletons (forms) | **0** (0) |
| `INVALID` skeletons (forms) | **0** (0) |
| `AMBIGUOUS` skeletons (forms) | **172** (729) |
| Held rows (forms) | 3 (14, outside the 172/729 arithmetic) |

The whole-set identity was checked against the reviewed reporter:
`python3 -I tools/m4-compare-spellings.py --list` emits 729 `envelope-only`
forms; an independent in-memory re-expansion of the live envelope (a second
implementation, not the tool's `expand`) matched the TSV's per-skeleton form
sets exactly on all 172 skeletons, 0 mismatched, 729 forms total. Count
equality alone would not have been accepted.

**No gap skeleton can be adjudicated `INVALID`.** The reviewed sources do not
document any of the 172 as excluded; the documented exclusions (below) are a
disjoint set. Non-attestation was never used as evidence of invalidity.

## Adjudication rule

`VALID` requires independent written support for the complete combination.
Listing an open rime verbatim and listing an empty onset independently does
not license the pair. The initial proposal would have accepted `uôi` but not
`uây`, even though both meet that test. Independent review caught this
counterexample. Neither promoting `uây` by analogy nor accepting the first
list alone is warranted by the frozen scope and D-025.

Every gap skeleton is `AMBIGUOUS`, even where it is phonotactically plausible,
because the reviewed matrix itself states:

> the frozen corpus is an **editorial licensing subset per cell** ... Documented
> written rules cannot settle which cells a human review deliberately omitted
> ... Therefore **the exact accepted-spelling universe cannot be derived from
> the documented rules alone**.
> — [M4_ORTHOGRAPHY_MATRIX.md](M4_ORTHOGRAPHY_MATRIX.md#missing--excluded-classes)

Accordingly, a plausible cell such as `gie`, `quim`, `chuy` or `uôm` is recorded
as `AMBIGUOUS`, not `VALID`: its onset and rime are each individually listed,
but the pairing is a cell the review may deliberately have omitted. Treating
that pairing as a product requirement would invent an inventory the contract
explicitly declines to state, and would contradict D-025 (freeze the supported
corpus without expanding the spelling contract).

`INVALID` requires a written product rule that explicitly excludes the case.
An editorial exclusion alone does not qualify. No such rule settles a gap row.

## Provisional open-rime proposal (not accepted)

The initial shortlist contains 11 onsetless open rimes and 66 NFC forms (one
unmarked plus five tones each). These hosts describe the authored candidate
envelope, not a normative output. No positive corpus rows are added.

| Skeleton | Rime rationale | Candidate A / B host | Forms | Note |
|---|---|---|---:|---|
| `au` | open diphthong `au` | 0 / 0 | 6 | ordinary host |
| `ua` | open diphthong `ua` | 0 / 0 | 6 | first-vowel host (README) |
| `êu` | open diphthong `êu` | 0 / 0 | 6 | ordinary host |
| `ưi` | open diphthong `ưi` | 0 / 0 | 6 | ordinary host |
| `uôi` | offglide `uôi` | 1 / 1 | 6 | second-vowel host |
| `ươi` | offglide `ươi` | 1 / 1 | 6 | second-vowel host |
| `ươu` | offglide `ươu` | 1 / 1 | 6 | second-vowel host |
| `oao` | onglide `oao` | 1 / 1 | 6 | `a` in nucleus `ao`, not medial `o` |
| `oay` | onglide `oay` | 1 / 1 | 6 | `a` in nucleus `ay`, not medial `o` |
| `oeo` | onglide `oeo` | 1 / 1 | 6 | `e` in nucleus `eo`, not medial `o` |
| `uơ` | onglide `uơ` | 1 / 1 | 6 | nucleus `ơ`, not medial `u` |

None of these has `A ≠ B`. The five gap skeletons with split hosts
(`chuy`, `nuy`, `ruy`, `xuy`, `đuy`) are all `AMBIGUOUS`, so no split placement
is asserted from this ledger.

This shortlisted group has no normative expected parser status, structure,
mark placement or ordinary Commit output. It contributes only raw-restoration
checks, like the rest of the unresolved gap.

## Ambiguous cases, grouped and counted

`AMBIGUOUS` is the honest disposition where the documented rules list the
components but not the cell, or where the sources are internally unresolved.
It is **not** a rejection and **not** a product requirement.

The first ten rows below account for the 161 skeletons and 663 forms outside
the initial open-rime shortlist. With the shortlist included, all 172
skeletons and 729 forms have unresolved normative status.

| Group | Family | Skeletons | Forms | Why ambiguous (citation) |
|---|---|---:|---:|---|
| `uy` cells | F14-uy | 45 | 187 | cell set not enumerated; 5 split-host rows among them (D-025) |
| `uyê` cells incl. `uyêt` | F14-uyê | 15 | 50 | supplement names `uyêt` insufficient; other cells not enumerated |
| `gi` cells incl. `giưt` | F3-gi | 38 | 172 | cell set not enumerated; `giưt` named insufficient; `gi+e` unanchored |
| `qu` cells incl. `quych/quêch/quơn` | F4-qu | 25 | 102 | only listed `qu` examples licensed; named disputes stay ambiguous |
| Bare monophthong + coda | F1-mono | 22 | 80 | plausible vowel/coda cell not enumerated (D-025) |
| Bare `oă` + coda | F9-oă | 4 | 16 | bare onglide cell not enumerated |
| Bare `uâ` + coda or open `uây` | F11-uâ | 4 | 20 | no independent license for `uân/uâng/uât/uây` as complete onsetless combinations |
| Bare closed `uô/ươ` | F6-closed | 4 | 20 | `F6` scope prose is consonant-onset; onsetless cell unanchored |
| Initial `yê` + coda | F7-yê | 3 | 10 | enumerated examples are `yên/yêu/...`, not `yêc/yêng/yêp` |
| Bare `oen` | F10-oe | 1 | 6 | bare `oe`+coda cell not enumerated |
| Open-rime shortlist | F2, F8-oa, F10-oeo, F12-uê | 11 | 66 | no independent onsetless license; F2 7/42, F8-oa 2/12, F10-oeo 1/6, F12-uê 1/6 |
| **Total ambiguous** | | **172** | **729** | |

The README labial restriction on `uy`/`uyê` does not settle any of these gap rows.
The ledger does not extrapolate that editorial restriction to a general legal
inventory for labial onsets.

The named supplement disputes are individually pinned and counted:
`giưt`, `quych`, `quêch`, and `uyêt` (two checked forms each), plus `quơn`
(six ordinary forms) give 14 forms, all `AMBIGUOUS`. These are the cells the supplement says
"passed with additional combinations" but were "left out" as insufficiently
justified.

## Held rows

`oet`, `pa`, `păng` (supplement) are listed as `HELD` family, 14 forms total
(2 checked acute/dot-below + 6 + 6), disjoint from the 172/729 census. They
remain `AMBIGUOUS` here and in the regression fixture; whether to admit them is
an open lead decision, per [M4_ORTHOGRAPHY_MATRIX.md](M4_ORTHOGRAPHY_MATRIX.md#held-rows).
They are not promoted or normalized.

## Fixture schema

`tests/fixtures/corpus/m4-orthography-classification.tsv` is UTF-8, LF, one
header row, one row per NFC form (729 gap forms + 14 held forms = 743 data
rows), sorted by `skeleton` then `form_index`. TAB-separated columns:

```text
form skeleton family checked onset medial nucleus coda host_a host_b policy
class rule_ids parser product_test form_index skeleton_forms form_note
```

- `form`: the candidate lowercase NFC spelling, not a validity assertion.
- `skeleton`: its reviewed tone-free envelope spelling.
- `family`: envelope family label (`F1-mono` ... `F14-uyê`) or `HELD`.
- `checked`: `P` (checked final `p/t/c/ch`) or `C`.
- `onset`/`medial`/`nucleus`/`coda`: authored split, `-` when empty. Onglides
  are medials; offglides stay in the nucleus (D-015).
- `host_a`/`host_b`: EGC indices only when `class` is `VALID`; `-` otherwise.
- `policy`: `AB` when `VALID` (both placements endorsed; equal hosts are the
  same placement), otherwise `-`.
- `class`: `VALID` | `INVALID` | `AMBIGUOUS`.
- `rule_ids`: semicolon-separated citation IDs (below).
- `parser`: expected M2 status of the tone-free skeleton (`CompleteValid` or
  `PrefixPossible`) when `VALID`, otherwise `-`. It is not a claim about the
  marked form.
- `product_test`: `orthography_m4_classified::classified_forms_match_product`
  exercises `RestoreRaw` for **all** rows. It does not check normative spelling
  or ordinary resolution. The TSV row keyed by `form` identifies each case. See the
  [integrated execution results](M4_FINAL_EVIDENCE.md#orthography-closure).
- `form_index`: 0-based form number within the skeleton; 0 is the unmarked form
  for open skeletons. Checked skeletons emit exactly acute (index 0) and
  dot-below (index 1), never an unmarked form.
- `skeleton_forms`: number of forms for that skeleton.
- `form_note`: the tone/policy label for `VALID` rows, or
  `not-determinate: <reason>` for others.

Expansion is deterministic: open single-host → 1 unmarked + 5 tones = 6;
open split (`A ≠ B`) → 1 + 2 × 5 = 11; checked → 2 (acute, dot-below). This
reproduces the reviewer's 729-form set exactly.

## Citation IDs used in `rule_ids`

| ID | Source |
|---|---|
| `ORTHOGRAPHY#m2-structure-and-validation` | onset/medial/nucleus/coda definition |
| `ORTHOGRAPHY#tone-placement` | `gi`/`qu`, centering and open-nucleus hosts |
| `ORTHOGRAPHY#m2-implementation-and-table-provenance` | written-rule provenance, `i/y` preservation |
| `README#frozen-scope-and-coverage/nuclei` | verbatim nuclei list |
| `README#frozen-scope-and-coverage/onsets` | empty onset in the onset list |
| `README#deliberately-excluded-limitations` | documented exclusions |
| `README#gate-closure-addendum` | supplement-named insufficient cases |
| `DECISIONS D-015` | EGC-indexed analysis, medial/offglide split |
| `DECISIONS D-016` | conservative recovery, no lexical validity |
| `DECISIONS D-025` | frozen scope; do not expand the spelling contract |

## Documented exclusions (no gap match)

The classifier records exact exclusions from the [corpus limitations](../tests/fixtures/corpus/README.md#deliberately-excluded-limitations) and the [known analyzer over-acceptances](ORTHOGRAPHY.md#m2-implementation-and-table-provenance).
None intersects the pinned 172-skeleton gap. This produces zero `INVALID`
rows; it does not imply that every exclusion is a normative product rejection.
In particular, a corpus-only exclusion does not authorize a new product
negative (D-025). These annotations must be reviewed again if the envelope
changes; the existing three input hashes prevent applying them to an unseen
inventory by accident.

## What this ledger does and does not establish

- It **does** give a reproducible disposition for every one of the 172
  skeletons and 729 forms, with references for the unresolved cells and an
  exact set comparison against the reviewed reporter.
- It does **not** prove the exact accepted inventory. All 172 skeletons remain
  ambiguous; resolving them requires source-backed combination rules and a
  reviewed scope decision, not lexical attestation alone or a cross product.
- The named Rust target checks byte-exact NFD `RestoreRaw` in strict and free
  modes for all ledger rows. No parser status or ordinary Commit output is
  inferred for these ambiguous forms.
- It does **not** touch production tables, the frozen fixtures or either lockfile.

For open decisions on licensing and the separately retained regression rows,
see [Decisions needed for closure](M4_FINAL_EVIDENCE.md#decisions-needed-for-closure).
The independent reviewer reproduced the counts and found that the initial
positive shortlist lacked a consistent licensing rule. The ledger retains the
cases as unresolved; green product tests cannot supply that missing rule.
