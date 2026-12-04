"""Stage validation with synthetic units: no ROM, Wine or Cargo."""
import contextlib
import hashlib
import os
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import disk_report
import stage_validation as stage
import validation_unit

ROM = "a" * 64


class RetentionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ffta stage ")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        for name, value in (("ROOT", self.root), ("KEEP_FILE", self.root / "keep.json"),
                            ("HANDOFF", self.root / "handoff.md"), ("EUR_HASH", ROM)):
            patch = mock.patch.object(stage, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        self.spec = stage.Spec(task="e900", revision=(390, 389), previous=self.root / "none",
                               previous_manifest_sha="", resource="r", filename="r.json",
                               format="raw", sources=[], test="t", test_env={}, rom_hash=ROM)
        self.packed = []

    def dataset(self, task, revision, unit_id, generation, status="PASS"):
        unit = self.root / f"stage/{task}-validation/staging/target/validation/units/{task}-e{revision}-stage-{unit_id}"
        path = unit / f"work/resources/{ROM}/v1/e{revision}-d{revision - 1}/generation-{generation}"
        path.mkdir(parents=True)
        (path / "manifest.toml").write_text(f"revision = {revision}\n")
        (unit / "unit-result.json").write_text(json.dumps({"status": status}))
        return unit

    def retire(self, apply):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), mock.patch.object(stage, "pack_dataset", self.pack):
            stage.retire_superseded(self.spec, apply=apply)
        return out.getvalue()

    def pack(self, unit, reason):
        # cold_storage has its own tests; record the call and retire like it does.
        self.packed.append((unit.name, reason))
        shutil.rmtree(unit / "work/resources")
        return {"archive_sha256": "0" * 64, "archive_bytes": 7}

    def test_handoff_reference_matches_whole_tokens(self):
        unit = self.dataset("e659", 381, "gi448653", "3H7he1")
        generation = next(unit.glob("work/resources/*/v1/*/generation-*"))
        ref = lambda text: stage.handoff_reference(text, unit, generation, (381, 380))
        self.assertEqual(ref("- Resume: check E659/e381 staging for previews."), "e381")
        self.assertEqual(ref("viewer evidence gi448653 PASS"), "gi448653")
        self.assertEqual(ref("generation-3H7he1"), "generation-3H7he1")
        self.assertEqual(ref("E659 world-map labels"), "e659")
        self.assertIsNone(ref("e3810 e38 xe381 E6590 gi4486530 3H7he12"))

    def test_retire_keeps_newest_named_and_handoff_datasets(self):
        newest = self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        named = self.dataset("e669", 386, "x3b92doh", "IOyClV")
        cited = self.dataset("e659", 381, "gi448653", "3H7he1")
        stale = self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        failed = self.dataset("e654", 379, "z9y8x7w6", "ZyXwVu", status="FAIL")
        generation = next(named.glob("work/resources/*/v1/*/generation-*"))
        stage.KEEP_FILE.write_text(json.dumps({str(generation.relative_to(self.root)): "pending comparison"}))
        stage.HANDOFF.write_text("- Resume: check E659/e381 staging for previews.\n")

        report = self.retire(apply=False)
        self.assertIn("names 'e381'", report)
        self.assertIn("(named: pending comparison)", report)
        self.assertIn("Dry run", report)
        self.assertTrue((stale / "work/resources").is_dir())

        report = self.retire(apply=True)
        for unit in (newest, named, cited, failed):
            self.assertTrue((unit / "work/resources").is_dir(), unit.name)
        self.assertFalse((stale / "work/resources").exists())
        receipt = json.loads((stale / "retired-dataset.json").read_text())
        self.assertEqual(receipt["files"], 1)
        self.assertIn("e387-d386", receipt["reason"])
        self.assertEqual(receipt["archive_bytes"], 7)
        self.assertEqual(receipt["restore"], "python3 scripts/cold_storage.py --root stage/e655-validation/staging "
                         "restore target/validation/units/e655-e380-stage-q1w2e3r4/work/resources")
        self.assertEqual([name for name, _ in self.packed], [stale.name])
        self.assertIn("not PASS, owner decides", report)

    def test_failed_packing_keeps_the_dataset_without_receipt(self):
        self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        stale = self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        self.pack = mock.Mock(side_effect=ValueError("Activity scope already leased"))
        report = self.retire(apply=True)
        self.assertIn("packing failed, dataset unchanged (Activity scope already leased)", report)
        self.assertTrue((stale / "work/resources").is_dir())
        self.assertFalse((stale / "retired-dataset.json").exists())

    def test_disk_report_names_the_rule_that_keeps_each_dataset(self):
        self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        self.dataset("e659", 381, "gi448653", "3H7he1")
        self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        self.dataset("e654", 379, "z9y8x7w6", "ZyXwVu", status="FAIL")
        stage.HANDOFF.write_text("- Resume: check E659/e381 staging.\n")
        rules = {revision[0]: rule for revision, _, _, rule in disk_report.datasets()}
        self.assertEqual(rules[387], "newest PASS")
        self.assertEqual(rules[381], "handoff names 'e381'")
        self.assertIn("superseded", rules[380])
        self.assertEqual(rules[379], "FAIL: owner decides")


