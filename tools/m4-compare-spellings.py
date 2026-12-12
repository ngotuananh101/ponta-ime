#!/usr/bin/env python3
"""Compare unique canonical forms in the M4 envelope and frozen corpus.

The envelope's authored rule model is independent of the production analyzer.
This reporter expands the two independently specified datasets; neither the
analyzer nor the ceiling supplies cases. Output is synthetic test data only.
"""

import argparse
import itertools
from pathlib import Path
import unicodedata


FIXTURES = Path(__file__).resolve().parents[1] / 'tests' / 'fixtures' / 'corpus'
HELD = {'oet', 'pa', 'păng'}
CHECKED = ('c', 'ch', 'p', 't')
CHECKED_MARKS = '̣́'
ORDINARY_MARKS = '̣́̀̉̃'
VOWELS = 'aăâeêioôơuưy'


def expand(filename, *, envelope=False, omit_held=False):
    """Return the tone-free skeletons and distinct NFC spellings."""
    stems, spellings = set(), set()
    for line in (FIXTURES / filename).read_text(encoding='utf-8').splitlines():
        if not line or line.startswith('#'):
            continue
        stem, a, b, *fields = line.split('\t')
        if omit_held and stem in HELD:
            continue
        assert stem not in stems and stem == unicodedata.normalize('NFC', stem), stem
        stems.add(stem)
        checked = stem.endswith(CHECKED)
        if envelope:
            assert fields[0] == ('P' if checked else 'C'), stem
        else:
            onset, medial, nucleus, coda = map(int, fields)
            assert onset + medial + nucleus + coda == len(stem), stem
            assert stem[len(stem) - coda:].endswith(CHECKED) == checked, stem
        if not checked:
            spellings.add(stem)
        marks = CHECKED_MARKS if checked else ORDINARY_MARKS
        for host, mark in itertools.product({int(a), int(b)}, marks):
            assert stem[host] in VOWELS, (stem, host)
            accented = stem[:host + 1] + mark + stem[host + 1:]
            spellings.add(unicodedata.normalize('NFC', accented))
    return stems, spellings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--list', action='store_true', help='list all envelope spellings and both set differences')
    args = parser.parse_args()

    envelope_stems, envelope_forms = expand('m4-orthography-envelope.tsv', envelope=True)
    original_stems, original_forms = expand('m4.tsv')
    supplement_stems, supplement_forms = expand('m4-supplement.tsv')
    nonheld_stems, nonheld_forms = expand('m4-supplement.tsv', omit_held=True)
    assert not original_stems & supplement_stems
    assert supplement_stems - nonheld_stems == HELD

    corpus_stems = original_stems | supplement_stems
    corpus_forms = original_forms | supplement_forms
    nonheld_corpus = original_forms | nonheld_forms
    envelope_only = envelope_forms - corpus_forms
    corpus_only = corpus_forms - envelope_forms
    for key, items, count in (
        ('envelope_skeletons', envelope_stems, 3136),
        ('corpus_skeletons', corpus_stems, 2964),
        ('envelope_only_skeletons', envelope_stems - corpus_stems, 172),
        ('corpus_only_skeletons', corpus_stems - envelope_stems, 0),
        ('envelope_nfc', envelope_forms, 14636),
        ('corpus_nfc', corpus_forms, 13907),
        ('envelope_only_nfc', envelope_only, 729),
        ('corpus_only_nfc', corpus_only, 0),
        ('corpus_nfc_excluding_holds', nonheld_corpus, 13893),
        ('envelope_minus_corpus_excluding_holds_nfc', envelope_forms - nonheld_corpus, 743),
    ):
        print(f'{key}={len(items)}')
        assert len(items) == count, (key, len(items), count)
    if args.list:
        for name, spellings in (
            ('envelope', envelope_forms),
            ('envelope-only', envelope_only),
            ('corpus-only', corpus_only),
        ):
            for spelling in sorted(spellings):
                print(f'{name}\t{spelling}')


if __name__ == '__main__':
    main()
