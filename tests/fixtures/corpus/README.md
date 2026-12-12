# M4 independent authored structural corpus

This directory holds the M4 structural corpus. It is authored by the PontaIME
team from written-Vietnamese spelling and phonotactic rules, not copied,
filtered, or regenerated from production tables, lexicons, dictionaries, other
IMEs, or third-party corpora. It is data for structural checks; it is not a
lexicon and does not attest that a spelling is an actual word.

## Status

Frozen dataset for the M4 supported-scope checks. The SHA-256 of `m4.tsv` is
`6cc50bea241d43d852dab06ba8644508fc40a2aa7f2e501af618c8a4e693c1da`.

## Format (`m4.tsv`)

UTF-8, LF, no BOM. `#` starts a comment line. Every other line has exactly
seven TAB-separated fields:

```text
spelling<TAB>host_a<TAB>host_b<TAB>onset_len<TAB>medial_len<TAB>nucleus_len<TAB>coda_len
```

- `spelling`: tone-free lowercase spelling in NFC. It may contain shaped vowels
  (`ă â ê ô ơ ư`) and `đ`. Every glyph is a single Unicode scalar and also a
  single extended grapheme cluster, so scalar, byte-free indices are EGC
  indices for this file. Lengths are counts in that unit.
- `host_a`, `host_b`: zero-based index of the tone target under tone policy A
  and B respectively. Where the hosts differ (open `oa/oe/uy` with a tone-eligible
  medial), A targets the written medial and B targets the nucleus. The reserved
  `u` of `qu` is never eligible.
- `onset_len`, `medial_len`, `nucleus_len`, `coda_len`: the split of the
  spelling. `onset_len + medial_len + nucleus_len + coda_len == length`.
  `medial_len` is 0 or 1 (`o`/`u` onglide, or the `u` of `qu`). `nucleus_len`
  counts every written vowel of the nucleus, including an offglide written as a
  vowel (`ai`, `ươi`). `coda_len` counts trailing consonants only and is the
  literal trailing text (`m n ng nh p t c ch`). `đ` is a one-character onset.

Tone eligibility is inferred from the coda text, not stored per row:

- A checked final (`p`, `t`, `c`, `ch`) contributes only `sắc` (acute) and
  `nặng` (dot below) as complete structural positives. A tone-free row is a
  skeleton, not a complete positive for a checked final.
- Every other row contributes all six tones (five marked plus unmarked `ngang`).

The runner tests lowercase and all-uppercase expansions. It assembles NFC and
NFD expectations using the independent CPython-derived Unicode glyph fixture.
Normalization and case variants are not additional lowercase syllables.

## Frozen baseline coverage

- Tone-free skeletons: 2,946, including 1,023 checked finals and 44 open
  rows with split tone hosts.
- Lowercase NFC structural spellings: 13,804, deduplicated across tones and
  the two placements (`2 × 1,023 + 6 × 1,923 + 5 × 44`). Case-sensitive NFC
  spellings: 27,608.
- Distinct raw sequences: 49,530 Telex and 49,554 VNI.
- Distinct input/options scenarios: 199,880 Telex and 199,976 VNI.
- Logical events checked: 1,113,200 Telex and 1,113,856 VNI.

