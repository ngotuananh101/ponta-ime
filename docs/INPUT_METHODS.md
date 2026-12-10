# Input methods: Telex and VNI

Status: implemented in the headless M3 core; see [status](STATUS.md) for gate evidence. No desktop delivery is implemented. See [Engine contract](ENGINE_SPEC.md) for transitions, ownership and history, and [Orthography](ORTHOGRAPHY.md) for target selection and validation.

## Commands

| Operation | Telex | VNI |
|---|---|---|
| Acute, grave, hook above, tilde, dot below | `s f r x j` | `1 2 3 4 5` |
| Circumflex | repeat `a`, `e`, `o` | `6` |
| Horn | `w` for `o`, `u` or the `uo` pair | `7` |
| Breve | `w` for `a` | `8` |
| Stroke `d` | repeat `d` | `9` |
| Remove marks | `z` | `0` |

Only exact ASCII keys decode as commands; matching ignores ASCII key case, but neither the target's case nor a literal trigger's case is changed. Method rules operate only on the open owned token, never on surrounding/committed text. The reference order is boundary check → decode in context → form a candidate → validate where required → locate/relocate tone → publish render and history. No target or no legal unambiguous candidate means append the original key as a literal, not drop it. A Vietnamese `Text` key that appends literally is still consumed in preedit; English passes it through. ASCII non-command digits stay literal, not special boundaries. Once a token has a literal digit, do not apply commands across it or to it; use the rest of that token literally until resolution (or until Backspace removes all literal digits). This is not URL, number or language detection.

### Targets and coupled operations

