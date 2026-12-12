#!/usr/bin/env python3
"""Independent V1 written-profile generator and whole historical-census audit.

Membership is generated solely from docs/ORTHOGRAPHY_PROFILE_V1.md rules.
Historical fixtures are read only AFTER inventory construction for comparison.
No production source or product API supplies expectations. Stdlib only.
"""
import argparse
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / 'tests/fixtures/corpus'
ORD = ('', 'b', 'c', 'ch', 'd', 'đ', 'g', 'gh', 'h', 'k', 'kh', 'l', 'm', 'n', 'ng', 'ngh', 'nh', 'ph', 'r', 's', 't', 'th', 'tr', 'v', 'x')
MED = ('', 'ch', 'd', 'đ', 'h', 'kh', 'l', 'n', 'ng', 'nh', 'r', 's', 't', 'th', 'tr', 'x')
VOWELS = 'aăâeêioôơuưy'
CHECKED = {'p', 't', 'c', 'ch'}
TONES = ('́', '̀', '̉', '̃', '̣')
HELD = {'oet', 'pa', 'păng'}


def nfc(text):
    return unicodedata.normalize('NFC', text)


@dataclass(frozen=True)
class Row:
    stem: str
    hosts: tuple
    segments: tuple
    rule_ids: str

    @property
    def coda(self):
        return self.stem[sum(self.segments[:3]):]


def forms(row):
    result = set() if row.coda in CHECKED else {row.stem}
    for host in set(row.hosts):
        for mark in (TONES[0], TONES[-1]) if row.coda in CHECKED else TONES:
            result.add(nfc(row.stem[:host + 1] + mark + row.stem[host + 1:]))
    return result


def expand(rows):
    result = {}
    for stem, row in rows.items():
        for form in forms(row):
            if form in result:
                raise ValueError(('duplicate form', form, stem, result[form]))
            result[form] = stem
    return result


def allomorph(onset, first):
    if onset == 'c':
        return first not in 'eêiy'
    if onset == 'k':
        return first in 'eêiy'
    if onset in ('g', 'ng'):
        return first not in 'eêiy'
    if onset in ('gh', 'ngh'):
        return first in 'eêi'
    return True


