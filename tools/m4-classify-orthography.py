#!/usr/bin/env python3
"""Adjudicate the 172 M4 envelope-only skeletons and their 729 NFC forms.

Deterministic classification aid, not a product oracle. It reads only the
reviewed fixtures:

    tests/fixtures/corpus/m4-orthography-envelope.tsv   authored rule envelope
    tests/fixtures/corpus/m4.tsv                         frozen corpus
    tests/fixtures/corpus/m4-supplement.tsv              gate-closure supplement

and writes, or verifies with ``--check``:

    tests/fixtures/corpus/m4-orthography-classification.tsv

Expected validity comes from the written rules in docs/ORTHOGRAPHY.md, the
frozen scope/limitations in tests/fixtures/corpus/README.md and the decision
records. The production analyzer, its tables and its output are never imported
or consulted. Envelope membership is a census boundary, not a normative
argument.

Dispositions (conservative):
    VALID      a written product rule licenses the complete combination;
               no new combination is independently settled in this frozen gap.
    INVALID    a written product rule explicitly excludes the spelling;
               no such case is established in this frozen gap.
    AMBIGUOUS  plausible but not settled by the reviewed written contract. It
               is not a product requirement.

Rows marked AMBIGUOUS are not product requirements. Output is synthetic test
data only; no real input is read or stored.

Usage:
    python3 -I tools/m4-classify-orthography.py            # print counts
    python3 -I tools/m4-classify-orthography.py --write    # rewrite the TSV
    python3 -I tools/m4-classify-orthography.py --check    # verify byte equality
    python3 -I tools/m4-classify-orthography.py --list     # TSV to stdout

Exit status: 0 on success or an exact check; 1 on a pin, classification or
completeness failure, or on a regeneration mismatch.
"""

import argparse
import hashlib
import sys
import unicodedata
from pathlib import Path

FIXTURES = Path(__file__).resolve().parents[1] / 'tests' / 'fixtures' / 'corpus'
ENVELOPE = 'm4-orthography-envelope.tsv'
CORPUS = 'm4.tsv'
SUPPLEMENT = 'm4-supplement.tsv'
OUT = 'm4-orthography-classification.tsv'

# Reviewed fixture byte pins: classification input must not move silently.
PIN = {
    ENVELOPE: '20666e262d03f0ebc219a33c34894caa957299edd03da7c42845653ff03a67b8',
    CORPUS: '6cc50bea241d43d852dab06ba8644508fc40a2aa7f2e501af618c8a4e693c1da',
    SUPPLEMENT: '2a6c120808314e33bbcf688194df2ea0f15a5ac2cb1df94688deb5130739aa77',
}

VOWELS = 'aăâeêioôơuưy'
ACUTE, GRAVE, HOOK, TILDE, DOT = '́', '̀', '̉', '̃', '̣'
TONE_ORDER = (ACUTE, GRAVE, HOOK, TILDE, DOT)
TONE_NAMES = ('sac', 'huyen', 'hoi', 'nga', 'nang')
CHECKED_MARKS = (ACUTE, DOT)
CHECKED_NAMES = ('acute', 'dot-below')

HELD = ('oet', 'pa', 'păng')
HELD_NOTE = 'review-held regression row; explicit disposition still required'
PRODUCT_TEST = 'orthography_m4_classified::classified_forms_match_product'

# Citation identifiers name reviewed document sections, not production tables.
C_STRUCT = 'ORTHOGRAPHY#m2-structure-and-validation'
C_PLACE = 'ORTHOGRAPHY#tone-placement'
C_SCOPE_NUC = 'README#frozen-scope-and-coverage/nuclei'
C_SCOPE_ONSET = 'README#frozen-scope-and-coverage/onsets'
C_LIMITS = 'README#deliberately-excluded-limitations'
C_SUPP = 'README#gate-closure-addendum'
C_D025 = 'DECISIONS D-025'

