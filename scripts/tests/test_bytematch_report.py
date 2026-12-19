import sys
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bytematch_publish as publisher
import bytematch_report as report


class ByteMatchReportTests(unittest.TestCase):
    def test_exact_bytes_must_agree_with_objdiff_match(self):
        expected = {'unit': ('candidate', 2, 'matching/example.c', 'sample', False)}
        unit = {'name': 'unit', 'functions': [{'name': 'candidate', 'size': '2'}],
                'metadata': {'source_path': 'matching/example.c', 'progress_categories': ['sample']},
                'measures': {'total_code': '2', 'matched_code': '0', 'matched_functions': 0}}
        payload = {'units': [unit], 'measures': {'total_functions': 1, 'total_code': '2'}}
        report.validate_report(payload, expected)
        unit['measures']['matched_functions'] = 1
        unit['measures']['matched_code'] = '2'
        with self.assertRaises(ValueError):
            report.validate_report(payload, expected)

    def test_reference_only_unit_cannot_count_as_matched(self):
        expected = {'unit': ('func', 2, None, 'sample', None)}
        payload = {'units': [{'name': 'unit', 'functions': [{'name': 'func', 'size': 2}],
                              'metadata': {'progress_categories': ['sample']},
                              'measures': {'total_code': '2', 'matched_code': '2',
                                           'matched_functions': 1}}],
                   'measures': {'total_functions': 1, 'total_code': '2',
                                'matched_functions': 1, 'matched_code': '2'}}
        with self.assertRaises(ValueError):
            report.validate_report(payload, expected)

    def test_inconsistent_aggregate_is_rejected(self):
        expected = {'unit': ('func', 2, None, 'sample', None)}
        payload = {'units': [{'name': 'unit', 'functions': [{'name': 'func', 'size': 2}],
                              'metadata': {'progress_categories': ['sample']},
                              'measures': {'total_code': '2'}}],
                   'measures': {'total_functions': 1, 'total_code': '2', 'matched_functions': 1}}
        with self.assertRaisesRegex(ValueError, 'totals'):
            report.validate_report(payload, expected)

    def test_wrong_rom_is_rejected_before_tools_are_run(self):
        with self.assertRaisesRegex(ValueError, 'SHA-256 mismatch'):
            report.generate_report(b'not the ROM', 'gcc', 'objdiff')

    def test_cli_will_not_overwrite_a_tool(self):
        with tempfile.TemporaryDirectory() as name:
            tool = Path(name) / 'fake-tool'
            tool.write_text('keep this tool')
            tool.chmod(0o700)
            result = subprocess.run([sys.executable, Path(report.__file__), '--rom', Path(name) / 'rom',
                                     '--output', tool, '--compiler', tool, '--objdiff', tool],
                                    capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(tool.read_text(), 'keep this tool')
            self.assertIn('source inputs and tools', result.stderr)

    def test_publisher_fetches_every_source_from_the_selected_commit(self):
        commit = 'a' * 40
        requests = []

        def fake_file(revision, path, limit):
            requests.append((revision, path, limit))
            return path.encode()

        def fake_generate(rom, compiler, objdiff, source, **kwargs):
            self.assertEqual(source.read_bytes(), report.SOURCE.as_posix().encode())
            self.assertEqual(kwargs['seed_data'], publisher.SEEDS_SOURCE.encode())
            self.assertEqual(set(kwargs['candidate_sources']), set(report.ROUTINES))
            for key, path in kwargs['candidate_sources'].items():
                self.assertEqual(path.read_bytes(),
                                 report.ROUTINES[key].source.relative_to(report.ROOT).as_posix().encode())
            self.assertEqual(kwargs['agbcc'], 'agbcc')
            return {'ok': True}

        with patch.object(publisher, 'published_file', side_effect=fake_file), \
             patch.object(publisher, 'reference_rom', return_value=b'rom'), \
             patch.object(publisher, 'executable', side_effect=lambda name: name), \
             patch.object(publisher, 'generate_report', side_effect=fake_generate):
            self.assertEqual(publisher.report_for(commit, Path('rom'), 'gcc', 'objdiff', 'agbcc'),
                             {'ok': True})
        self.assertEqual(len(requests), 2 + len(report.ROUTINES))
        self.assertTrue(all(revision == commit for revision, _, _ in requests))


if __name__ == '__main__':
    unittest.main()
