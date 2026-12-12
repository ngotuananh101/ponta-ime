#!/usr/bin/env python3
"""Exercise the V1 inventory comparator without invoking production code.

Run with: python3 -I tools/test-m4-v1-comparison.py
Temporary fixtures are synthetic; historical corpus inputs are read-only.
"""

import contextlib
import importlib.util
import io
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch


sys.dont_write_bytecode = True
TOOL = Path(__file__).with_name('m4-compare-v1-profile.py')
SPEC = importlib.util.spec_from_file_location('m4_v1_comparison', TOOL)
COMPARATOR = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = COMPARATOR
SPEC.loader.exec_module(COMPARATOR)


class ComparisonTests(unittest.TestCase):
    def run_tool(self, expected, *arguments):
        capture = io.StringIO()
        with patch.object(sys, 'argv', [str(TOOL), str(expected), *arguments]):
            with contextlib.redirect_stdout(capture):
                result = COMPARATOR.main()
        return result, capture.getvalue()

    def test_partial_absence_is_not_a_negative_disposition(self):
        horn = COMPARATOR.FIXTURES / 'm4-v1-horn.tsv'
        result, output = self.run_tool(horn, '--additions', str(horn), '--partial')
        self.assertEqual(result, 0)
        self.assertIn('historical-gap-not-in-partial-input: skeletons=172 forms=729', output)
        self.assertNotIn('without-positive-license', output)
        self.assertIn('expected-minus-tested-positive: skeletons=0 forms=0', output)
        self.assertIn('unlisted forms have no inferred disposition', output)

    def test_partial_input_cannot_pass_full_equality(self):
        horn = COMPARATOR.FIXTURES / 'm4-v1-horn.tsv'
        result, output = self.run_tool(horn, '--additions', str(horn))
        self.assertEqual(result, 1)
        self.assertIn('tested-positive-minus-expected: skeletons=2961 forms=13893', output)

    def complete_tested_fixture(self, directory):
        # Synthetic mechanical comparison control, NOT an independent oracle:
        # assemble tested rows solely to test exact comparison and mutations.
        rows = {}
        for filename in ['m4.tsv', 'm4-supplement.tsv']:
            rows.update(COMPARATOR.load(COMPARATOR.FIXTURES / filename))
        for held in COMPARATOR.HELD:
            del rows[held]
        path = Path(directory) / 'synthetic-comparison-control.tsv'
        self.write_rows(path, rows)
        return path, rows

    @staticmethod
    def write_rows(path, rows):
        path.write_text(''.join(
            '\t'.join(map(str, [row.stem, *row.hosts, *row.segments])) + '\n'
            for row in rows.values()), encoding='utf-8')

    def test_full_equality_accepts_identity_control(self):
        with tempfile.TemporaryDirectory() as directory:
            path, _ = self.complete_tested_fixture(directory)
            result, output = self.run_tool(path)
            self.assertEqual(result, 0)
            self.assertIn('common-skeleton-segment-or-host-mismatches=0', output)
            self.assertIn('tested-positive-minus-expected: skeletons=0 forms=0', output)

    def test_host_swap_fails_even_if_form_union_is_equal(self):
        with tempfile.TemporaryDirectory() as directory:
            path, rows = self.complete_tested_fixture(directory)
            before = COMPARATOR.expand(rows)
            row = rows['hoa']
            self.assertNotEqual(*row.hosts)
            rows['hoa'] = COMPARATOR.Row(row.stem, row.hosts[::-1], row.coda, row.segments)
            self.assertEqual(before, COMPARATOR.expand(rows))
            self.write_rows(path, rows)
            result, output = self.run_tool(path)
            self.assertEqual(result, 1)
            self.assertIn('common-skeleton-segment-or-host-mismatches=1', output)

    def test_missing_split_row_reports_all_eleven_forms(self):
        with tempfile.TemporaryDirectory() as directory:
            path, rows = self.complete_tested_fixture(directory)
            del rows['hoa']
            self.write_rows(path, rows)
            result, output = self.run_tool(path)
            self.assertEqual(result, 1)
            self.assertIn('tested-positive-minus-expected: skeletons=1 forms=11', output)

    def test_independent_replay_can_verify_held_without_rewriting_history(self):
        with tempfile.TemporaryDirectory() as directory:
            expected, rows = self.complete_tested_fixture(directory)
            held_row = COMPARATOR.load(COMPARATOR.FIXTURES / 'm4-supplement.tsv')['oet']
            rows['oet'] = held_row
            self.write_rows(expected, rows)
            result, output = self.run_tool(expected, '--tested-profile', str(expected))
            self.assertEqual(result, 0)
            self.assertIn('held-regressions: skeletons=3 forms=14', output)
            self.assertIn('frozen-positive: skeletons=2961 forms=13893', output)
            self.assertIn('profile-replay-of-held: skeletons=1 forms=2', output)
            self.assertIn('tested-positive: skeletons=2962 forms=13895', output)

    def test_independent_replay_cannot_mask_mismatched_frozen_hosts(self):
        with tempfile.TemporaryDirectory() as directory:
            expected, rows = self.complete_tested_fixture(directory)
            row = rows['hoa']
            rows['hoa'] = COMPARATOR.Row(row.stem, row.hosts[::-1], row.coda, row.segments)
            replay = Path(directory) / 'synthetic-replay-control.tsv'
            self.write_rows(replay, rows)
            result, output = self.run_tool(expected, '--tested-profile', str(replay))
            self.assertEqual(result, 1)
            self.assertIn('profile-replay-metadata-mismatches=1', output)

    def test_checked_row_emits_only_acute_and_dot(self):
        row = COMPARATOR.Row('bưt', (1, 1), 't', (1, 0, 1, 1))
        self.assertEqual(set(row.forms()), {'bứt', 'bựt'})


if __name__ == '__main__':
    unittest.main()
