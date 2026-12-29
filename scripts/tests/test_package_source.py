"""Verify that the source upload excludes local and generated FFTA2 files."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from zipfile import ZipFile


class SourcePackage(unittest.TestCase):
    def test_only_tracked_source_enters_the_zip(self):
        source = Path(__file__).resolve().parents[1] / 'package_source.py'
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            script = root / 'scripts/package_source.py'
            script.parent.mkdir()
            shutil.copyfile(source, script)
            tracked_tool = 'tools/ffta2/read.py'
            tracked_rom = 'tools/ffta2/mistake.NDS'
            tracked_output = 'tools/ffta2/raw/data/test.json'
            local_output = 'tools/ffta2/converted/data/test.json'
            local_notes = 'docs/private-notes.md'
            for name in (tracked_tool, tracked_rom, tracked_output, local_output, local_notes):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b'synthetic test fixture')

            subprocess.run(['git', 'init', '-q'], cwd=root, check=True)
            subprocess.run(
                ['git', 'add', '--', tracked_tool, tracked_rom, tracked_output],
                cwd=root, check=True,
            )
            subprocess.run([sys.executable, script], cwd=root, check=True, capture_output=True)
            with ZipFile(root / 'target/github-upload/FFTARecomp-source.zip') as archive:
                self.assertIsNone(archive.testzip())
                self.assertEqual(archive.namelist(), [tracked_tool])