These counts are baseline metrics, not acceptance quotas. The [approved M4
criteria](../../../docs/M4_COVERAGE.md#approved-rule-based-acceptance) require
independent rule coverage and comparison against an independently specified
inventory. Options and case are reported separately; unconstrained cross
products are not positive evidence.

## Gate-closure addendum

`m4-supplement.tsv` is a separate, hand-authored fixture using the same format. It does not modify the frozen rows. `boa`, `poa` and `voan` exercise the labial onglide exceptions documented in [Orthography](../../../docs/ORTHOGRAPHY.md#m2-implementation-and-table-provenance). The other rows have concrete written anchors: `giũa` for `gi` plus the open `ua` nucleus, `quít` for the reserved `u` with an `i` nucleus and checked ending, `oẹt` for medial `o` and checked `oe`, and `tuýt` for medial `u` with a checked `uy` after a written onset. `pa`, `pin`, `pô`, and `păng` exercise explicit borrowed `p`-onset spellings. Initial `uê` (e.g., `uế`), `uy` (e.g., `ủy`/`uỷ`), `uych` (e.g., `uỵch`), `uynh` (e.g., `uỳnh`) and `uyên` (e.g., `uyển`) cover no-onset lanes with different onglide and host rules. `ươm` and `ươp` (e.g., `ướp`) contrast sonorant and checked codas in a no-onset centering rime. These examples are structural anchors, not a word list or claims about the attestation of each generated tone. The expected segmentation and hosts were authored from the written rules, not exported from an analyzer. A larger trial passed with additional combinations; ambiguous or insufficiently justified combinations were left out despite passing (e.g., `giưt`, `quych`, `quêch`, `quơn`, `uyêt`). Neither orthography rules nor the baseline fixture were widened.

The addendum has 18 rows (five checked, three split-open), 379 UTF-8 bytes, FNV-1a64 `0x5ca7bb47e149f261` and SHA-256 `2a6c120808314e33bbcf688194df2ea0f15a5ac2cb1df94688deb5130739aa77`. It adds 103 lowercase NFC spellings (`2 × 5 + 6 × 13 + 5 × 3`), 206 case-sensitive NFC spellings, and 240 raw strings and 1,080 settings-aware scenarios per method in the stem-feed test. The original and supplemental stem feeds share no raw strings. The supplemental stem feeds execute 5,312 events per method. These counters describe the pinned tested snapshot. The orthography review held `oet`, `pa` and `păng` out of the proposed accepted inventory pending stronger support; those rows remain in the regression fixture.

### ASCII command paths

The checked-in v1 generator, `crates/ponta-core/tests/support/m4_paths.rs`, is a project-authored test utility, not the original TSV generator. It expands the authored rows with explicit Telex/VNI key templates for circumflex, breve, horn and stroke, including joint versus incremental `ươ`. It models each intermediate untoned surface, applies a declared tone host from the authored table at each toned prefix, and uses the same frozen Unicode glyph oracle to render expected NFC. Every event checks the previous/new revision and composition, raw bytes, disposition and commit; the final commit must match the independently authored spelling and clear the snapshot. The engine does not supply expected states or decide which cases enter the generator.

This lane uses lowercase strict NFC and adds policy B only where an intermediate or final tone host differs. It tests tone placement around coda letters only when all toned prefixes are independently covered. It does not generate arbitrary pre-shape orders: a separate lane with four scripts, each translated into both methods, explicitly models tone before circumflex, horn and breve. Adjacent literal `oo` is excluded from Telex and a solitary non-`qu` `uơ` horn is excluded from the ASCII templates; the latter stays covered by glyph feeds. ASCII late tone feeds with no shape command are not repeated in the generator. Any actual overlap with stem feeds is tested against both oracles but counted only once in the union.

The v1 generator source SHA-256 is `668cc333a48ff61688498e4b9332fcc97455236959adb496d20af42bad14b2c2`. The generated lane checks 101,093 key/commit events per method. Its intersection with the stem-feed union is 1,703 raw strings and 1,703 settings-aware scenarios per method. The tone-first lane adds four disjoint strings and scenarios (18 events) per method. Total corpus replay events (including rechecked overlaps): 1,219,623 Telex and 1,220,279 VNI. Five separate tests with ten literal/state traces add no positive count.

| Lane | Raw Telex | Raw VNI | Telex scenarios | VNI scenarios |
|---|---:|---:|---:|---:|
| Frozen stem feeds | 49,530 | 49,554 | 199,880 | 199,976 |
| Supplemental stem feeds | 240 | 240 | 1,080 | 1,080 |
| ASCII generated, before intersection | 14,538 | 14,538 | 15,075 | 15,075 |
| ASCII generated, net new | 12,835 | 12,835 | 13,372 | 13,372 |
| Explicit tone before shape, net new | 4 | 4 | 4 | 4 |
| **Deduplicated union** | **62,609** | **62,633** | **214,336** | **214,432** |

The frozen replay union covers **2,964 skeletons, 13,907 lowercase NFC spellings and 27,814 case-sensitive NFC spellings**. This historical execution total includes the regression-only `oet` (2 lowercase forms), `pa` (6), and `păng` (6). Excluding those rows leaves **2,961 skeletons and 13,893 lowercase NFC forms** in the non-held corpus; the raw and scenario totals above are for the full frozen replay, not the non-held subset. No regression-only form is positive spelling evidence. A separate CPython Unicode 17.0.0 expansion from the TSV hosts and legal marks reproduced both distinct spelling counts without the Rust renderer. ASCII paths end at the same authored spellings and do not add spelling credit. The raw totals include byte-distinct upper-case and decomposed inputs; neither settings variants alone nor negative controls add raw credit. The [inventory comparison](../../../docs/M4_FINAL_EVIDENCE.md#orthography-closure) documents coverage and exclusions, rather than treating these totals as exhaustive.

The historical [orthography classification ledger](m4-orthography-classification.tsv) accounts for every missing candidate at the pre-D-029 checkpoint. Its 729 gap forms and 14 held forms run as raw-restoration cases, not positive spelling or ASCII-path credit. See [classification and provenance](../../../docs/M4_ORTHOGRAPHY_CLASSIFICATION.md).

`m4-v1-horn.tsv` is a separate seven-column D-029 fixture. Its four rows (`bưm`, `bưn`, `hưm`, `ưm`) come from the maintainer's explicit structural examples, not a dictionary, the old envelope, or parser output. The same stem-feed runner tests all six tones for each row, across NFC/NFD inputs and outputs, lowercase and uppercase, both methods and both validation modes. These 24 lowercase NFC forms are disjoint from the 13,907 historical forms and from the historical candidate envelope. They are positive coverage for the explicit examples, not a claim that four rows exhaust the simple-`ư` rule. The 14 held regressions are unchanged and still excluded from positive counts.

### Aligned complete-profile lane

`m4-v1-expected.tsv` and `m4-v1-classification.tsv` are project-authored generated fixtures from the [finite profile](../../../docs/ORTHOGRAPHY_PROFILE_V1.md), not extensions to `m4.tsv` or `m4-supplement.tsv`. Regenerate or check them with `python3 -I tools/m4-v1-profile.py --write` or `--check`. The expected inventory is constructed before opening historical inputs; the census then classifies all canonical historical candidate forms and preserves their historical family labels. Its test references are obligations, not execution receipts. The aligned inventory contains 3,460 skeletons / 16,024 lowercase NFC forms; the actual forward/reverse results are tracked in [M4 status](../../../docs/STATUS.md). All 14,636 historical candidate forms and the 14 held forms now have independent licenses in V1; the latter retain their original regression-only provenance in the frozen comparator baseline.

## Frozen scope and coverage

- Onsets: `"" b c ch d đ g gh h k kh l m n ng ngh nh ph r s t th tr v x`.
  Spelling-conditioned allomorphs are honored: `c` before non-front vowels,
  `k` before front vowels, `g`/`gh`, `ng`/`ngh`.
- `gi` onset: `i` belongs to the onset before a following vowel (`gia`, `giêng`,
  `giương`). Bare `gi`, `gim`, `gin` are the `g` onset with an `i` nucleus
  (`gì`, `gìm`, `gìn`).
- `qu`: `q` onset plus `u` medial (`qua`, `quăn`, `quy`, `quyên`, `quyêt`,
  `quơ`, `quy`). The reserved `u` is never a tone host in these rows.
- Nuclei: monophthongs, open diphthongs (`ai ao au ay âu ây eo êu ia iu oi ôi
  ơi ua ui ưa ưi ưu`), closed diphthongs/triphthongs (`iê uô ươ` plus
  `iêu uôi ươi ươu yê yêu`), and onglides (`oa oai oao oay oă oe oeo uâ uây uê
  uơ uy uya uyê uyu`).
- Onset/nucleus/coda licensing is authored, not a full cross product. Examples
  of intentional restrictions: labial onsets do not take an arbitrary onglide
  (only listed loan forms); `c`/`k` do not take a written onglide; `uya`/`uyu`
  only after `kh`; written `y` as a nucleus only after a listed onset subset.
- Loan spellings retained explicitly: `buyt`, `phuy`, `boong`, `xoong`.
- Tone hosts: `ê` in `iê`, `yê`, and `uyê`; `ô` in `uô`; `ơ` in `ươ`;
  those hosts remain when an offglide follows. Open `ia/ua/ưa` target their
  first vowel. Open `oa/oe/uy` with a tone-eligible medial use that medial
  under policy A and the nucleus under policy B.

## Historical exclusions (frozen pre-D-029 inventory)

These exclusions describe only the original frozen TSV, not the current V1
profile or parser. D-029's [finite profile](../../../docs/ORTHOGRAPHY_PROFILE_V1.md)
supersedes its editorial scope: `oa+p`, `oă+p`, `uâ+c`, `uy+p/n`, regular
`uê`, `quăm`, ordinary non-medial `p`, `oo+c/ng` onset groups and `quêu` have
separate current rules and tests. Historical fixtures remain byte-identical.
No missing dictionary entry establishes invalidity.

The historical restrictions below must not be used as current licensing rules:

- Historically omitted `oap`/`hoap`. V1-OA now licenses `oa+p`; the historical
  absence is not a prohibition or a claim that no written usage exists.
- `muy*`, `vuy*` and a broad labial + `uy` family. Only `buyt` and `phuy` are
  retained as loan spellings.
- Open `quă` and `quă` + `m`. The written rime is `quăn`, `quăng`, `quăp`,
  `quăt`, `quăc` in this inventory; `quă` alone is not licensed.
- `uê` after onsets other than the listed `h kh th` (open), `ch h kh t`
  (`uêch`), `h` (`uênh`). `chuên`, `thuên`, `khuên`, `nguên`, `huên` are not
  licensed because those spellings conventionally use `uyên`/`uyêt`.
- `uya`/`uyu` after anything but `kh`; broad `uy` codas beyond the listed
  `nh`, `t`, `ch` families.
- `oo` in general (only `boong`, `xoong`); the rows use the second `o`. Both
  rows participate in structure and VNI checks. The runner excludes 96 Telex
  input/options scenarios for these stems: adjacent `oo` invokes a shape
  command and the repeat escape locks out subsequent tone commands. An
  authored Telex trace tests that escape separately.
- The TSV itself does not store intermediate states or event scripts. The
  runner expands it across strict/free validation, NFC/NFD, case, and
  supported early/late tone orders. Unsupported inputs, mode changes, and
  controls are covered by separate authored and generated tests.

## Provenance

- Rules are the author's own statement of standard written Vietnamese
  orthography and phonotactics, cross-checked against the project's
  [orthography notes](../../../docs/ORTHOGRAPHY.md) for the glide/nucleus/final
  model, the checked-final tone restriction, and `gi`/`qu` behavior. That
  document cites public secondary references (Wikipedia *Vietnamese phonology*
  and *Vietnamese alphabet*, VOER tone-placement rules) as facts only.
- The source rules and expected fields are not generated from production
  tables or analyzer output. Draft comparisons exposed disagreements around
  labial + `uy`, open `quă`, and `uê`/`uyê` onset and coda restrictions. The final
  inventory takes the conservative, explicitly listed scope above; it does not
  establish that excluded forms are invalid or that the production inventory
  is exhaustive. The runner does not discard rejected rows. CPython
  `unicodedata` spot checks checked normalization and tone-mark absence
  independently of Rust.
- No license is claimed for third-party facts; see the project license blocker
  (D-002). This file is project-authored data and carries the repository's
  license once one is chosen.

## Validation

A row is well formed when: seven fields; `onset_len + medial_len + nucleus_len +
coda_len == len(spelling)`; hosts are in range and point at a vowel glyph;
`host_a <= host_b`; `host_a != host_b` only when `coda_len == 0`; the coda text
is a trailing consonant string; the spelling is lowercase NFC with no tone
mark. The frozen TSV is the test input; the scratch generator is not shipped
or needed to run tests. The lead reproduced all 2,946 data rows byte for byte
with the specialist's independent CPython generator during the original M4 work. The generator was a scratch script; its original version/source was not recovered during gate closure. The frozen input is identified by its byte checksum, not by attributing it to the later path generator. The independent 144-row Unicode glyph fixture (`../unicode/glyphs.json`) uses CPython Unicode 17.0.0 and has SHA-256 `5e51fee7ffead2f5515ac6fc9ba7666990b1c067b6314b5a95170fd741f2e259`. The SHA-256 of the UTF-8 LF data rows alone is
`7beb1f9dac4981b836785ec4db845de24857da243fc04c3c089eaa2878eb48a9`. The retained local `generated.tsv` and `frozen-data.tsv` in `/tmp/ponta-m4-regeneration.lupkLgsM` both still match that hash and `cmp` exited 0 during the follow-up; they do not restore the missing source of the original generator.
