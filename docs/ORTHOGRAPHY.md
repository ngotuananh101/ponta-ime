# Unicode and Vietnamese orthography

Status: M0 design baseline. The Unicode layer is M1; syllable analysis and tone target selection are M2. This document specifies behavior, not evidence that either stage has passed.

## M1: Unicode representation and preservation

The unit of recognition and verbatim fallback is a UAX #29 extended grapheme cluster (EGC). Split original text at EGC boundaries before interpreting any marks. For a vowel, recognize a canonical decomposition into one ASCII Latin base `a e i o u y` (or its exact uppercase counterpart), zero or one allowed shape and zero or one allowed tone. Recognize exactly `đ` and `Đ` as separate non-vowels. Case is a per-letter property; never infer it from command case or case-fold arbitrary Unicode.

| Base | Allowed forms |
|---|---|
| `a` | `a ă â` |
| `e` | `e ê` |
| `i` | `i` |
| `o` | `o ô ơ` |
| `u` | `u ư` |
| `y` | `y` |

Shape marks are breve U+0306, circumflex U+0302, and horn U+031B. Tone is one of none (`ngang`), acute U+0301 (`sắc`), grave U+0300 (`huyền`), hook above U+0309 (`hỏi`), tilde U+0303 (`ngã`), and dot below U+0323 (`nặng`). All 12 vowel/shape combinations × 6 tones × 2 cases are valid Unicode models regardless of syllable validity.

Allow canonical-equivalent spellings when the original starts with the intended Latin base or a Latin vowel whose canonical decomposition unfolds that base with its case and Vietnamese marks. Allow canonical equivalents of individual combining marks when they unfold to allowed marks (e.g. `a + U+0341` is canonically equivalent to `á`). Bypass recognition for foreign singleton aliases even before looking at their appended marks. Use canonical equivalence under UAX #15, not arbitrary reordering of equal-combining-class marks: for example `a + U+0302 + U+0301` is equivalent to `ấ`, but `a + U+0301 + U+0302` is not. The latter must remain verbatim, not be reinterpreted just because its mark set is valid. A single foreign alias is not a Latin vowel spelling even if normalization with further input could yield a superficially similar Latin sequence (e.g. U+212B); do not use compatibility decomposition or normalize a fully unsupported EGC to a different character. Reject to verbatim fallback the **whole** EGC for excess marks, disallowed base/shape pairs, foreign marks, joiners/variation selectors, a leading combining mark, or otherwise unsupported input.

Encode a recognized vowel with the model's case/shape/tone; generate canonical NFC by default, and canonical NFD on explicit request. Exact `đ`/`Đ` stays unchanged under either output mode. Keep all unsupported EGC bytes identical, including non-Latin scripts, emoji and malformed mark *sequences* in valid UTF-8. The renderer does not promise that the concatenated mixed output is globally NFC/NFD: unsupported slices are copied, not normalized across or within. Round-trip means that recognized NFC/NFD decode to the same model and re-encode in the requested form; verbatim fallback and raw projection, not model re-encoding, preserve original byte spelling. Ill-formed UTF-8 cannot enter a Rust text value; a byte-oriented caller should reject it rather than silently repair it.

M1 does not identify syllables or interpret method commands. M2/M3 may import a unique explicitly marked input tone as the syllable tone after analysis; never treat existing marked text as implicit new commands. If multiple input glyphs already have tones, retain them literally with their original bytes, and do not add, relocate or replace tones while that ambiguity stands. An explicit remove-marks command may remove recognized marks from owned glyphs in free marking; strict mode still validates the resulting structure. There is at most one engine-managed tone, stored once on the syllable with a target/origin map, not duplicated as independent mutable glyph and syllable state.

## M2: Structure and validation

Analyze the owned unit as onset (possibly empty), optional medial/glide, nucleus, and optional coda (including final glide where the rule table assigns one); provide explicit indices into the glyph sequence. For example, a bare onset or a recoverable intermediate nucleus can be an incomplete prefix, not an invalid completed syllable. Use bounded declarative tables with explicit, independently documented provenance for onsets, medial/nucleus patterns, codas and permitted combinations. Distinguish:

