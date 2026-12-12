# PontaIME V1 orthography profile

Status: **approved finite product scope, not acceptance evidence**. D-029 and
its alignment follow-up record the maintainer's decisions and the lead's
bounded compatibility rulings. See [M4 status](STATUS.md) for execution and
review evidence. A source describes linguistic facts; this profile deliberately
states a finite written product grammar, not a dictionary or a claim about
every dialect, proper name or loanword.

## Authority and provenance

- **S-RHYME:** [written rhyme reference](https://s.ngonngu.net/syllables/rhymes/).
  Consulted for the main-vowel/final distinction, written medial variants and
  the separation of `ư`, `ưa`, `ươ`. It is not an onset-by-rhyme grammar. No
  third-party table, dataset or source code is incorporated. The rules below
  are project-authored, with explicit compatibility selections rather than an
  automatic transcription of that reference.
- **KANG-3:** [Kang, Phạm and Storme, section 3](https://www.yoonjungkang.com/uploads/1/1/6/2/11625099/mitphonologyproceedingsvietnamese_really_final.pdf).
  Hanoi phonotactics are a secondary cross-check, not a universal written
  prohibition. Its description of labial finals after /ɯ/ does not override
  the maintainer's written `ư+m/n` decision.
- **TUOITRE:** [written `ừm` discussion](https://cuoituan.tuoitre.vn/chuyen-um-a-trong-ngon-ngu-2025050710555407.htm).
  An example of written usage, not a lexical gate or a generative grammar.
- **Written usage anchors:** [trí tuệ](https://vi.wiktionary.org/wiki/tr%C3%AD_tu%E1%BB%87), [tinh nhuệ](https://vi.wiktionary.org/wiki/tinh_nhu%E1%BB%87), [nguệch ngoạc](https://vi.wiktionary.org/wiki/ngu%E1%BB%87ch_ngo%E1%BA%A1c), [quắm](https://vi.wiktionary.org/wiki/qu%E1%BA%AFm), [quạu](https://vi.wiktionary.org/wiki/qu%E1%BA%A1u) and [quào](https://vi.wiktionary.org/wiki/qu%C3%A0o). These attest written anchors, including Southern `quạu`. They are not shipped lexical data, a frequency claim or an onset licensing table.
- **Restricted written loan and name anchors:** [choòng](https://vi.wiktionary.org/wiki/cho%C3%B2ng), [goòng](https://vi.wiktionary.org/wiki/go%C3%B2ng), [soóc](https://vi.wiktionary.org/wiki/so%C3%B3c), [voọc (written usage under Chi Chà vá)](https://vi.wikipedia.org/wiki/Vo%E1%BB%8Dc), [pê](https://vi.wiktionary.org/wiki/p%C3%AA), [pi-a-nô](https://vi.wiktionary.org/wiki/pi-a-n%C3%B4), [Pác Bó](https://vi.wikipedia.org/wiki/P%C3%A1c_B%C3%B3), [Pù Luông](https://vi.wikipedia.org/wiki/P%C3%B9_Lu%C3%B4ng), [Bình Quới](https://vi.wikipedia.org/wiki/B%C3%ACnh_Qu%E1%BB%9Bi_%E2%80%93_Thanh_%C4%90a) and [soong, a variant of xoong](https://vi.wiktionary.org/wiki/soong). These anchors establish the written forms only; the closed compatibility cells below allow all structurally legal tones and do not use lexical lookup.
- **Existing contracts:** [D-004, D-015, D-016, D-025, D-027–D-029](DECISIONS.md)
  and [Orthography](ORTHOGRAPHY.md). The previously cited alphabet/phonology
  references support spelling allomorphs and the medial model. Accepted F2
  (`ia/ua/ưa` cannot take a consonant final) is unchanged.

Neither corpus membership nor production acceptance licenses a profile member.
The generator evaluates these finite rules before comparing the result with
those audit subjects. Rule-conformant synthetic forms require no dictionary
attestation. A frozen fixture remains a regression fixture even when the
profile independently licenses its spelling.

## Classification and parser expectations

- `VALID_IN_PROFILE`: the complete NFC form satisfies the finite rules, with
  expected parser status `CompleteValid`. This does not assert lexical meaning.
- `INVALID_BY_RULE`: an explicit prohibition applies, with expected status
  `Invalid`, except a structurally licensed checked-final spelling with missing
  or unsuitable tone is recoverable (`PrefixPossible`), not a complete form.
- `OUTSIDE_V1_PROFILE`: a documented finite support boundary, not a universal
  misspelling claim. The profile expectation is `NOT_COMPLETE`, allowing
  either `PrefixPossible` or `Invalid`; a complete parser match is a conformance
  discrepancy, not a source of membership. Actual parser status is recorded
  separately; absence from the profile alone does not imply `Invalid`.
  An unresolved decision is a gate blocker, **not**
  a fourth class or a way to manufacture an outside-profile decision.

## Finite onset rules

**V1-ONS:** ordinary onset inventory:
`∅ b c ch d đ g gh h k kh l m n ng ngh nh ph r s t th tr v x`.
`đ` is one EGC. `q`, `gi` and compatibility `p` use separate paths below.

**V1-ALL:** `c` is used before non-front written vowels and `k` only before
`e ê i y`. `g/ng` precede non-front vowels; `gh/ngh` only `e ê i`. The `gi`
path is the explicit exception to `g+i`. `y` without a medial has the finite
onset group `∅ h k l m s t`; other combinations are outside V1 unless they
violate the allomorph rule. This preserves `lý/mỹ/tỷ/hý/sy/kỷ`, without claiming
that the subset exhausts Vietnamese names or alternative `i/y` spellings.

**V1-P:** compatibility onset `p` inherits the ordinary nonmedial nucleus/final
rows, including their checked-tone restrictions. This includes `pin`, `pa`,
`păng`, `pê`, `píp` and `piên`, and preserves the written anchors `pác/pù`.
It does not inherit bare `y`, initial `yê/yêu`, bare `â`, or any regular medial
row. `poa` remains the sole `p` medial exception (V1-COMPAT), not a license for
`poan` or `puê`. `pêc` is outside the finite profile; `pưp` violates V1-HORN.
The separate V1-OO rule also allows `p`. This is a structural compatibility
policy, not a claim of lexical validity for every licensed form.

## Nucleus/final rules

`∅` in the final column means no consonant final. Offglides remain inside the
nucleus; they are never reported as consonant finals. The table is a compact
project-authored product rule, **not a copied third-party inventory**.

| Rule | Written nucleus | Consonant finals | Host inside nucleus |
|---|---|---|---:|
| V1-MONO | a | ∅ m n ng nh p t c ch | 0 |
| V1-SHORT | ă â | m n ng p t c | 0 |
| V1-SHORT-BARE | â | ∅, empty onset only | 0 |
| V1-MONO | e o ô u | ∅ m n ng p t c | 0 |
| V1-FRONT | ê i | ∅ m n nh p t ch | 0 |
| V1-MONO | ơ | ∅ m n p t | 0 |
| V1-HORN | ư | ∅ m n ng t c | 0 |
| V1-Y | y | ∅, using V1-ALL's onset subset | 0 |
| V1-OPEN | ai ao au ay âu ây eo êu ia iu oi ôi ơi ua ui ưa ưi ưu | ∅ | 0 |
| V1-OFFGLIDE | uôi ươi ươu | ∅ | 1 |
| V1-CLOSED | iê | m n ng p t c | 1 |
| V1-CLOSED | iêu | ∅ | 1 |
| V1-CLOSED | uô | m n ng t c | 1 |
| V1-CLOSED | ươ | m n ng p t c | 1 |
| V1-INITIAL-YE | yê | m n ng p t c | 1 |
| V1-INITIAL-YE | yêu | ∅ | 1 |

**V1-ZERO — delegated structural generalization:** the empty written onset
is permitted in each ordinary row except `iê/iêu`, whose initial spelling uses
`yê/yêu`. This licenses, for example, synthetic `uây/uôi` without lexical
claims, subject to medial restrictions below. It does not generalize the
special `oo`, `uya/uyu`, `y` or `p` lanes. `yê+c/p/ng` uses the centering-rime
structural coda pattern as an explicit product compatibility choice, not an
assertion that S-RHYME lists every `yê` variant. `yê/yêu` otherwise occur only
initially or in the separately bounded `qu` path.

**V1-SHORT-BARE:** preserve M2's accepted `â/ấ` Unicode and tone-host contract
(`case_and_nfd_keep_egc_indices`). Bare open `â` allows all six tones on host 0.
`quâ` has its separate V1-QU license; `bâ/pâ` are outside V1, while `bâm/pâm`
follow the ordinary closed row. This does not license bare open `ă`.

**V1-OPEN-CODA:** every V1-OPEN/V1-OFFGLIDE row is open only; appending a
consonant final violates the rule. In particular `mían/múan/mứan` stay Invalid
(F2). No implicit exchange to `iê/uô/ươ` is permitted.

**V1-HORN — maintainer ruling:** simple `ư+p` is forbidden independently of
tone; `ư+m/n/ng` has six tones and `ư+t/c` only the two checked tones.
`ưi/ưu` are licensed open nuclei. Ordinary admissible onsets, including `ph/v`
and the explicit `gi` path, may take these structurally licensed rimes. This
is not limited to the named `bưm/bưn/hừm/ừm` examples. `ưa/ươ` are distinct;
`cướp` is unaffected.

## Medial rules and bounded compatibility selections

**V1-MED:** `o` before `a/ă/e` and `u` before `â/ê/ơ/y` is a medial.
The regular onset group is `∅ ch d đ h kh l n ng nh r s t th tr x`.
`c/k/gi` plus a written medial violates the written rule. Labials `b m ph v`
and the historically restricted `g` lane do not combine freely: exactly
`boa buyt phuy voan poa goa` are the compatibility exceptions (all legal tones
for their final). **`g` is velar, not labial**; its finite restriction is a
product compatibility boundary retained from D-016/D-025, not a phonetic claim.
`gh/ngh` cannot replace `g/ng` before a non-front medial.

| Rule | Medial + nucleus | Finals | Host in whole rime | Additional onset scope |
|---|---|---|---|---|
| V1-OA | oa | ∅ m n ng nh p t c ch | A0/B1 open; 1 closed | V1-MED |
| V1-OA | oai oao oay | ∅ | 1 | V1-MED |
| V1-OA-SHORT | oă | m n ng p t c | 1 | V1-MED |
| V1-OE | oe | ∅ n t | A0/B1 open; 1 closed | V1-MED |
| V1-OE | oeo | ∅ | 1 | V1-MED |
| V1-UA | uâ | n ng t c | 1 | V1-MED |
| V1-UA | uây | ∅ | 1 | V1-MED |
| V1-UE | uê | ∅ ch nh | 1 | V1-MED |
| V1-UO | uơ | ∅ | 1 | V1-MED |
| V1-UY | uy | ∅ n nh p t ch | A0/B1 open; 1 closed | V1-MED |
| V1-UYE | uyê | n t | 2 | V1-MED |
| V1-UYA | uya uyu | ∅ | 1 | kh |

**Delegated selections:** `oa+p`, `oă+p`, `uâ+c`, `uy+n/p` use independently
listed written variants plus V1-MED's finite onset group. S-RHYME supplies
no onset-by-rime rule: the regular-onset cross product is a structural product
choice. The rules review identified `oạp` and `tuýp` as written examples;
no independent word example was confirmed for `oăp` or `uâc`. The latter two
are reference-listed structural cells, not evidence of lexical usage. Absence
from historical test data is not a prohibition. For open `uê` and the `uê+ch/nh`
rows, S-RHYME independently lists the written medial/rime combinations. Use
V1-MED for their onset licensing instead of the frozen editorial onset lists,
which exclude `tuệ`, `nhuệ` and `nguệch`. This structural choice admits all
legal tones, not only those of the attested examples. `uyê` and `uya/uyu`
remain separately bounded. Other onset/final cells in these
families are outside V1, with the rule ID identifying the scope boundary.
This does not classify common `nguyên/chuyên/tuyết` as outside. `uô+p`,
`uâ+p` and unlisted labial-medial cells remain outside this finite profile,
not universally invalid. The independently referenced `oep/uên/uêt/uêu`
variants are not automatically generalized into V1; they retain literal/free
input support without a claim of complete structural support.

**V1-OO:** S-RHYME lists `oo+c/ng`. Apply both rows to nonempty V1-ONS onsets
that satisfy V1-ALL before non-front `o`, plus explicit `gi` and compatibility
`p`. The same group applies to both finals. This bounded written rule preserves
D-025 anchors without an onset-by-word whitelist. It licenses `boong`, `xoong`,
`soóc`, `moóc`, `gioòng` and `poóc`. Host: second `o`; `c` requires acute or
dot below. Bare `oong/ooc`, nonlicensed finals such as `moon`, and reserved
`quoong` are outside V1; `koong` violates V1-ALL. V1-ZERO does not apply to `oo`.
The `gi` path uses both written `o` glyphs as nucleus; `p` takes neither medial.
Telex `oo` transforms to `ô`; repeating the command escapes and locks further
command decoding until resolution or Undo (D-008). No new typing convention:
VNI and imported glyph feeds cover literal `oo`; an escaped Telex string is
not a general way to add a following tone command to `oo`.

## Special paths

**V1-GI:** without another vowel, written `gi` is `g` + nucleus `i`, with its
licensed codas. Before a following vowel, `i` belongs to onset `gi`. The
following nucleus inherits the exact nucleus, coda and host entries from
[the ordinary nucleus/final table](#nucleusfinal-rules), except `i`, nuclei
starting with `i` or `y`, and the explicit `ê` treatment below. This is an
ordinary-table substitution, not a cross product with the medial table:
`giăc`, `giâp`, `giơm`, `giưng`, `giươp` and `giuôm` all inherit from the
ordinary rows. No duplicated `i` is permitted (`gii/giia` Invalid). For written
`giê`, V1 explicitly retains
both ordinary-`ê` compatibility (`∅ m n nh p t ch`) and shared-`iê` codas
(`m n ng p t c`), at host 2. This union is a **delegated product compatibility
choice**, not a claim that open `giê` or every tone is lexically attested. The
shared written `i` is counted in onset; no hidden glyph is added to reported
ranges. `giêu` has host 2. Initial `yê`, plain `y`, and onglide rows do not
become `gi` nuclei. This records the distinction explicitly instead of
silently replacing accepted ordinary-`ê` behavior with a narrower shared-only
model. `giưm/giưn` follow V1-HORN structurally; no corpus lookup is needed.

**V1-GI-SCOPE:** the written `gi` exception still applies when `g` + `i`
precedes an incomplete consonant coda. `gíc/gịc` are outside the complete
inventory but recoverable (`PrefixPossible` on host 1); `gích/gịch` are complete.
`ngíc` still violates V1-ALL, and `gii` still violates V1-GI. A missing complete
license does not make an otherwise permitted written onset an allomorph error.

**V1-QU:** onset `q` + reserved medial `u`; `u` is never the host. The finite
nucleus set is `a ai ao au ay ă â ây e eo ê êu i ô ơ ơi y yê`. Ordinary nucleus/final
licenses apply, with these explicit overrides and compatibility anchors:

- `êu` is open only, as approved for the written `quều quào` anchor ([VDict](https://vdict.com/qu%E1%BB%81u%20qu%C3%A0o%2C3%2C0%2C0.html), [Wiktionary](https://vi.wiktionary.org/wiki/qu%E1%BB%81u_qu%C3%A0o)).
  `quêu/quếu/quều/quểu/quễu/quệu` all have host `ê` at absolute EGC 2.
  `quêun` violates V1-OPEN-CODA; `quyêu` remains outside V1. Neither reference
  substitutes for the product's explicitly licensed six-tone expansion.

- `ao/au/ơi` are open only, preserving written `quào/quạu/quới` without licensing a following consonant. The proper name `Bình Quới` motivates the `ơi` compatibility cell; the reserved `u` is still not a tone host.
- `ă`: `m n ng p t c`; no open form. Written `quắm` anchors the ordinary `m` final.
- `â`: `∅ m n ng p t c` (the open form is a retained written compatibility
  exception, not a general license for open short vowels).
- `y`: `∅ nh t ch`, no A/B split on reserved `u`.
- `yê`: `n t` only. `quyêm/quyêng/quyêu` remain outside V1, not promoted just
  because a production table accepts them.
- `ia/iu/iê/iêu` after reserved `u` violate the accepted special-path rule;
  no resegmentation that turns reserved `u` into a nucleus is licensed.

`q` without `u` violates the rule. Bare `qu` is a recoverable prefix, not a
complete form. `quơ/quốc/quyên` remain supported. `quyê`'s host is absolute
EGC index **3**, not 2. Other nuclei after reserved `u`, including `oi/ôi`
and `oo`, are outside the finite support set; input preservation remains
mandatory.

## Tone, Unicode and delivery

**V1-TONE:** six tones; one managed tone only. Tone hosts are 0-based EGC
indices. `iê/yê/uô/ươ` and their offglides use the second nucleus glyph.
Open `oa/oe/uy` use A on medial and B on nucleus; with a final both use the
nucleus. Reserved `qu` never splits. Imported noncanonical placement is not
an instruction to rewrite text; the parser's recognition policy and command
placement are distinct.

**V1-CHECK:** `p t c ch` require acute or dot below for CompleteValid. Missing
or another tone on an otherwise licensed checked cell is PrefixPossible.
Legal checked tone cannot relicense an unlicensed nucleus/final pair.

**V1-PRESERVE:** invalid/outside text remains enterable. Strict noncomplete
Commit uses exact raw; free Commit uses rendered text; RestoreRaw always
returns exact original bytes, including NFD and method commands. Space is a
separate pass-through, not appended to the composition commit. No deletion,
duplicate delivery, guessed tone, lexical correction or implicit `ưp→ươp`
is allowed. Multiple tones/unsupported EGCs keep existing literal semantics.

## Verification obligations and remaining gate boundary

The machine-readable generator must enumerate this profile without importing
production tables or treating corpus rows as membership. The historical
candidate census covers all 14,636 forms, not just its gap. It carries form,
skeleton, rule ID, disposition, parser expectation and test reference. That
historical input domain need not contain examples of every disposition; it
is not the domain of the reverse analyzer check. Independently generated
positive forms outside the envelope have their own fixture and require
product replay as well. Compare expected and tested positives in both
directions, retaining all historical held regressions separately. Also
check production acceptance against the written profile: imported,
noncanonical tone placement is not a separate licensed canonical form.
Any discrepancy is reported, not filtered. Known production overacceptance
is not a license and cannot be ignored to close the gate. An outside-profile
preservation test is not a negative validator test.

The [alignment receipts](M4_FINAL_EVIDENCE.md#approved-v1-profile-alignment--december-12)
record the fresh forward/reverse results and paired checks. They apply to
this finite written scope, not all possible Vietnamese text or command
sequences. See [M4 status](STATUS.md) for gate and review disposition. D-002
blocks release; runtime/desktop scope and M5 are not authorized.
