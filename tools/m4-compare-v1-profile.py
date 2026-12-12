#!/usr/bin/env python3
"""Compare independently licensed V1 skeletons with the frozen M4 fixtures.

The input to this tool is an independently generated positive inventory, not
an analyzer dump. Absence from a partial inventory is not evidence of invalidity
or an outside-profile ruling. This tool reports exact set differences, not gate
acceptance. It does not read product source or call product APIs.
"""

import argparse
from dataclasses import dataclass
from pathlib import Path
import unicodedata


FIXTURES = Path(__file__).resolve().parents[1] / 'tests' / 'fixtures' / 'corpus'
HELD = {'oet', 'pa', 'păng'}
CHECKED = {'p', 't', 'c', 'ch'}
CODAS = CHECKED | {'', 'm', 'n', 'ng', 'nh'}
VOWELS = 'aăâeêioôơuưy'
TONES = ('́', '̀', '̉', '̃', '̣')


@dataclass(frozen=True)
class Row:
    stem: str
    hosts: tuple
    coda: str
    segments: tuple | None

    def forms(self):
        checked = self.coda in CHECKED
        if not checked:
            yield self.stem
        for host in sorted(set(self.hosts)):
            for tone in (TONES[0], TONES[-1]) if checked else TONES:
                yield unicodedata.normalize('NFC', self.stem[:host + 1] + tone + self.stem[host + 1:])


def load(path, *, envelope=False):
    rows = {}
    for number, line in enumerate(path.read_text(encoding='utf-8').splitlines(), 1):
        if not line or line.startswith('#'):
            continue
        stem, a, b, *fields = line.split('\t')
        hosts = int(a), int(b)
        assert stem == stem.lower() and stem == unicodedata.normalize('NFC', stem), (path, number)
        assert not set(unicodedata.normalize('NFD', stem)).intersection(TONES), (path, number)
        assert stem not in rows, (path, number, stem)
        assert all(0 <= h < len(stem) and stem[h] in VOWELS for h in hosts), (path, number)
        segments = None
        if envelope:
            kind, _family = fields
            coda = stem[max(hosts) + 1:].lstrip(VOWELS)
            assert kind == ('P' if coda in CHECKED else 'C'), (path, number)
        else:
            onset, medial, nucleus, final = segments = tuple(map(int, fields))
            coda = stem[onset + medial + nucleus:]
            assert len(coda) == final and onset >= 0 and medial in (0, 1) and nucleus > 0, (path, number)
            assert all(onset <= h < len(stem) - final for h in hosts), (path, number)
        assert coda in CODAS, (path, number, coda)
        rows[stem] = Row(stem, hosts, coda, segments)
    return rows


def expand(rows):
    forms = {}
    for stem, row in rows.items():
        for form in row.forms():
            assert form not in forms, (form, stem, forms.get(form))
            forms[form] = stem
    return forms


def counts(name, forms):
    print(f'{name}: skeletons={len(set(forms.values()))} forms={len(forms)}')


def difference(lhs, rhs):
    return {form: stem for form, stem in lhs.items() if form not in rhs}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('expected', type=Path, help='independent positive inventory (seven-column corpus format)')
    parser.add_argument('--additions', type=Path, action='append', default=[], help='separately tested positive fixture disjoint from frozen replay')
    parser.add_argument('--tested-profile', type=Path, help='fixture from a separately successful exhaustive profile replay; may overlap frozen rows')
    parser.add_argument('--partial', action='store_true', help='inventory is provisional; do not demand set equality')
    parser.add_argument('--list', action='store_true', help='print the exact members of every reported difference')
    args = parser.parse_args()

    expected_rows = load(args.expected)
    expected = expand(expected_rows)
    envelope = expand(load(FIXTURES / 'm4-orthography-envelope.tsv', envelope=True))
    base = load(FIXTURES / 'm4.tsv')
    supplement = load(FIXTURES / 'm4-supplement.tsv')
    assert not base.keys() & supplement.keys() and HELD <= supplement.keys()
    frozen = expand(base | supplement)
    held = expand({stem: supplement[stem] for stem in HELD})
    positive = difference(frozen, held)
    historic_gap = difference(envelope, frozen)
    assert (len(envelope), len(frozen), len(positive), len(held), len(historic_gap),
            len(set(historic_gap.values())), len(difference(envelope, positive))) == (
                14_636, 13_907, 13_893, 14, 729, 172, 743)
    assert not difference(frozen, envelope)
    for name, forms in (('historical-envelope', envelope), ('historical-replay', frozen),
                        ('held-regressions', held), ('historical-gap', historic_gap),
                        ('historical-gap-excluding-held', difference(envelope, positive))):
        counts(name, forms)
    tested_rows = (base | supplement).copy()
    for stem in HELD:
        del tested_rows[stem]
    combined = dict(positive)
    for path in args.additions:
        rows = load(path)
        additions = expand(rows)
        assert not rows.keys() & (tested_rows.keys() | HELD), path
        assert not additions.keys() & (combined.keys() | held.keys()), path
        combined.update(additions)
        tested_rows.update(rows)
    replay_disagree = set()
    if args.tested_profile:
        rows = load(args.tested_profile)
        replay_forms = expand(rows)
        baseline = {**base, **supplement, **tested_rows}
        replay_disagree = {stem for stem in rows.keys() & baseline.keys()
                           if rows[stem] != baseline[stem]}
        print(f'profile-replay-metadata-mismatches={len(replay_disagree)}')
        counts('profile-replay-of-held', {form: stem for form, stem in replay_forms.items()
                                         if stem in HELD})
        if args.list:
            for stem in sorted(replay_disagree):
                print(f'profile-replay-metadata-mismatch\t{stem}\t{baseline[stem]}\t{rows[stem]}')
        # Do not let a second replay replace or hide the baseline metadata.
        combined = replay_forms | combined
        tested_rows = rows | tested_rows
    disagree = {stem for stem in tested_rows.keys() & expected_rows.keys()
                if tested_rows[stem] != expected_rows[stem]}
    print(f'common-skeleton-segment-or-host-mismatches={len(disagree)}')
    if args.list:
        for stem in sorted(disagree):
            print(f'common-skeleton-mismatch\t{stem}\t{expected_rows[stem]}\t{tested_rows[stem]}')

    for name, forms in (('expected-partial' if args.partial else 'expected', expected),
                        ('frozen-positive', positive), ('tested-positive', combined)):
        counts(name, forms)
    for name, forms in (
        ('expected-minus-envelope', difference(expected, envelope)),
        ('expected-minus-frozen-positive', difference(expected, positive)),
        ('expected-minus-tested-positive', difference(expected, combined)),
        ('tested-positive-minus-expected', difference(combined, expected)),
        ('historical-gap-in-partial-input' if args.partial else 'historical-gap-with-positive-license',
         {k: v for k, v in historic_gap.items() if k in expected}),
        ('historical-gap-not-in-partial-input' if args.partial else 'historical-gap-without-positive-license',
         difference(historic_gap, expected)),
    ):
        counts(name, forms)
        if args.list:
            for form, stem in sorted(forms.items()):
                print(f'{name}\t{form}\t{stem}')
    if args.partial:
        print('Partial comparison only: unlisted forms have no inferred disposition.')
        return 0
    if expected != combined or disagree or replay_disagree:
        print('Expected and tested inventory differ in forms, structure or tone hosts.')
        return 1
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