- `CompleteValid`: a full table match, including legal onset/nucleus/coda combinations and checked-coda tone requirements. This status wins over prefix if both hold.
- `PrefixPossible`: not complete, but a table-sanctioned continuation exists, including a recoverable provisional shape or tone via a supported explicit command. This is not a dictionary prefix.
- `Invalid`: neither state. Multiple competing parses must agree on the target before a command may insert or move a tone; otherwise keep the command literal or retain the existing host.

`ValidationPolicy { FreeMarking, StrictStructure }` is one option; default `FreeMarking`. Free marking uses structural information where available but does not require a complete syllable, does not allow an invalid Unicode shape and never guesses an ambiguous target. Strict structure allows only transformations with a structurally valid or recoverable-prefix candidate. Literal keys remain available even when structure becomes invalid. With `StrictStructure`, resolve to rendered text only for `CompleteValid`; otherwise commit exact retained raw bytes, including original input spelling and consumed marks/commands still retained. This also applies to a prefix-only resolution and to strict overflow. Explicit `RestoreRaw` always uses raw. Escape-locked text follows this validation rule at resolution; free marking keeps its literal escape result, while strict may restore the full trigger spelling. With free marking use rendered text if not explicitly restoring raw or resolving a cross-event EGC join as specified in the engine contract.

For checked finals `p/t/c/ch`, a complete strict syllable requires acute or dot below. An otherwise viable candidate with no tone or the wrong tone is not complete; it can remain a recoverable prefix if a legal explicit tone change would complete it. Do not reject a literal coda, delete an earlier key, or infer a replacement tone. For example `bat` in strict mode remains raw on commit as an incomplete checked syllable; `batj` → `bạt` can complete it.

## Tone placement

- `qu` before a following vowel treats `u` as the glide, not the tone host (`quá`, `quý`). Bare `qu` is a prefix, not a tone target. `gi` before another vowel treats `i` as part of the onset (`giá`); with no other vowel, `i` can be the nucleus (`gì`), and the tone moves when a following nucleus is recognized (`gif` then `a` → `già`). Do not mistake `u` in `quy` for the first vowel of the policy-specific `uy` group.
- In the analyzed nucleus, `iê/yê/uô/ươ` place tone on the second vowel; open `ia/ua/ưa` place it on the first. A glide outside the nucleus is not chosen merely because it is near the end. Use the same structural table for tone-before-coda, tone-after-coda and Backspace relocation where a surviving host is still valid for reanalysis.
- Only for open `oa/oe/uy` nuclei, policy A places tone on the first vowel and policy B on the second. A is the default; these are product labels, not claims about which convention is universally correct. With an applicable coda use the shared structural target, e.g. `hoàn`, `quýt`, under both policies.
- For a recognizable single eligible vowel, use it. For a table-sanctioned provisional nucleus without a complete rule, apply a tone only if all viable analyses agree on a current host. In free marking, if no analysis is viable, a sole eligible vowel in the owned unit can host the tone (e.g. `DDaaj` → `Đậ`); if multiple candidates remain and no rule determines the host, the mark key is literal. `u` in a bare `qu` is still excluded. Existing active tone stays on its surviving host when the new placement is ambiguous. Never add a second tone to repair an ambiguity. Once unambiguous, relocate the active tone without minting a new raw event.
- Always preserve per-glyph case, never substitute spelling (`i/y`, `d/gi/r`, `s/x`, etc.), and never add an unrequested tone. Reanalysis is structural, not lexical prediction.

| Synthetic Telex input | A (default) | B |
|---|---|---|
| `hoaf` | `hòa` | `hoà` |
| `hoas` | `hóa` | `hoá` |
| `khoer` | `khỏe` | `khoẻ` |
| `thuyr` | `thủy` | `thuỷ` |
| `hoafn` / `hoanf` | `hoàn` | `hoàn` |
| `quyts` | `quýt` | `quýt` |

M2 must supply and test the full structure/placement tables; the examples above are not an exhaustive table. Use [UAX #15](https://www.unicode.org/reports/tr15/) and [UAX #29](https://www.unicode.org/reports/tr29/) as Unicode references and the handoff's VOER reference as a tone-placement cross-check. Record sources and rights before incorporating any rules/data; do not import an IME implementation or a corpus with unknown provenance.
