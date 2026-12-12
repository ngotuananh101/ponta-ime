# M4 orthography rule-coverage matrix

Scope: [D-027](DECISIONS.md#m4--final-gate-criteria-and-remediation-2026-12-11) replaced the numeric spelling quotas with per-rule-family coverage. This ledger records the mandatory orthography rule families, the independent oracle that specifies each family, the executable test that compares the authored universe with the reviewed corpus and the analyzer, the actual result for this run, and the explicit gap/exclusion class. It is **M4 orthography evidence only**. It does not advance the M4 gate, does not verify input paths, and is not desktop evidence.

For the later independent classification and product-level counterexamples, see [Orthography closure](M4_FINAL_EVIDENCE.md#orthography-closure). The tables below retain the earlier envelope snapshot and its original execution scope; they are not claims of closure.

## Oracle construction and independence

The oracle is `crates/ponta-core/tests/orthography_m4_coverage.rs`. It carries a hand-authored candidate model of the reviewed written rules: 24 ordinary nonempty onsets plus empty/`p` and the `gi`/`qu` special paths, 61 authored rime rows with permitted codas and host offsets, the onglide (medial) licensing exceptions, and the checked-final tone requirement. Candidate membership and expected hosts come **only** from that model.

It never reads `crates/ponta-core/src/orthography/tables.rs` or `ONSETS`/`RIMES`, and never derives an expectation from `analyze()` output. The analyzer is called solely as the *subject* of comparison. A spelling appears in the expected universe only because an authored rule row generates it, so a production acceptance cannot enlarge the oracle. This is the independence requirement in [M4 coverage](M4_COVERAGE.md#approved-rule-based-acceptance).

Provenance of the authored rows: `docs/ORTHOGRAPHY.md` (written rules, known limits), `tests/fixtures/corpus/README.md` (frozen scope and deliberate exclusions), and the reviewed M2 decisions D-015/D-016. No rules, tables or source were copied from another Vietnamese IME.

## Authored universe (rule envelope)

| Family | ID | Written scope | Spellings | Checked skeletons (`P`) | Ordinary (`C`) |
|---|---|---|---:|---:|---:|
| Monophthong nuclei | F1-mono | `a ă â e ê i o ô ơ u ư` + codas | 1,595 | 707 | 888 |
| Open diphthongs / first-vowel hosts | F2 | `ai ao au ay âu ây eo êu ia iu oi ôi ơi ua ui ưa ưi ưu uôi ươi ươu` | 462 | 0 | 462 |
| `gi` with following vowel | F3-gi | `gia`, `giêng`, `giương`, `giêu` family | 97 | 35 | 62 |
| `qu` reserved `u` | F4-qu | Reserved `u` plus the nucleus/coda cells authored in `QU_NUCLEI` | 64 | 27 | 37 |
| Single `y` and loans | F5-y | `y` after `∅ h k l m s t` | 7 | 0 | 7 |
| `oo` loans | F5-oo | `boong`, `xoong` | 2 | 0 | 2 |
| Closed `iê/uô/ươ` | F6-closed | consonant-onset `iê`, `uô`, `ươ` | 389 | 173 | 216 |
| Initial `yê` | F7-yê | `yê` + `c m n ng p t`, `yêu` | 7 | 3 | 4 |
| `oa` | F8-oa | `oa oai oao oay` | 180 | 48 | 132 |
| `oă` | F9-oă | `oă` + `c m n ng t` | 80 | 32 | 48 |
| `oe` | F10-oe | `oe` + `∅ n t` | 48 | 16 | 32 |
| `oeo` | F10-oeo | `oeo` | 16 | 0 | 16 |
| `uâ` | F11-uâ | `uâ` + `n ng t`, `uây` | 64 | 16 | 48 |
| `uê` / `uơ` | F12-uê | restricted `uê`, open `uơ` | 25 | 4 | 21 |
| `uya` / `uyu` | F13-uya-uyu | after `kh` only | 2 | 0 | 2 |
| `uy` | F14-uy | `uy` + `∅ ch nh t` | 66 | 33 | 33 |
| `uyê` | F14-uyê | `uyê` + `n t` | 32 | 16 | 16 |
| **Total** | | | **3,136** | **1,110** | **2,026** |

The table expands to **14,636 distinct lowercase NFC forms** (`2·1110 + 6·(2026−52) + 11·52 = 14,636`: two tones on checked skeletons, six on ordinary rows, and one unmarked plus ten marked forms on each open split `oa/oe/uy` row). This is the exact size of this authored **envelope**, not the exact in-contract inventory, a lexicon claim, or the separate theoretical ceiling of 18,153. `python3 -I tools/m4-compare-spellings.py --list` expands the pinned tone-free inputs into individual canonical forms and prints both set differences. With Unicode 17.0.0 this returned exit 0: 13,907 frozen corpus forms, 729 envelope-only forms, and zero corpus-only forms. Excluding the three held rows leaves 13,893 tested forms and 743 envelope-only forms relative to that subset.

The envelope is stored as a reconstruction pin, `tests/fixtures/corpus/m4-orthography-envelope.tsv` (3,136 rows, 58,382 bytes, FNV-1a 64 `0xee71e76daa3a19bd`, SHA-256 `20666e262d03f0ebc219a33c34894caa957299edd03da7c42845653ff03a67b8`). `committed_envelope_matches_generated_model` regenerates the envelope from the authored rows and requires exact equality, so a hand edit to the fixture alone fails. Do **not** regenerate it from production output.

## Compared artifacts

| Artifact | Rows | Pin | Role |
|---|---:|---|---|
| `tests/fixtures/corpus/m4.tsv` | 2,946 | 51,939 B, FNV `0x64e6e863588014be`, SHA-256 `6cc50bea…c1da` | Reviewed corpus, frozen and unmodified |
| `tests/fixtures/corpus/m4-supplement.tsv` | 18 | 379 B, FNV `0x5ca7bb47e149f261`, SHA-256 `2a6c1208…aa77` | Reviewed supplement, frozen and unmodified |
| `tests/fixtures/corpus/m4-orthography-envelope.tsv` | 3,136 | 58,382 B, FNV `0xee71e76daa3a19bd`, SHA-256 `20666e26…67b8` | New oracle reconstruction pin |

`frozen_fixtures_are_byte_identical` pins lengths and FNV for the two reviewed fixtures, so neither file was edited to make a result pass.

## Missing / excluded classes (two-direction comparison)

The envelope is a strict superset of the reviewed corpus: every reviewed row is an envelope member **with identical A and B tone hosts**. The reverse difference — envelope minus corpus — is **172 tone-free skeletons**. They are reported, grouped by authored family and pinned in `unreviewed_envelope_gaps_stay_explicit_and_classified`; they are **not** silently added to the accepted inventory.

| Family | Gap | Representative spellings | Classification |
|---|---:|---|---|
| F14-uy | 45 | `chuy, chuych, chuynh, chuyt, duych, khuych, khuyt, luyt, nguynh` | `uy` onset/coda candidates not in the frozen corpus |
| F3-gi | 38 | `gie, giem, giôc, giưt, giuông, giươn, giâng` | `gi` with a following vowel across several nuclei, not just `e`/`iê` |
| F4-qu | 25 | `quec, quem, quep, quich, quim, quin, quinh, quych, quêch` | Reserved-`u` cells absent from the review |
| F1-mono | 22 | `ec, en, eng, gich, ginh, gip, git, ip, on, op, up, âc, âng` | Ordinary mono cells the review did not enumerate |
| F14-uyê | 15 | `chuyêt, nhuyên, nuyêt, ruyêt, suyên, truyêt, uyêt, đuyên` | `uyê` onset cells beyond the reviewed ones |
| F2 | 7 | `au, ua, uôi, êu, ưi, ươi, ươu` | Bare (no-onset) open diphthongs |
| F9-oă | 4 | `oăc, oăn, oăng, oăt` | Bare `oă` cells |
| F11-uâ | 4 | `uân, uâng, uât, uây` | Bare `uâ` cells |
| F6-closed | 4 | `uôc, uôm, ươn, ương` | Bare `uô`/`ươ` cells |
| F7-yê | 3 | `yêc, yêng, yêp` | Initial `yê` + checked/`ng` codas |
| F8-oa | 2 | `oao, oay` | Bare `oa` clusters |
| F10-oe | 1 | `oen` | Bare `oe` + `n` |
| F10-oeo | 1 | `oeo` | Bare `oeo` |
| F12-uê | 1 | `uơ` | Bare `uơ` |

Interpretation: the frozen corpus is an **editorial licensing subset per cell** (for example `giêng`/`giêc` are present but `gie` is not; `huê/thuê/khuê` are present although the README excludes `chuê/nguê`). Documented written rules cannot settle which cells a human review deliberately omitted from the accepted inventory versus merely had not enumerated. Therefore **the exact accepted-spelling universe cannot be derived from the documented rules alone**. Reporting the 172-cell difference with its family and provenance is the honest result; inventing a lexicon to close it is not permitted.

## Analyzer agreement (subject, not oracle)

`every_envelope_spelling_is_structurally_accepted_by_the_analyzer` compares all 3,136 envelope spellings against `analyze`:

- status is never `Invalid`; checked skeletons are `PrefixPossible` and all others `CompleteValid`, matching the authored `open/checked` split;
- `tone_target(A, StrictStructure)` and `tone_target(B, StrictStructure)` equal the authored hosts, including the open `oa/oe/uy` split.

Result: **0 mismatches**. `reviewed_corpus_is_a_subset_of_the_rule_envelope` independently checks all 2,964 corpus rows: **0 missing, 0 host mismatches**.

## Production divergence (historical observations, not current V1 licenses)

The counts and grouped examples below identify the pre-alignment snapshot.
They do not classify current V1 members: `quơi`, `bưm`, regular `uê` and the
approved `oo` groups now have independent licenses. Current V1 acceptance is
checked by exhaustive forward and reverse lanes, not by preserving historical
overacceptance. See [final evidence](M4_FINAL_EVIDENCE.md).

`bounded_candidate_space_observation_is_stable` builds a deliberately looser space from the same authored onsets/rimes/codas (13,824 distinct spellings, no licensing filters). Its pre-D-029 observation was `981`; the checked-medial checkpoint observed `1,061` recoverable spellings outside the envelope and `387` complete spellings outside the frozen corpus. Those are historical receipts, not permanent expected validity. The post-review release rerun of the same probe measured 913 and 275 respectively, over the same 13,824 candidates. Neither probe determines membership; that comes from the separate independent V1 inventory.

- **981** accepted spellings lie outside the envelope: 297 `CompleteValid` + 684 `PrefixPossible`.
- **387** `CompleteValid` spellings lie outside the reviewed corpus (90 of them are the classified gaps above; 297 are production-only).
- Grouped `CompleteValid` production-only extras: `other` 150 (e.g. open `bâ`, `câ`; `chưn`, `bưm`-type cells), `uyê` 32 (`quyêm`, `quyêng`, `quyêu`), `uya/uyu` 30, `uê` 27 (`chuê`, `nguê`, `duê`, `luê`), `oo` 21 (`choong`, `coong`), `qu` 16 (`quoi`, `quơi`, `quoong`), `single-y` 16 (`by`, `chy`, `dy`, `phy`), `gi` 5 (`giy`, `giâ`).

The eight historical over-acceptance examples were `quoi, quôi, quơi, quoong, quyêu, quyêng, quyêm, giy`. `historical_omissions_follow_explicit_v1_decisions` now checks their explicit V1 dispositions: independently licensed `quơi` remains complete; the other seven cannot complete within V1. None is rejected merely because the frozen envelope omits it.

## Held rows

`oet`, `pa`, `păng` remain verbatim in `m4-supplement.tsv` (row count and FNV pinned) and are called out explicitly:

- all three are envelope members by the authored rules (`pa/păng` via the `p` loan rows, `oet` via the `oe` checked row);
- `held_rows_are_envelope_members_and_regressions_not_accepted_inventory` asserts they stay in the regression fixture and records their observed status (`oet` = `PrefixPossible`, `pa`/`păng` = `CompleteValid`);
- Their historical hold is preserved as fixture provenance. D-029 independently licenses current `pa`, `păng`, and the `oe+t` cell; only the separately executed V1 lane counts them as current positive coverage, never retroactively as historical evidence.

## Rule-family executable tests

The targeted release run passed 31 tests. This section distinguishes executable envelope checks (`expected`) from product checks (`analyze`). The all-envelope test checks candidate status and A/B hosts; the existing corpus replay checks complete segmentation and rendered output for the frozen rows, not for all envelope-only rows. Envelope exclusion is not evidence of analyzer rejection or literal retention. At this historical matrix checkpoint, product-level negative and boundary coverage was open: F2 had no paired negative in its named test, and several families below checked a neighbor only for envelope membership. For current coverage, see [the paired checks](#product-checks-and-remaining-restriction-gaps) and [V1 controls](#approved-alignment-checks). Existing product tests can supply some pairs (for example `orthography_invariants::written_medials_require_compatible_onsets_and_rimes` rejects `goe` and `gioăn`), but that does not cover all outstanding restrictions.

| Family | Test | Positive examples | Negative or boundary assertions in the named test |
|---|---|---|---|
| F1 mono | `f1_monophthong_nuclei` | 22 example forms in the historical envelope | Historical envelope only: omits `bưm, bưn, bưp`. This is not the D-029 expectation; see the product row below. |
| F2 open diphthongs / offglides | `f2_open_diphthongs_and_first_vowel_hosts` | `ai, ao, mía, mua, mưa` first-vowel hosts; `uôi, ươi, ươu` second-vowel hosts | Analyzer status and A target checked; no paired negative in this test |
| F3 `gi` | `f3_gi_onset_boundary` | `gia, già, giêng, giếng, giương` onset `0..2` | Analyzer: `gi, gìm, gìn` onset `0..1`, `gii` invalid; envelope excludes `giy` |
| F4 `qu` | `f4_qu_reserved_u_and_closed_quă` | `qua quá quy quý quýt quyên quyêt quăn quăng quâ` | Analyzer: `quă` prefix, `quia, quiu, quiêng, quiêu` invalid; envelope excludes `quă, quăm` |
| F5 loans / `y` | `f5_loans_and_single_y_onset_subset` | `boong, xoong`; `y hy ky ly my sy ty` | Envelope only: excludes `coong, oong, quoong` and `by chy dy phy ry thy try vy xy đy` |
| F6 closed | `f6_closed_diphthongs` | `tiêu` in envelope; analyzer checks hosts for `tiếng, muôn, được, người` | Envelope only: excludes bare `iê`, `qiê`, `uôch`, `ươnh` |
| F7 initial `yê` | `f7_initial_yê_family` | `yên, yêu, yêng` host 1 | Envelope only: excludes `byên, myên, tyên` |
| F8 `oa` | `f8_oa_family_split_and_convergence` | `hoa` 1/2, `hoan` 2/2, `oai, ngoai, oay` | Analyzer checks host convergence; envelope excludes `hoap, coa, koa, gioa, phoa` and includes `boa` |
| F9 `oă` | `f9_oă_family` | `oăn, oăng, oăm, oăc` | Envelope only: excludes bare `oă` and `oăp` |
| F10 `oe` | `f10_oe_family` | `khoe` 2/3, `khỏe` 2/3, `khoen` 3/3, `khoeo` 3/3 | Envelope only: excludes `goe` (the separate invariant cited above checks the analyzer) |
| F11 `uâ` | `f11_uâ_family` | `uân, uâng, uât, uây, tuần, tuây` | Envelope only: excludes bare `uâ` |
| F12 `uê` | `f12_uê_family_restrictions` | `uê, huê, thuê, khuê, huênh, tuêch, uơ` | Envelope only: excludes `chuê, nguê, duê, luê, suê, quêu` |
| F13 `uya/uyu` | `f13_uya_uyu_kh_only` | `khuya, khuyu` | Analyzer: `khyu` invalid; envelope excludes bare and other-onset variants |
| F14 `uy` | `f14_uy_family` | `uy` 0/1, `uynh`, `uych`, `uyên` 2/2, `thuy` 2/3 | Envelope only: excludes `buyn, muyn, phuyn` |
| `gi`/`qu` special paths | `envelope_has_no_orphaned_derived_special_paths` | `gia, giêng, giương, quyên, quýt, quâ, quăn` | Envelope only: excludes `quyêu, quyêng, quyêm, giy, khyu, quă` |

## Tones, checked finals and policies

| Obligation | Test | Result |
|---|---|---|
| Checked finals as prefixes | `checked_finals_are_prefixes_without_acute_or_dot_below` | `bat bac bap bach quyêt uych giêp ươp` = `PrefixPossible`; acute/dot-below = `CompleteValid` |
| Wrong tone on checked final | `wrong_tones_on_checked_finals_are_not_complete` | `bàt bảt bãt bàc bảc bãc` stay `PrefixPossible` with a recoverable host |
| Free vs strict marking | `free_and_strict_marking_differ_only_on_undefined_structure` | `hoa/quyên/giếng` agree; `DĐâ` strict `None`, free `Some(2)`; bare `qu` never hosts |
| Case and normalization | `case_and_normalization_do_not_change_the_analysis` | NFC/NFD/lower/upper analyses identical for six spellings |
| Invalid sequences | `invalid_sequences_have_no_structure_or_target` | 22 forms (incl. empty, `hoap, muy, buyn, phoa, khyu, gii, quia, cê, ka, gê, gha, ngha, qa, coa, cuê`) are `Invalid` with no A/B strict host; this test does not assert `structure()` |
| Envelope shape | `envelope_only_contains_documented_families_and_counts` | 17 families exactly; all lowercase NFC tone-free; 1,110 checked / 52 split / 1,974 other; universe 14,636 |
| Corpus alignment | `corpus_rows_align_with_the_authored_structure` | every corpus row lowercase with in-range ordered hosts |

## Reproduction

All commands run in the isolated worktree on Rust/Cargo `1.98.1`, offline:

```sh
cargo test -p ponta-core --test orthography_m4_coverage --locked --offline   # 31 passed
cargo test -p ponta-core --locked --offline                                  # 161 passed
cargo clippy -p ponta-core --all-targets --locked --offline -- -D warnings    # exit 0
cargo fmt --all -- --check                                                   # exit 0
```

## Prior gate disposition

1. At the earlier envelope checkpoint, the 172 envelope-only skeletons had not been classified for acceptance. Some are already `CompleteValid` in production; this is not a claim that all of them act as safe prefixes. Their presence in the envelope is not approval or evidence of exact inventory coverage.
2. The 297 production-only `CompleteValid` observations are divergence candidates, not 297 proven spelling defects. Eight known examples are already documented in the written contract. Distinguish intended exclusions, supported spellings missing from the oracle, and actual rule defects before changing any table.
3. Keep `oet`, `pa` and `păng` in the preserved regression fixture, without promoting them to independently verified positives.

At this historical checkpoint, the exact inventory and some mandatory product-level restriction checks remained open. These artifacts did not change production spelling semantics, the pinned legacy fixtures, or the acceptance criteria.

## Orthography closure follow-up

This section preserves the pre-alignment review findings and local contrasts. See [approved alignment checks](#approved-alignment-checks) and [M4 status](STATUS.md) for current disposition.

The historical [classification ledger](M4_ORTHOGRAPHY_CLASSIFICATION.md) lists all 729 gap forms (172 skeletons) as `AMBIGUOUS`, apart from 14 separately held regression forms. The initial 66-form positive proposal did not survive independent review. `orthography_m4_classified::classified_forms_match_product` checks byte-exact raw restoration for every historical gap and held form, not parser licensing. The F1 row below records the later D-029 rule and does not redefine the frozen envelope.

### Product checks and remaining restriction gaps

This table records the pre-alignment assessment, not current gate blockers. It still identifies executable F1–F14 contrasts; the [approved alignment checks](#approved-alignment-checks) add controls for the finite rules that were previously open.

All eight tests in [`orthography_m4_paired`](../crates/ponta-core/tests/orthography_m4_paired.rs) passed in the targeted release run. Test IDs below are in that target unless qualified otherwise. Direct checks call `analyze`; input checks additionally feed Telex/VNI `Event::Text` to `Engine`, then independently assert `RestoreRaw`, Commit and space pass-through. `PASS` applies only to the named product check, not all membership decisions for a family. Anchors are the [written rules](ORTHOGRAPHY.md#m2-structure-and-validation), [tone contract](ORTHOGRAPHY.md#tone-placement), and [authored corpus scope](../tests/fixtures/corpus/README.md#frozen-scope-and-coverage). The frozen corpus supplies positive controls, not an implied rejection rule for missing cells.

| Family | Tested positive ↔ negative or boundary | Product test ID and result | Remaining scope |
|---|---|---|---|
| F1 mono, D-029 | `ừm/hừm/bưm/bưn` complete; `bứp` ↔ `bứt`, `bựp` ↔ `bực` with the same checked tone; `búp` ↔ `bứp` changes only the horn; `cướp` confirms `ươp` is not affected. No-tone `bưp` invalid vs recoverable `bup/bưt/bưc/cươp`. | `f1_single_horn_coda_licensing_and_raw_resolution`: PASS for fixed parser expectations, both methods × A/B × strict/free, NFC/NFD preservation, exact raw, Commit and pass-through. `engine_m4_corpus::d029_horn_examples_extend_frozen_positive_coverage` replays all six tones for four new D-029 skeletons. | The F1 rule is explicit and tested; the remaining monophthong inventory must still be proven independently. |
| F2 open diphthongs | `mía/múa/mứa` ↔ `mían/múan/mứan`; `miến/muốn/mướn` keep the same onset, acute tone and ordinary `n` but use closed rimes | `f2_open_diphthongs_do_not_take_the_closed_rime_coda`: PASS for hosts, rejection and both methods × A/B × strict/free | The paired-negative finding is exercised independently; this does not classify omitted onsetless rimes. |
| F3 `gi` | `gì` ↔ `già` boundary, `giếng` shared `i`, `gì` ↔ `gii` | `gi_and_qu_glide_boundaries_are_structural`: PASS | **OPEN:** exact `gi` cells and documented `giy` divergence. |
| F4 `qu` | `qu` prefix with no host; `quí` ↔ `quía/quíu`; `quyên` vs prohibited `iê` path (`quiếng`); `quiếu` invalid; `quýt` has medial `u` | `gi_and_qu_glide_boundaries_are_structural`: PASS; historical `f4_qu_reserved_u_and_closed_quă` also runs | **OPEN:** exact `qu` coda/rime licensing and documented extra `qu` forms. |
| F5 single `y`, `oo` loans | `quýt` ↔ `hýt`; `boong/xoong` have the second `o` host and `boongn` adds an invalid trailing consonant | `gi_and_qu_glide_boundaries_are_structural`, `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS for these restrictions | **OPEN:** editorial onset subset for `y` and `oo`; doubled final is not proof of a loan-only onset rule. |
| F6 closed | `tiếng` ↔ `tưếng`; same-coda/tone controls in F2 | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`, `f2_open_diphthongs_do_not_take_the_closed_rime_coda`: PASS | **OPEN:** complete closed-rime coda and zero-onset inventory. |
| F7 initial `yê` | `yên` ↔ `byên`; `quyên` is a distinct reserved-`u` positive | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`, `gi_and_qu_glide_boundaries_are_structural`: PASS | **OPEN:** exact coda combinations. |
| F8 `oa` | `hoa` ↔ `coa/koa`; open `hòa/hoà` vs closed `hoàn` with relocated tone | `front_vowel_and_medial_constraints_have_paired_controls`, `onglide_policies_converge_only_on_licensed_closure`: PASS | **OPEN:** full `oa` rime/coda and onset exception scope; an unmarked `hoap` does not isolate the coda rule. |
| F9 `oă` | `ngoắt` ↔ `gioắt` (medial onset); `hoắt` ↔ `hoăt` (checked tone) and `hoắcht` (extra final) | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS | **OPEN:** independently licensed finals, e.g. `oă+p` with legal checked tone. |
| F10 `oe/oeo` | `khoe` ↔ `goe`; `khoe` vs `khoẻn` convergence; `khoeo` ↔ `khoeon` | `front_vowel_and_medial_constraints_have_paired_controls`, `onglide_policies_converge_only_on_licensed_closure`, `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS | **OPEN:** exact remaining `oe/oeo` scope, including held `oet`. |
| F11 `uâ` | `tuất` ↔ `tuấch` (same acute, changed final) and `tuât` (checked-tone boundary) | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS | **OPEN:** exact zero-onset scope, including `uây`. |
| F12 `uê/uơ` | `huênh` ↔ `huêm` (changed final), `tuếch` ↔ `tuêch` (checked-tone boundary) | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS | **OPEN:** written onset scope for `uê` and `uơ` cell licensing. |
| F13 `uya/uyu` | `khuyu` ↔ `khyu` (missing medial); `khuya` positive | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS for medial only | **OPEN:** general `kh`-only assertion is an editorial scope claim, not a verified production restriction. |
| F14 `uy/uyê` | `buýt` ↔ `buýn` (changed final); `tuyết` ↔ `tuyêt` (checked tone); `uyên` ↔ `uyênm` (extra final); `uy` vs `uỳnh` convergence | `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`, `onglide_policies_converge_only_on_licensed_closure`: PASS | **OPEN:** exact onset and coda list; doubled final is not a test of a narrow `uyê` coda allowlist. |
| Cross-family | Front-vowel `c/k`, `g/gh`, `ng/ngh` in both directions; each checked final with all six tones; one vs multiple eligible vowels on invalid input; over-limit unit | `front_vowel_and_medial_constraints_have_paired_controls`, `checked_coda_tone_is_tested_with_the_same_skeleton`, `free_fallback_requires_one_eligible_vowel`, `unsupported_shape_and_coda_boundaries_do_not_guess_a_repair`: PASS | These are validation/preservation checks, not additional accepted syllables. |

The later [`orthography_m4_v1_pairs`](../crates/ponta-core/tests/orthography_m4_v1_pairs.rs) target adds three independently reviewed product tests (release: 3 passed, none failed or ignored). Its scope is deliberately local, not a complete profile claim:

| Rule | Test ID | Actual coverage and limits |
|---|---|---|
| Reserved `qu` with supported `ơ` / `ôc` anchors | `qu_open_horn_and_checked_supported_anchors_do_not_regress` | Analyzer status, exact segmentation and A/B hosts for `quơ` and `quốc`; Telex `quow` / VNI `quo7` exercise `quơ` preedit, raw, restoration, Commit and space pass-through across policies/modes. `quốc` is analyzer-only in this test. |
| Checked tone after reserved `u` + single `i` | `reserved_qu_glide_takes_a_checked_coda_after_single_i` | `quít/quịt` complete vs `quit/quìt/quỉt/quĩt` recoverable; exact segments/host. Actual method traces cover acute/dot and unmarked `quit`; other wrong-tone traces are analyzer-only. |
| Front-vowel onset spelling | `front_vowel_i_and_y_take_the_k_gh_ngh_allomorphs` | `ki/ci`, `ky/cy`, `ghe/ge`, `nghe/nge`, `nghi/ngi`, with marked controls. Positive method traces plus strict `cis/ci1/ngis/ngi1` preserve literal tone keys and exact raw at all resolutions. |

These three tests use the accepted written rules and explicit supported anchors, not the candidate-profile draft, parser output, or a corpus membership filter. They do not adjudicate the remaining finite onset/rime/coda cells.

The [V1 inventory](ORTHOGRAPHY_PROFILE_V1.md) has a distinct exhaustive Rust lane. The following two paragraphs describe pre-alignment checkpoints. The first run found missing production cells `oa+p`, `oă+p`, `uâ+c`, and `uy+p` across 64 written stems. The focused `checked_medial_cells_require_both_a_licensed_coda_and_tone` test adds four independently specified acute/dot controls, same-skeleton grave prefixes and forbidden `c`-medial contrasts. Its baseline run failed on `hoáp`; after the four table edits the paired target and the full forward profile lane pass. Scope and reverse-conformance review remain open; see the [repair receipt](M4_FINAL_EVIDENCE.md#checked-medial-repair-and-two-direction-conformance).

`written_medial_anchors_survive_editorial_scope_limits` passed for `tuệ`, `nhuệ`, `nguệch`, `quắm` and `quạu` on the unchanged core. The F4/F12 controls type each spelling with shape and tone commands in both methods, across A/B and strict/free, with Commit, exact raw restoration and space pass-through. `cuệ` and `quạut` are analyzer-only exclusions in that test. This checks the [written-anchor correction](M4_FINAL_EVIDENCE.md#written-anchor-correction-december-12), not every `uê` final or `qu` nucleus. A [follow-up](M4_FINAL_EVIDENCE.md#loan-and-reserved-glide-anchor-follow-up) adds typed `quào` to F4 and verifies the F5 compatibility anchors `choòng`, `goòng`, `soóc`, `voọc`, `pê`, and `pi` in `written_loan_anchors_keep_their_hosts_and_raw_input`. The `oo` rows use Telex imported NFD text and VNI command traces, not an override of Telex repeat escape. This is positive and preservation evidence; it does not resolve the analyzer's overacceptance of unlicensed loan-onset cells.

### Approved alignment checks

| Rule | Independent product contrast | Limitation |
|---|---|---|
| V1-P / V1-COMPAT | `p_compatibility_uses_ordinary_rows_and_only_the_named_medial_exception`: `pin/pa/păng/pê/píp/poa`; `poan/puê/pếc` not complete, `pứp` Invalid, `pip` recoverable. | Not a lexical or proper-name inventory. |
| V1-OO / V1-ALL / D-008 | `oo_grouped_codas_and_telex_escape_preserve_exact_input`: VNI and marked imports, grouped `gi/p`, acute/dot against unmarked and other tones, empty/`qu`/wrong-final contrasts, `koong` Invalid. `xoong` transforms to `xông` in Telex; `xooong` escapes, and `xooongs` does not decode `s`. | Literal doubled `o` is excluded from the unescaped Telex stem-feed lane. |
| V1-GI / V1-GI-SCOPE (F3) | `gi_single_i_recovers_a_partial_ch_coda`: `gích/gịch` complete, `gíc/gịc` recoverable, `ngíc/gii` Invalid. Both methods exercise strict raw resolution and completion by adding `h`. `finite_v1_bounds_do_not_license_unrelated_complete_shapes` pairs `giêu` with noncomplete `giy/giyêu`. | A noncomplete `g+i` string does not violate the front-vowel allomorph rule by itself. |
| V1-QU / V1-OPEN-CODA | `reserved_qu_eu_keeps_host_and_explicit_tones_across_unicode_and_methods`, `reserved_qu_eu_edits_keep_exact_provenance`: six tones, absolute host 2, both methods, upper/lowercase NFC/NFD, replacement, Undo, Backspace, RestoreRaw; `quêun` Invalid, `quyêu` not complete. | Reserved `u` never becomes a tone host. |
| V1-OA-SHORT / V1-UA | `checked_medial_shape_commands_follow_ascii_key_order`: Telex and VNI plain-ASCII shape commands, tone before/after the coda, byte-exact intermediate states, both policies/modes, Commit, RestoreRaw and space pass-through. | Complements the imported-glyph and checked-tone pairs. |
| V1-SHORT-BARE and finite bounds | `finite_v1_bounds_do_not_license_unrelated_complete_shapes`, plus separate ASCII and imported preservation tests in `orthography_m4_v1_scope`: `â/ấ/quâ/bâm` vs `bâ/pâ`; `uốp`, `đy`, `duya`, `chuyêm`, `quyêm` not complete. | `OUTSIDE_V1_PROFILE` is a finite support decision, not a general spelling verdict. |

CV-05 combines the earlier F1–F14 executable contrasts with the new controls, rather than treating historical exclusions as tests. F3 uses `giêu/giyêu` and the partial-`ch` trace; F4 uses `quyên/quyêm` and `quêu/quêun`; F5 uses `hy/by` and `boong/koong`; F6 uses `uốt/uốp`; F8/F9/F11/F14 use the checked-medial pairs with legal acute and dot tones, wrong tones and wrong allomorphs; F13 uses `khuya/duya`; F14 also uses `chuyên/chuyêm`. F1/F2/F7/F10/F12 retain their named product contrasts above; the forward lane additionally replays licensed bare `uây`, checked `oet` tones and the `uơ` anchor. These are family-level controls, not exhaustive input-order coverage.

The full profile replay and reverse test pass in both directions; see the [post-review checkpoint](M4_FINAL_EVIDENCE.md#post-review-alignment-checkpoint). The [older closure](M4_FINAL_EVIDENCE.md#orthography-closure) remains historical. Neither a green boundary nor a negative for an unrelated restriction substitutes for an independently specified licensing contrast.