def inventory():
    out = {}

    def add(onset, medial, nucleus, coda, host, rule, split=False):
        stem = onset + medial + nucleus + coda
        a = len(onset) if split and not coda else len(onset + medial) + host
        b = len(onset + medial) + host
        row = Row(stem, (a, b), tuple(map(len, (onset, medial, nucleus, coda))), rule)
        previous = out.get(stem)
        if previous and (previous.hosts != row.hosts or previous.segments != row.segments):
            raise ValueError(('conflicting parse', previous, row))
        if previous:
            row = Row(stem, row.hosts, row.segments, ';'.join(sorted(set(previous.rule_ids.split(';')) | set(rule.split(';')))))
        out[stem] = row

    basic = {
        'a': (' m n ng nh p t c ch', 0, 'V1-MONO'),
        'ă': ('m n ng p t c', 0, 'V1-SHORT'),
        'â': ('m n ng p t c', 0, 'V1-SHORT'),
        'e': (' m n ng p t c', 0, 'V1-MONO'),
        'ê': (' m n nh p t ch', 0, 'V1-FRONT'),
        'i': (' m n nh p t ch', 0, 'V1-FRONT'),
        'o': (' m n ng p t c', 0, 'V1-MONO'),
        'ô': (' m n ng p t c', 0, 'V1-MONO'),
        'ơ': (' m n p t', 0, 'V1-MONO'),
        'u': (' m n ng p t c', 0, 'V1-MONO'),
        'ư': (' m n ng t c', 0, 'V1-HORN'),
        'iê': ('m n ng p t c', 1, 'V1-CLOSED'),
        'iêu': ('', 1, 'V1-CLOSED'),
        'uô': ('m n ng t c', 1, 'V1-CLOSED'),
        'ươ': ('m n ng p t c', 1, 'V1-CLOSED'),
    }
    for nucleus in 'ai ao au ay âu ây eo êu ia iu oi ôi ơi ua ui ưa ưi ưu'.split():
        basic[nucleus] = ('', 0, 'V1-OPEN')
    for nucleus in ('uôi', 'ươi', 'ươu'):
        basic[nucleus] = ('', 1, 'V1-OFFGLIDE')

    def finals(value):
        return value.split(' ')  # leading blank explicitly licenses open

    for nucleus, (codas, host, rule) in basic.items():
        for onset in (*ORD, 'p'):
            if not allomorph(onset, nucleus[0]) or (not onset and nucleus in ('iê', 'iêu')):
                continue
            onset_rule = 'V1-P' if onset == 'p' else 'V1-ONS;V1-ALL'
            for coda in finals(codas):
                add(onset, '', nucleus, coda, host, onset_rule + ';' + rule + (';V1-ZERO' if not onset else ''))
    add('', '', 'â', '', 0, 'V1-SHORT-BARE;V1-ZERO')
    for onset in ('', 'h', 'k', 'l', 'm', 's', 't'):
        add(onset, '', 'y', '', 0, 'V1-Y;V1-ALL')
    for nucleus, codas in (('yê', 'm n ng p t c'), ('yêu', '')):
        for coda in finals(codas):
            add('', '', nucleus, coda, 1, 'V1-INITIAL-YE;V1-ZERO')

    medial = (
        ('o', 'a', ' m n ng nh p t c ch', 'V1-OA', True, MED),
        ('o', 'ai', '', 'V1-OA', False, MED),
        ('o', 'ao', '', 'V1-OA', False, MED),
        ('o', 'ay', '', 'V1-OA', False, MED),
        ('o', 'ă', 'm n ng p t c', 'V1-OA-SHORT', False, MED),
        ('o', 'e', ' n t', 'V1-OE', True, MED),
        ('o', 'eo', '', 'V1-OE', False, MED),
        ('u', 'â', 'n ng t c', 'V1-UA', False, MED),
        ('u', 'ây', '', 'V1-UA', False, MED),
        ('u', 'ê', ' ch nh', 'V1-UE', False, MED),
        ('u', 'ơ', '', 'V1-UO', False, MED),
        ('u', 'y', ' n nh p t ch', 'V1-UY', True, MED),
        ('u', 'yê', 'n t', 'V1-UYE', False, MED),
        ('u', 'ya', '', 'V1-UYA', False, ('kh',)),
        ('u', 'yu', '', 'V1-UYA', False, ('kh',)),
    )
    for med, nucleus, codas, rule, split, onsets in medial:
        for onset in onsets:
            for coda in finals(codas):
                add(onset, med, nucleus, coda, int(nucleus == 'yê'), 'V1-MED;' + rule, split)
    for onset, med, nucleus, coda, split in (
        ('b', 'o', 'a', '', True), ('b', 'u', 'y', 't', True),
        ('ph', 'u', 'y', '', True), ('v', 'o', 'a', 'n', True),
        ('p', 'o', 'a', '', True), ('g', 'o', 'a', '', True),
    ):
        add(onset, med, nucleus, coda, 0, 'V1-MED;V1-COMPAT', split)
    oo_groups = (
        (tuple(onset for onset in ORD if onset and allomorph(onset, 'o')), 'V1-ALL'),
        (('gi',), 'V1-GI'),
        (('p',), 'V1-P'),
    )
    for onsets, onset_rule in oo_groups:
        for onset in onsets:
            for coda in ('c', 'ng'):
                add(onset, '', 'oo', coda, 1, 'V1-OO;' + onset_rule)

    # gi uses the g+i single-vowel path and the explicit gi+vowel path.
    for coda in finals(basic['i'][0]):
        add('g', '', 'i', coda, 0, 'V1-GI')
    for nucleus, (codas, host, _rule) in basic.items():
        if nucleus.startswith('i'):
            continue
        if nucleus == 'ê':
            codas = ' m n ng nh p t c ch'
        for coda in finals(codas):
            add('gi', '', nucleus, coda, host, 'V1-GI;' + _rule)
    for nucleus in ('a', 'ai', 'ao', 'au', 'ay', 'ă', 'â', 'ây', 'e', 'eo', 'ê', 'êu', 'i', 'ô', 'ơ', 'ơi', 'y', 'yê'):
        if nucleus == 'â':
            codas, host = ' m n ng p t c', 0
        elif nucleus == 'y':
            codas, host = ' nh t ch', 0
        elif nucleus == 'yê':
            codas, host = 'n t', 1
        else:
            codas, host, _ = basic[nucleus]
        for coda in finals(codas):
            add('q', 'u', nucleus, coda, host, 'V1-QU')
    return out