- Tone commands target the syllable's unique current host under the orthographic rules. A different tone replaces the active tone; neither the old key nor the new key is lost from retained raw. If there is no safe tone host, append the key literally. Commands may be applied before or after a valid coda without duplicating the tone. A lone tone supplied in Unicode can also relocate to an unambiguous host after a literal append, without a tone command. Its original spelling remains in raw and it does not acquire a method-applied repeat identity (see [D-020](DECISIONS.md#m3--input-methods-2026-12-10)).
- Telex doubling matches the immediate displayed tail of the same base (`aa`, `ee`, `oo`, `dd`), including the corresponding already-applied shape for the repeat escape below; an intervening **consumed** command is not a displayed glyph. Do not scan past another glyph for Telex doubling. `d` may be stroked only at the beginning of the owned unit. VNI `9` targets that initial `d`/`đ`, only in an onset position; no interior `d` fallback. Case comes from the original `d` glyph.
- For `w` or VNI `6/7/8`, consider the recognized nucleus, including a provisional one, excluding glides outside it. Free marking without a matching analysis may act on a sole eligible shape target; competing unresolved targets cause literal fallback. `w` alone is literal, never shorthand for `ư`. Circumflex uses `a/e/o`, breve uses `a`, horn uses `o/u`. Do not implicitly replace a different existing shape on the chosen target. Remove marks first if a different shape is desired. Do not silently fall back to a different vowel because the selected target already carries a conflicting shape.
- A contiguous structural `uo` pair (including `ưo` or `uơ`, but not an incompatible shape) is one horn target. Choose it before considering a single horn target: `uow`/`uo7` → `ươ`; `uwow` and `u7o7` extend the earlier single horn and produce `ươ`, not an escape. The pair action changes only unshaped members, but records both members for shared provenance; mixed case remains per glyph. Shared ownership does not itself confer method-applied repeat identity on a glyph that already had its horn. In particular, supplied `uơ` followed by `ww` becomes `ươw`, retaining the imported horn; see [D-019](DECISIONS.md#m3--input-methods-2026-12-10). Adding `o` by itself never invents a second horn: `uwo` → `ưo`, then `w` → `ươ`. Another horn command on that fully shaped pair is a repeat only if it meets the active-repeat rule below. If a pair can be read in multiple ways without a unique structural target, keep the trigger literal.

### Repeat escape and removal

- An eligible command repeating a still-active **method-applied** tone, shape or stroke on the same target is an escape; equality is semantic (kind, value and target), not equality of key case or adjacency in raw. Tone follows relocation for target identity. A mark present only in supplied Unicode does not count as the first method-applied command: a same-value command with no new effect is literal. A command that would actually add shape to a second glyph is not a repeat of a previous single-glyph action.
- Escape clears only the repeated mark effect on that target (the whole horn pair if repeating a pair) and appends the repeat key literally with exact spelling and case. Other marks remain, including an independent tone on a vowel that loses its shape. Clear the repeated field to unmarked, not to a superseded tone/shape; preserve prior keys in raw but deactivate effects on the cleared field. A coupled escape may clear an earlier single horn together with the later pair extension. The explicit escape takes precedence over candidate structure checks for that step; strict boundary resolution still validates it. Lock the token to literal input until resolution or an Undo that restores the pre-escape lock: additional `Text` is not decoded and no active tone relocates while locked. Backspace retains the lock until the token is empty or resolved. Undo of the escape restores the previous marks and removes the repeat glyph/key; the next key can transform again. This is a product rule, not compatibility with any particular engine.
- Remove marks (`z`/`0`) is not an escape. If there is at least one recognized mark, clear **all** tones, vowel shapes and `đ` strokes on owned glyphs (`đ` → `d`, `Đ` → `D`), preserving base/case and original raw entries. Keep the trigger in raw, add no glyph, and do not lock. Treat it as one undoable action subject to the normal validation policy. If no mark exists, it is literal, including a second removal key following a successful removal. Do not strip unsupported combining marks. Locked or literal-digit tokens do not decode removal commands.

## Required example behavior

All examples are synthetic. Unless noted, they show rendered text in Vietnamese mode, `FreeMarking`, policy A, NFC. For a boundary example, concatenate committed and forwarded text in transition order instead of interpreting a boundary key as part of preedit. See the handoff §5 for the full baseline fixture list; [Orthography](ORTHOGRAPHY.md) adds both tone-policy expectations.

| Method | Trigger sequence | Result / purpose |
|---|---|---|
| Telex | `tieengs`, `tieesng` | Both `tiếng`; tone after or before coda. |
| Telex | `truowngf`, `truwowngf` | Both `trường`; add pair or extend `ư`. |
| Telex | `DDaaj`, `dDaAj` | `Đậ`, `đậ`; target case, free marking. |
| Telex | `asf`, `asff` | `à`, `af`; replace tone, then clear rather than resurrect acute. |
| Telex | `ass`, `asS`, `asss` | `as`, `aS`, `ass`; case preserved and later repeats literal. |
| Telex | `aaa`, `aaaa` | `aa`, `aaa`; the repeated shape command escapes and locks the token. |
| Telex | `aasA` | `a` → `â` → `ấ` → `áA`. The final `A` matches the active circumflex command case-insensitively on the same displayed vowel. It clears the circumflex, preserves the acute tone, and is appended literally as uppercase `A`. |
| Telex | `asz`, `aszz`, `zza` | `a`, `az`, `zza`; removal is not a lock or markerless command. |
| Telex | `ddaajz` then `s` | `da` then `dá`; removal clears stroke, shape and tone and permits a new mark. |
| Telex | `uoww`, `uwoww` | Both `uow`; repeat clears both horns and appends a literal `w`. |
| Telex | `mua s`, `muas` | Delivered `mua` + passed space + preedit `s`, versus `múa`. |
| VNI | `tie6ng1`, `truong72`, `d9a8ng5` | `tiếng`, `trường`, `đặng`. |
| VNI | `a11`, `a10`, `u7o7` | `a1`, `a`, `ươ`. |
| Either, English | `npm install`, `https://ponta.dev`, `user@example.com`, `127.0.0.1` | Every original event passes, no composition or commit. |

Intermediate checks must include `as` → `á`, then `ass` → `as` with raw `ass`, Undo → `á` with raw `as`, then `f` → `à`. Check multi-effect Undo (`ddaajz` → `da`, Undo → `đậ`), joint horn Undo (`uwow` → `ươ`, Undo → `ưo`), and byte-exact restoration after imported Unicode, repeated command, removal, and mixed-case input. Preserve literal commands for unsupported targets, bare `qu`, incompatible shapes and unresolved multi-vowel placement; no latent command becomes active simply because a later letter arrives. Where M2 has not defined structural data, use the conservative target rules, not guessed spelling or a new exception for a word.

VIQR, custom methods, macros, URL/path rules and optional Telex variants are not part of M3. Explicit English mode is the bypass for text where the user does not want transformations; the core does not classify language or intent.