# These reviewed open-rime candidates have plausible placements, but listing
# the rime and empty onset separately does not license their combination.
# Keep the citations for the proposal, not as a positive spelling oracle.
BARE_OPEN_PROPOSALS = {
    'au': ('open diphthong au', (C_SCOPE_NUC, C_SCOPE_ONSET, C_STRUCT)),
    'ua': ('open diphthong ua (first-vowel host)', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
    'êu': ('open diphthong êu', (C_SCOPE_NUC, C_SCOPE_ONSET, C_STRUCT)),
    'ưi': ('open diphthong ưi', (C_SCOPE_NUC, C_SCOPE_ONSET, C_STRUCT)),
    'uôi': ('offglide nucleus uôi', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
    'ươi': ('offglide nucleus ươi', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
    'ươu': ('offglide nucleus ươu', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
    'oao': ('onglide oao', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
    'oay': ('onglide oay', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
    'oeo': ('onglide oeo', (C_SCOPE_NUC, C_SCOPE_ONSET, C_STRUCT)),
    'uơ': ('onglide uơ', (C_SCOPE_NUC, C_SCOPE_ONSET, C_PLACE)),
}

# Editorial exclusions and known analyzer over-acceptances are not a single
# normative rejection list. None intersects the pinned gap; stop for review
# rather than classifying a new overlap automatically.
REVIEW_EXCLUSIONS = {
    'hoap', 'muy', 'vuy', 'quă', 'quăm', 'chuê', 'chuên', 'thuên', 'khuên',
    'nguên', 'huên', 'giy', 'quoi', 'quôi', 'quơi', 'quoong', 'quyêu',
    'quyêng', 'quyêm',
}
# Named in the supplement as insufficiently justified despite passing a trial.
SUPPLEMENT_DISPUTED = {'giưt', 'quych', 'quêch', 'quơn', 'uyêt'}


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fixture_dir(override):
    """Reviewed inputs live beside the tool by default.

    ``--fixtures`` points at another copy of the same pinned bytes (for example
    the live checkout baseline) so the worktree needs no copied fixtures.
    """
    return Path(override).resolve() if override else FIXTURES


def load_rows(base, filename):
    rows = []
    for line in (base / filename).read_text(encoding='utf-8').splitlines():
        if not line or line.startswith('#'):
            continue
        rows.append(line.split('\t'))
    return rows


def load_envelope(base):
    return {spelling: (int(a), int(b), kind, family)
            for spelling, a, b, kind, family in load_rows(base, ENVELOPE)}


def load_corpus(base):
    stems = set()
    for filename in (CORPUS, SUPPLEMENT):
        for row in load_rows(base, filename):
            stems.add(row[0])
    return stems


def split_family(family, spelling):
    """Return onset/medial/nucleus/coda.

    Segmentation is derived from the reviewed family rules, not production
    code (D-015): ``gi`` before a following vowel and the reserved ``qu`` are
    special paths; ordinary o/u onglides are medials and every offglide stays
    inside the nucleus.
    """
    vowels = [i for i, ch in enumerate(spelling) if ch in VOWELS]
    if not vowels:
        raise AssertionError(f'no vowel in {spelling!r}')
    first, last = vowels[0], vowels[-1]
    if family == 'F3-gi':
        return 'gi', '', spelling[2:last + 1], spelling[last + 1:]
    if family == 'F4-qu':
        return 'q', 'u', spelling[2:last + 1], spelling[last + 1:]
    if family in ('F8-oa', 'F9-oă', 'F10-oe', 'F10-oeo', 'F11-uâ', 'F12-uê'):
        if first > 0:
            raise AssertionError(f'onglide row with onset: {spelling!r}')
        return '', spelling[0], spelling[1:last + 1], spelling[last + 1:]
    if family in ('F14-uy', 'F14-uyê'):
        # Ordinary onset (possibly empty) plus written uy/uyê; the onglide u is
        # a medial and the rest of the nucleus may carry an offglide.
        if spelling[first:first + 1] != 'u' or spelling[first + 1:first + 2] != 'y':
            raise AssertionError(f'uy row without uy: {spelling!r}')
        return spelling[:first], 'u', spelling[first + 1:last + 1], spelling[last + 1:]
    # F1 mono, F2 open diphthongs, F6 closed, F7 initial yê, F5 loans.
    return spelling[:first], '', spelling[first:last + 1], spelling[last + 1:]


def render(spelling, host, mark):
    if mark is None:
        return spelling
    return unicodedata.normalize('NFC', spelling[:host + 1] + mark + spelling[host + 1:])


def expand(spelling, checked, split, a, b):
    """Deterministic per-form expansion: [(form, label), ...].

    Checked skeletons emit exactly acute and dot below, never unmarked. A split
    open nucleus emits the unmarked form plus five tones under each policy. All
    other rows emit the unmarked form plus five tones at the single host.
    """
    if checked:
        hosts = sorted({a, b})
        return [(render(spelling, host, mark), name)
                for host in hosts for mark, name in zip(CHECKED_MARKS, CHECKED_NAMES)]
    forms = [(spelling, 'unmarked')]
    hops = [(a, 'A'), (b, 'B')] if split else [(a, None)]
    for host, policy in hops:
        for mark, name in zip(TONE_ORDER, TONE_NAMES):
            label = name if policy is None else f'{name}/policy-{policy}'
            forms.append((render(spelling, host, mark), label))
    return forms


def reference_expand(spelling, checked, split, a, b):
    """Second, independently coded expansion mirroring the reviewed reporter.

    Used only as an internal cross-check of expand(); it is the same reviewed
    algorithm shape as tools/m4-compare-spellings.py, not a production source.
    """
    out = set()
    if not checked:
        out.add(spelling)
    marks = CHECKED_MARKS if checked else TONE_ORDER
    for host in {a, b}:
        for mark in marks:
            out.add(unicodedata.normalize('NFC', spelling[:host + 1] + mark + spelling[host + 1:]))
    return out


def classify(spelling, family):
    """Return (class, rule_ids, note, placement) for one skeleton."""
    if spelling in REVIEW_EXCLUSIONS:
        raise AssertionError(f'{spelling!r}: review editorial exclusion before classification')
    if spelling in BARE_OPEN_PROPOSALS:
        placement, rules = BARE_OPEN_PROPOSALS[spelling]
        return 'AMBIGUOUS', (*rules, C_D025), f'{placement}; no independent onsetless license', '-'
    if spelling in SUPPLEMENT_DISPUTED:
        return 'AMBIGUOUS', (C_SUPP, C_LIMITS), 'supplement names the cell as insufficiently justified', '-'
    if family == 'F1-mono':
        if spelling.startswith(('gi', 'ghi')):
            note = 'g+i+coda: g/gh front-vowel allomorphy is unresolved for this cell'
        else:
            note = 'monophthong+coda cell needs a licensed onset/coda choice; scope is not a cross product'
        return 'AMBIGUOUS', (C_D025, C_LIMITS), note, '-'
    if family == 'F3-gi':
        return 'AMBIGUOUS', (C_D025, C_LIMITS), 'gi cell is not enumerated; closure would be a cross product', '-'
    if family == 'F4-qu':
        return 'AMBIGUOUS', (C_D025, C_LIMITS), 'qu rime cell is not enumerated; only listed qu examples are licensed', '-'
    if family == 'F6-closed':
        return 'AMBIGUOUS', (C_D025, C_LIMITS), 'bare onsetless uô/ươ cell is not an explicit anchor', '-'
    if family == 'F7-yê':
        return 'AMBIGUOUS', (C_D025, C_LIMITS), 'initial yê+coda cell is not enumerated', '-'
    if family in ('F14-uy', 'F14-uyê'):
        if family == 'F14-uyê':
            note = 'uyê cell beyond the enumerated examples; no explicit anchor'
        else:
            note = 'uy cell beyond the enumerated examples; no explicit anchor'
        return 'AMBIGUOUS', (C_D025, C_LIMITS, C_SUPP), note, '-'
    if family in ('F8-oa', 'F9-oă', 'F10-oe', 'F10-oeo', 'F11-uâ', 'F12-uê'):
        return 'AMBIGUOUS', (C_D025, C_LIMITS), 'onglide+coda or unlisted onglide cell; no explicit anchor', '-'
    raise AssertionError(f'unhandled family {family!r} for {spelling!r}')


def build(base):
    envelope = load_envelope(base)
    corpus = load_corpus(base)
    gaps = sorted(set(envelope) - corpus)
    records = []
    for spelling in gaps + list(HELD):
        a, b, kind, family = envelope[spelling]
        checked = kind == 'P'
        split = a != b
        held = spelling in HELD
        onset, medial, nucleus, coda = split_family(family, spelling)
        if held:
            disposition, rules, note, placement = 'AMBIGUOUS', (C_SUPP, C_D025), HELD_NOTE, '-'
            family_out = 'HELD'
        else:
            disposition, rules, note, placement = classify(spelling, family)
            family_out = family
        forms = expand(spelling, checked, split, a, b)
        assert {form for form, _ in forms} == reference_expand(spelling, checked, split, a, b)
        records.append({
            'spelling': spelling, 'family': family_out, 'checked': checked,
            'onset': onset, 'medial': medial, 'nucleus': nucleus, 'coda': coda,
            'host_a': a if disposition == 'VALID' else '-',
            'host_b': b if disposition == 'VALID' else '-',
            'split': split, 'class': disposition,
            'policy': 'AB' if disposition == 'VALID' else '-',
            'rules': ';'.join(rules), 'parser': ('PrefixPossible' if checked else 'CompleteValid')
            if disposition == 'VALID' else '-',
            'test': PRODUCT_TEST,  # RestoreRaw also runs for unresolved rows.
            'forms': forms, 'note': placement if disposition == 'VALID' else note,
        })
    return envelope, corpus, gaps, records


COLUMNS = (
    'form', 'skeleton', 'family', 'checked', 'onset', 'medial', 'nucleus',
    'coda', 'host_a', 'host_b', 'policy', 'class', 'rule_ids', 'parser',
    'product_test', 'form_index', 'skeleton_forms', 'form_note',
)


def form_rows(records):
    rows = []
    for rec in records:
        for index, (form, label) in enumerate(rec['forms']):
            note = label if rec['class'] == 'VALID' else f'not-determinate: {rec["note"]}'
            rows.append({
                'form': form, 'skeleton': rec['spelling'], 'family': rec['family'],
                'checked': 'P' if rec['checked'] else 'C',
                'onset': rec['onset'] or '-', 'medial': rec['medial'] or '-',
                'nucleus': rec['nucleus'], 'coda': rec['coda'] or '-',
                'host_a': rec['host_a'], 'host_b': rec['host_b'],
                'policy': rec['policy'], 'class': rec['class'],
                'rule_ids': rec['rules'], 'parser': rec['parser'],
                'product_test': rec['test'], 'form_index': index,
                'skeleton_forms': len(rec['forms']), 'form_note': note,
            })
    rows.sort(key=lambda r: (r['skeleton'], r['form_index']))
    return rows


def render_tsv(records):
    lines = ['\t'.join(COLUMNS)]
    for row in form_rows(records):
        lines.append('\t'.join(str(row[col]) for col in COLUMNS))
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true', help='rewrite the classification TSV')
    parser.add_argument('--check', action='store_true', help='verify the committed TSV byte-for-byte')
    parser.add_argument('--list', action='store_true', help='print the TSV to stdout')
    parser.add_argument('--fixtures', metavar='DIR', help='read reviewed inputs from another pinned copy')
    args = parser.parse_args()

    base = fixture_dir(args.fixtures)
    pin = {name: sha256(base / name) for name in PIN}
    for name, expected in PIN.items():
        if pin[name] != expected:
            print(f'FAIL input pin {name}: {pin[name]} != {expected}', file=sys.stderr)
            return 1

    envelope, corpus, gaps, records = build(base)
    if len(gaps) != 172:
        print(f'FAIL gap count {len(gaps)}', file=sys.stderr)
        return 1
    gap_records = [r for r in records if r['spelling'] not in HELD]
    held_records = [r for r in records if r['spelling'] in HELD]
    if len(gap_records) != 172 or len(held_records) != 3:
        print('FAIL record split', file=sys.stderr)
        return 1
    total_forms = sum(len(r['forms']) for r in gap_records)
    if total_forms != 729:
        print(f'FAIL form count {total_forms}', file=sys.stderr)
        return 1

    skeleton_counts, form_counts = {}, {}
    for rec in gap_records:
        skeleton_counts[rec['class']] = skeleton_counts.get(rec['class'], 0) + 1
        form_counts[rec['class']] = form_counts.get(rec['class'], 0) + len(rec['forms'])

    text = render_tsv(records)
    rows = form_rows(records)
    if len(rows) != total_forms + sum(len(r['forms']) for r in held_records):
        print('FAIL row count', file=sys.stderr)
        return 1
    for row in rows:
        if unicodedata.normalize('NFC', row['form']) != row['form']:
            print(f'FAIL non-NFC form {row["form"]!r}', file=sys.stderr)
            return 1

    print('skeletons=172 forms=729')
    print('skeleton_class=' + ' '.join(
        f'{key}:{skeleton_counts.get(key, 0)}' for key in ('VALID', 'INVALID', 'AMBIGUOUS')))
    print('form_class=' + ' '.join(
        f'{key}:{form_counts.get(key, 0)}' for key in ('VALID', 'INVALID', 'AMBIGUOUS')))
    print('held_skeletons=3 held_forms=' + str(sum(len(r['forms']) for r in held_records)))
    print('tsv_sha256=' + hashlib.sha256(text.encode('utf-8')).hexdigest())

    target = base / OUT
    if args.list:
        sys.stdout.write(text)
    if args.write:
        target.write_bytes(text.encode('utf-8'))
        print(f'wrote {target}')
    if args.check:
        if not target.exists():
            print(f'FAIL missing {target}', file=sys.stderr)
            return 1
        if target.read_bytes() != text.encode('utf-8'):
            print('FAIL classification TSV is not reproducible', file=sys.stderr)
            return 1
        print('OK classification TSV matches regeneration')
    return 0


if __name__ == '__main__':
    sys.exit(main())