def split(stem):
    first = next((i for i, ch in enumerate(stem) if ch in VOWELS), len(stem))
    last = max((i for i, ch in enumerate(stem) if ch in VOWELS), default=-1)
    onset, cluster, coda = stem[:first], stem[first:last + 1], stem[last + 1:]
    if stem.startswith('qu'):
        return 'q', 'u', cluster[1:], coda
    if stem.startswith('gi') and len(cluster) > 1:
        return 'gi', '', cluster[1:], coda
    if cluster in ('oa', 'oai', 'oao', 'oay', 'oă', 'oe', 'oeo', 'uâ', 'uây', 'uê', 'uơ', 'uy', 'uyê', 'uya', 'uyu'):
        return onset, cluster[0], cluster[1:], coda
    return onset, '', cluster, coda


def disposition(stem, rows=None):
    rows = inventory() if rows is None else rows
    if stem in rows:
        return 'VALID_IN_PROFILE', rows[stem].rule_ids
    onset, med, nucleus, coda = split(stem)
    if nucleus == 'ư' and coda == 'p':
        return 'INVALID_BY_RULE', 'V1-HORN'
    if nucleus in ('ia', 'ua', 'ưa', 'ai', 'ao', 'au', 'ay', 'âu', 'ây', 'eo', 'êu', 'iu', 'oi', 'ôi', 'ơi', 'ui', 'ưi', 'ưu', 'uôi', 'ươi', 'ươu') and coda:
        return 'INVALID_BY_RULE', 'V1-OPEN-CODA'
    if stem.startswith('q') and not stem.startswith('qu'):
        return 'INVALID_BY_RULE', 'V1-QU'
    if stem.startswith('qu') and nucleus in ('ia', 'iu', 'iê', 'iêu'):
        return 'INVALID_BY_RULE', 'V1-QU'
    if stem.startswith('gii'):
        return 'INVALID_BY_RULE', 'V1-GI'
    if onset == 'gi' and nucleus in ('oa', 'oai', 'oao', 'oay', 'oă', 'oe', 'oeo', 'uâ', 'uây', 'uê', 'uơ', 'uy', 'uyê', 'uya', 'uyu'):
        return 'INVALID_BY_RULE', 'V1-MED'
    if med and onset in ('c', 'k', 'gi'):
        return 'INVALID_BY_RULE', 'V1-MED'
    # The written gi exception applies to both licensed and incomplete g+i.
    if (onset, med, nucleus) == ('g', '', 'i'):
        return 'OUTSIDE_V1_PROFILE', 'V1-GI-SCOPE'
    if onset in ORD and nucleus and not allomorph(onset, (med + nucleus)[0]):
        return 'INVALID_BY_RULE', 'V1-ALL'
    if onset == 'q':
        return 'OUTSIDE_V1_PROFILE', 'V1-QU-SCOPE'
    if nucleus == 'oo':
        return 'OUTSIDE_V1_PROFILE', 'V1-OO'
    if onset == 'p':
        return 'OUTSIDE_V1_PROFILE', 'V1-P'
    if med and onset in ('b', 'm', 'ph', 'v', 'g'):
        return 'OUTSIDE_V1_PROFILE', 'V1-COMPAT'
    if med:
        return 'OUTSIDE_V1_PROFILE', {'oa': 'V1-OA', 'oă': 'V1-OA-SHORT', 'oe': 'V1-OE', 'uâ': 'V1-UA', 'uê': 'V1-UE', 'uơ': 'V1-UO', 'uy': 'V1-UY', 'uyê': 'V1-UYE', 'uya': 'V1-UYA', 'uyu': 'V1-UYA'}.get(med + nucleus, 'V1-MED-SCOPE')
    if onset == 'gi':
        return 'OUTSIDE_V1_PROFILE', 'V1-GI-SCOPE'
    return 'OUTSIDE_V1_PROFILE', 'V1-RIME-SCOPE'


def load_fixture(name, envelope=False):
    result = {}
    for line in (FIXTURES / name).read_text(encoding='utf-8').splitlines():
        if not line or line.startswith('#'):
            continue
        stem, a, b, *rest = line.split('\t')
        if stem in result:
            raise ValueError(f'{name}: duplicate skeleton {stem!r}')
        hosts = (int(a), int(b))
        if stem != nfc(stem.lower()) or any(not 0 <= h < len(stem) or stem[h] not in VOWELS for h in hosts):
            raise ValueError(f'{name}: invalid skeleton or host {line!r}')
        if envelope:
            kind, family = rest
            coda = split(stem)[-1]
            if kind != ('P' if coda in CHECKED else 'C'):
                raise ValueError(f'{name}: checked-final metadata differs for {stem!r}')
            result[stem] = (hosts, family)
        else:
            onset, medial, nucleus, coda = segments = tuple(map(int, rest))
            if onset < 0 or medial not in (0, 1) or nucleus < 1 or coda < 0 or sum(segments) != len(stem):
                raise ValueError(f'{name}: invalid segmentation {line!r}')
            result[stem] = Row(stem, hosts, segments, 'historical-audit-subject')
    return result


