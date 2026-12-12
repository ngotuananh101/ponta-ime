#!/usr/bin/env python3
"""Contract tests for the independently authored finite V1 rule generator."""
import contextlib
import importlib.util
import io
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('v1_profile', Path(__file__).with_name('m4-v1-profile.py'))
v1 = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = v1
spec.loader.exec_module(v1)


class ProfileContract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = v1.inventory()

    def test_maintainer_horn_decision_generalizes_without_lexical_gate(self):
        for stem in ('ưm', 'hưm', 'bưm', 'bưn', 'phưm', 'vưn', 'giưm', 'giưn', 'bưt', 'bưc'):
            self.assertIn(stem, self.rows)
        self.assertNotIn('bưp', self.rows)
        self.assertEqual(v1.disposition('bưp')[0], 'INVALID_BY_RULE')
        self.assertEqual(v1.forms(self.rows['bưt']), {'bứt', 'bựt'})
        self.assertIn('cươp', self.rows)

    def test_previous_contracts_remain_explicit(self):
        for stem in ('ly', 'my', 'ty', 'hy', 'sy', 'ky', 'giê', 'giêch', 'giênh', 'giêng', 'quâ', 'quơ', 'quôc', 'quyên'):
            self.assertIn(stem, self.rows)
        for stem in ('mian', 'muan', 'mưan', 'quia', 'quiu', 'quiêng', 'gii', 'coa', 'koa', 'gioa'):
            self.assertEqual(v1.disposition(stem)[0], 'INVALID_BY_RULE', stem)

    def test_written_variants_have_consistent_structural_licenses(self):
        for stem in ('hoap', 'hoăp', 'huâc', 'huyn', 'huyp', 'uyn', 'uyp', 'yêc', 'yêp', 'giem', 'quêm'):
            self.assertIn(stem, self.rows, stem)
        for stem in ('uôp', 'uâp', 'oong', 'uya', 'goen', 'quyêm', 'quyêng', 'quyêu'):
            self.assertNotIn(stem, self.rows)
            self.assertEqual(v1.disposition(stem)[0], 'OUTSIDE_V1_PROFILE', stem)
        self.assertEqual(v1.disposition('quyêm')[1], 'V1-QU-SCOPE')

    def test_written_medial_anchors_are_not_limited_to_the_editorial_corpus(self):
        for stem, spelling, host in (
            ('tuê', 'tuệ', 2), ('nhuê', 'nhuệ', 3), ('nguêch', 'nguệch', 3),
            ('quăm', 'quắm', 2), ('quau', 'quạu', 2), ('quao', 'quào', 2),
        ):
            with self.subTest(spelling=spelling):
                self.assertIn(stem, self.rows)
                self.assertEqual(self.rows[stem].hosts, (host, host))
                self.assertIn(spelling, v1.forms(self.rows[stem]))
        for stem in ('cuê', 'nguôêch', 'quia', 'quaut'):
            self.assertNotIn(stem, self.rows)

    def test_gi_inherits_ordinary_nonmedial_codas_without_an_extra_i(self):
        for stem in ('giăc', 'giâp', 'giơm', 'giưng', 'giươp', 'giuôm'):
            self.assertEqual(self.rows[stem].segments[:2], (2, 0), stem)
        self.assertEqual(self.rows['giêu'].hosts, (2, 2))
        self.assertEqual(self.rows['giêu'].segments, (2, 0, 2, 0))
        self.assertEqual(self.rows['giêu'].rule_ids, 'V1-GI;V1-OPEN')
        for stem in ('giia', 'gioa', 'giuê', 'giy', 'giyê'):
            self.assertNotIn(stem, self.rows)

    def test_written_loan_anchors_are_not_limited_to_frozen_rows(self):
        for stem, spelling, host in (
            ('choong', 'choòng', 3), ('goong', 'goòng', 2),
            ('sooc', 'soóc', 2), ('vooc', 'voọc', 2),
            ('pê', 'pê', 1), ('pi', 'pi', 1),
        ):
            with self.subTest(spelling=spelling):
                self.assertIn(stem, self.rows)
                self.assertEqual(self.rows[stem].hosts, (host, host))
                self.assertIn(spelling, v1.forms(self.rows[stem]))
        for stem in ('oong', 'ooc', 'pêc'):
            self.assertEqual(v1.disposition(stem, self.rows)[0], 'OUTSIDE_V1_PROFILE', stem)

    def test_p_inherits_ordinary_rows_but_not_medial_rows(self):
        for stem, form, hosts in (
            ('pin', 'pin', (1, 1)), ('pa', 'pa', (1, 1)),
            ('păng', 'păng', (1, 1)), ('pê', 'pê', (1, 1)),
            ('pip', 'píp', (1, 1)), ('piên', 'piên', (2, 2)),
            ('poa', 'poá', (1, 2)),
        ):
            with self.subTest(stem=stem):
                row = self.rows.get(stem)
                self.assertIsNotNone(row)
                self.assertIn(form, v1.forms(row))
                self.assertEqual(row.hosts, hosts)
                self.assertIn('V1-COMPAT' if stem == 'poa' else 'V1-P', row.rule_ids.split(';'))
        for stem in ('poan', 'poăt', 'puê', 'pâ', 'pêc', 'py'):
            self.assertEqual(v1.disposition(stem, self.rows), ('OUTSIDE_V1_PROFILE', 'V1-P'))
        self.assertEqual(v1.disposition('pưp', self.rows), ('INVALID_BY_RULE', 'V1-HORN'))

    def test_oo_uses_onset_groups_and_checked_tones(self):
        for stem, form, host in (
            ('boong', 'boong', 2), ('xoong', 'xoong', 2),
            ('sooc', 'soóc', 2), ('mooc', 'moóc', 2),
            ('voong', 'voong', 2), ('gioong', 'gioòng', 3),
            ('pooc', 'poóc', 2),
        ):
            with self.subTest(stem=stem):
                row = self.rows.get(stem)
                self.assertIsNotNone(row)
                self.assertEqual(row.hosts, (host, host))
                self.assertIn(form, v1.forms(row))
                self.assertIn('V1-OO', row.rule_ids.split(';'))
                if stem == 'mooc':
                    self.assertEqual(v1.forms(row), {'moóc', 'moọc'})
        for stem in ('oong', 'ooc', 'moon', 'moo'):
            self.assertEqual(v1.disposition(stem, self.rows), ('OUTSIDE_V1_PROFILE', 'V1-OO'))
        self.assertEqual(v1.disposition('quoong', self.rows), ('OUTSIDE_V1_PROFILE', 'V1-QU-SCOPE'))
        self.assertEqual(v1.disposition('koong', self.rows), ('INVALID_BY_RULE', 'V1-ALL'))

    def test_queu_adds_only_one_reserved_u_row(self):
        row = self.rows.get('quêu')
        self.assertIsNotNone(row)
        self.assertEqual(row.hosts, (2, 2))
        self.assertEqual(row.segments, (1, 1, 2, 0))
        self.assertEqual(v1.forms(row), {'quêu', 'quếu', 'quều', 'quểu', 'quễu', 'quệu'})
        self.assertEqual(v1.disposition('quyêu', self.rows), ('OUTSIDE_V1_PROFILE', 'V1-QU-SCOPE'))
        self.assertEqual(v1.disposition('quêun', self.rows), ('INVALID_BY_RULE', 'V1-OPEN-CODA'))

    def test_bare_circumflex_a_preserves_m2_contract(self):
        row = self.rows.get('â')
        self.assertIsNotNone(row)
        self.assertEqual(row.hosts, (0, 0))
        self.assertEqual(row.rule_ids, 'V1-SHORT-BARE;V1-ZERO')
        self.assertIn('ấ', v1.forms(row))
        self.assertEqual(v1.disposition('bâ', self.rows)[0], 'OUTSIDE_V1_PROFILE')
        self.assertIn('quâ', self.rows)

    def test_written_name_and_loan_variants_keep_their_structural_hosts(self):
        for stem, spelling, host, segments in (
            ('pac', 'pác', 1, (1, 0, 1, 1)),
            ('pu', 'pù', 1, (1, 0, 1, 0)),
            ('quơi', 'quới', 2, (1, 1, 2, 0)),
            ('soong', 'soong', 2, (1, 0, 2, 2)),
        ):
            with self.subTest(spelling=spelling):
                self.assertTrue(stem in self.rows, stem)
                row = self.rows[stem]
                self.assertEqual(row.hosts, (host, host))
                self.assertEqual(row.segments, segments)
                self.assertIn(spelling, v1.forms(row))

    def test_segmentation_and_policy_hosts_are_independent_expectations(self):
        for stem, hosts, segments in (
            ('hoa', (1, 2), (1, 1, 1, 0)),
            ('hoan', (2, 2), (1, 1, 1, 1)),
            ('quy', (2, 2), (1, 1, 1, 0)),
            ('quyên', (3, 3), (1, 1, 2, 1)),
            ('giêng', (2, 2), (2, 0, 1, 2)),
            ('uôi', (1, 1), (0, 0, 3, 0)),
        ):
            self.assertEqual(self.rows[stem].hosts, hosts, stem)
            self.assertEqual(self.rows[stem].segments, segments, stem)

    def test_historical_envelope_ordered_hosts_are_audited(self):
        expected = v1.expand(self.rows)
        # Reversing the split hosts leaves the set of NFC forms unchanged.
        with self.assertRaisesRegex(ValueError, 'ordered profile hosts'):
            v1.census({'hoa': ((2, 1), 'F8-oa')}, self.rows, expected, {})

    def test_census_checks_expanded_forms_not_only_skeletons(self):
        expected = v1.expand(self.rows)
        del expected['hoá']
        with self.assertRaisesRegex(ValueError, 'not covered by canonical profile expansion'):
            v1.census({'hoa': ((1, 2), 'F8-oa')}, self.rows, expected, {})

    def test_census_does_not_equate_historical_candidates_with_licenses(self):
        envelope = {
            'hoa': ((1, 2), 'split-open'),
            'bưp': ((1, 1), 'horn-forbidden'),
            'oong': ((1, 1), 'loan-scope'),
        }
        ledger, counts, gaps = v1.census(envelope, self.rows, v1.expand(self.rows), {})
        self.assertEqual(counts, {'VALID_IN_PROFILE': 11, 'INVALID_BY_RULE': 2, 'OUTSIDE_V1_PROFILE': 6})
        self.assertEqual(gaps, counts)
        rows = {fields[0]: fields[3:6] for line in ledger.splitlines()[1:] if (fields := line.split('\t'))}
        self.assertEqual(rows['bứp'], ['INVALID_BY_RULE', 'V1-HORN', 'Invalid'])
        self.assertEqual(rows['oòng'], ['OUTSIDE_V1_PROFILE', 'V1-OO', 'NOT_COMPLETE'])
        self.assertEqual(rows['hoá'][::2], ['VALID_IN_PROFILE', 'CompleteValid'])

    def test_incomplete_g_plus_i_keeps_the_gi_allomorph_exception(self):
        self.assertEqual(v1.disposition('gic', self.rows), ('OUTSIDE_V1_PROFILE', 'V1-GI-SCOPE'))
        self.assertEqual(v1.disposition('gii', self.rows), ('INVALID_BY_RULE', 'V1-GI'))
        self.assertEqual(v1.disposition('ngic', self.rows), ('INVALID_BY_RULE', 'V1-ALL'))
        ledger, counts, _ = v1.census({'gic': ((1, 1), 'gi-prefix')}, self.rows, v1.expand(self.rows), {})
        self.assertEqual(counts, {'OUTSIDE_V1_PROFILE': 2})
        for form in ('gíc', 'gịc'):
            row = next(line.split('\t') for line in ledger.splitlines() if line.startswith(form + '\t'))
            self.assertEqual(row[3:6], ['OUTSIDE_V1_PROFILE', 'V1-GI-SCOPE', 'NOT_COMPLETE'])

    def test_census_licensed_rows_name_the_actual_conformance_test(self):
        ledger, _, _ = v1.census({'hoa': ((1, 2), 'split-open')}, self.rows, v1.expand(self.rows), {})
        for line in ledger.splitlines()[1:]:
            self.assertEqual(line.split('\t')[-1],
                             'engine_m4_corpus::v1_finite_profile_calls_product_for_every_independent_positive')

    def test_generated_artifact_check_rejects_crlf_mutation(self):
        with tempfile.TemporaryDirectory() as directory:
            scratch = Path(directory)
            for name in ('m4.tsv', 'm4-supplement.tsv', 'm4-orthography-envelope.tsv',
                         'm4-v1-expected.tsv', 'm4-v1-classification.tsv'):
                shutil.copyfile(v1.FIXTURES / name, scratch / name)
            with patch.object(v1, 'FIXTURES', scratch), patch.object(sys, 'argv', ['profile', '--check']):
                with contextlib.redirect_stdout(io.StringIO()):
                    v1.main()
                    path = scratch / 'm4-v1-classification.tsv'
                    path.write_bytes(path.read_bytes().replace(b'\n', b'\r\n'))
                    with self.assertRaisesRegex(SystemExit, 'Regeneration mismatch'):
                        v1.main()

    def test_no_silent_conflicting_parses_or_noncanonical_forms(self):
        expanded = v1.expand(self.rows)
        self.assertGreater(len(expanded), 0)
        for stem, row in self.rows.items():
            self.assertEqual(sum(row.segments), len(stem))
            self.assertTrue(row.rule_ids)
            for form in v1.forms(row):
                self.assertEqual(form, v1.nfc(form))
                self.assertEqual(expanded[form], stem)


if __name__ == '__main__':
    unittest.main()