class OptimizedPythonTests(unittest.TestCase):
    """Acceptance checks must hold whatever the interpreter's -O setting."""

    def test_optimized_python_cannot_load_the_library(self):
        scripts = Path(stage.__file__).parent
        for flags, env in (([sys.executable, "-O"], {}), ([sys.executable], {"PYTHONOPTIMIZE": "1"})):
            proc = subprocess.run([*flags, "-c", "import stage_validation"], cwd=scripts, capture_output=True,
                                  text=True, env=dict(os.environ, **env))
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("needs assertions", proc.stderr)

    def test_runner_refuses_optimized_children(self):
        self.assertTrue(validation_unit.optimized_python(["PYTHONOPTIMIZE=2"]))
        self.assertFalse(validation_unit.optimized_python(["PYTHONOPTIMIZE=", "OTHER=1"]))

    def test_failing_verify_writes_no_receipt(self):
        temp = tempfile.TemporaryDirectory(prefix="ffta check ")
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        rom, previous, work, staging = root / "rom.gba", root / "previous", root / "work", root / "stage"
        for path in (previous, work, staging):
            path.mkdir()
        rom.write_bytes(b"synthetic rom")
        (previous / "manifest.toml").write_text("revision = 1\n")
        spec = stage.Spec(task="e900", revision=(390, 389), previous=previous,
                          previous_manifest_sha=hashlib.sha256(b"revision = 1\n").hexdigest(),
                          resource="r", filename="r.json", format="raw", sources=[], test="t",
                          test_env={}, rom=rom, rom_hash=hashlib.sha256(b"synthetic rom").hexdigest())

        def cli(spec, exe, work, verb, target, expected):
            if expected == "created":
                generation = target / spec.rom_hash / "v1" / spec.label / "generation-abc"
                generation.mkdir(parents=True)
                (generation / "manifest.toml").write_text("new")
                (generation.parent / "current").write_text("generation-abc\n")
                return f"ROM_DATA action=created directory={stage.win(generation)}"
            # The CLI rejects one file: the count differs from the dataset's.
            return "ROM_DATA action=verified files=0 runtime=offline"

        env = {"FFTA_VALIDATION_WORK": str(work), "FFTA_STAGE_WORK": str(staging),
               "FFTA_STAGE_CLI": "cli.exe", "FFTA_STAGE_TEST": "test.exe"}
        with mock.patch.dict(os.environ, env), mock.patch.object(stage, "cli", cli), \
                mock.patch.object(stage, "check_sources", return_value=("0" * 64, 0, 1)):
            with self.assertRaisesRegex(stage.CheckFailed, "verify did not accept"):
                stage.check(spec)
        self.assertEqual(sorted(path.name for path in work.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