def census(envelope, rows, expected, replay):
    counts = Counter()
    gap_counts = Counter()
    seen = set()
    lines = ['form\tskeleton\tfamily\tclass\trule_ids\texpected_parser\texpected_composition\ttest_reference']
    for stem, (hosts, family) in sorted(envelope.items()):
        cls, rules = disposition(stem, rows)
        coda = split(stem)[-1]
        audit_row = Row(stem, hosts, (0, 0, len(stem) - len(coda), len(coda)), '')
        if stem in rows and hosts != rows[stem].hosts:
            raise ValueError(f'Historical envelope differs from ordered profile hosts: {stem!r}')
        for form in sorted(forms(audit_row)):
            if form in seen:
                raise ValueError(f'Duplicate historical envelope form: {form!r}')
            seen.add(form)
            if cls == 'VALID_IN_PROFILE' and expected.get(form) != stem:
                raise ValueError(f'Historical candidate not covered by canonical profile expansion: {form!r}')
            if cls != 'VALID_IN_PROFILE' and form in expected:
                raise ValueError(f'Nonpositive historical candidate intersects profile expansion: {form!r}')
            counts[cls] += 1
            if form not in replay:
                gap_counts[cls] += 1
            parser = {'VALID_IN_PROFILE': 'CompleteValid', 'INVALID_BY_RULE': 'Invalid',
                      'OUTSIDE_V1_PROFILE': 'NOT_COMPLETE'}[cls]
            behavior = 'licensed-rendered;RestoreRaw=raw' if cls == 'VALID_IN_PROFILE' else 'preserve;strict-noncomplete=raw;free=rendered;RestoreRaw=raw'
            reference = ('engine_m4_corpus::v1_finite_profile_calls_product_for_every_independent_positive'
                         if cls == 'VALID_IN_PROFILE' else 'V1-conformance-PENDING:' + stem)
            lines.append('\t'.join((form, stem, family, cls, rules, parser, behavior, reference)))
    return '\n'.join(lines) + '\n', counts, gap_counts


def artifacts():
    rows = inventory()  # Construct all memberships before opening audit inputs.
    expected = expand(rows)
    base = load_fixture('m4.tsv')
    supplement = load_fixture('m4-supplement.tsv')
    if overlap := base.keys() & supplement.keys():
        raise ValueError(f'Historical fixture overlap: {sorted(overlap)}')
    frozen = base | supplement
    envelope = load_fixture('m4-orthography-envelope.tsv', True)
    replay = expand(frozen)
    positives = {form: stem for form, stem in replay.items() if stem not in HELD}
    classification, counts, gap_counts = census(envelope, rows, expected, replay)
    serialized = '# Independent V1 profile; generated by tools/m4-v1-profile.py\n'
    serialized += '\n'.join('\t'.join(map(str, (s, *r.hosts, *r.segments))) for s, r in sorted(rows.items())) + '\n'
    print('expected skeletons/forms:', len(rows), len(expected))
    print('whole candidate forms:', dict(sorted(counts.items())))
    print('historical gap skeletons:', len(set(envelope) - set(frozen)), 'forms:', dict(sorted(gap_counts.items())))
    print('historical replay/positive/held forms:', len(replay), len(positives), len(replay) - len(positives))
    for label, lhs, rhs in (('expected-minus-positive', expected, positives), ('positive-minus-expected', positives, expected)):
        diff = lhs.keys() - rhs.keys()
        print(label, 'skeletons/forms:', len({lhs[f] for f in diff}), len(diff))
    common = rows.keys() & frozen.keys()
    mismatch = [s for s in sorted(common) if (rows[s].hosts, rows[s].segments) != (frozen[s].hosts, frozen[s].segments)]
    print('common metadata mismatches:', mismatch)
    return serialized, classification


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    serialized, classification = artifacts()
    for name, content in (('m4-v1-expected.tsv', serialized), ('m4-v1-classification.tsv', classification)):
        path = FIXTURES / name
        encoded = content.encode('utf-8')
        if args.write:
            path.write_bytes(encoded)
        if args.check and (not path.exists() or path.read_bytes() != encoded):
            raise SystemExit('Regeneration mismatch: ' + str(path))
    print('Inventory construction/classification only; product conformance and coverage remain pending.')


if __name__ == '__main__':
    main()
