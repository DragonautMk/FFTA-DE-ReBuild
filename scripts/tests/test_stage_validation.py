"""Stage validation with synthetic units: no ROM, Wine or Cargo."""
from argparse import Namespace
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


class StageFixture(unittest.TestCase):
    """A synthetic repository root with stage datasets, builds and consumers."""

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

    def build(self, task, unit_id, status="PASS"):
        unit = self.root / f"stage/{task}-validation/build/target/validation/units/{task}-windows-build-{unit_id}"
        (unit / "work/bin").mkdir(parents=True)
        (unit / "work/bin/recomp.exe").write_bytes(b"MZ synthetic")
        (unit / "unit-result.json").write_text(json.dumps({"status": status}))
        return unit

    def consumer(self, name, protected, status, lease=False):
        """A unit under the shared Wine root that protects stage outputs."""
        unit = self.root / f"stage/e614-validation/wine/target/validation/units/{name}"
        unit.mkdir(parents=True)
        (unit / "unit-result.json").write_text(json.dumps(
            {"status": status, "protected": [str(path) for path in protected]}))
        if lease:
            (unit / stage.LEASE).mkdir()
        return unit

    def retire(self, apply, run=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), mock.patch.object(stage, "pack_path", self.pack):
            (run or (lambda: stage.retire_superseded(self.spec, apply=apply)))()
        return out.getvalue()

    def pack(self, unit, rel, reason):
        # cold_storage has its own tests; record the call and retire like it does.
        self.packed.append((unit.name, rel))
        shutil.rmtree(unit / rel)
        return {"archive_sha256": "0" * 64, "archive_bytes": 7}



class RetentionTests(StageFixture):
    def test_handoff_reference_matches_whole_tokens(self):
        unit = self.dataset("e659", 381, "gi448653", "3H7he1")
        generation = next(unit.glob("work/resources/*/v1/*/generation-*"))
        ref = lambda text: stage.handoff_reference(text, unit, generation, (381, 380))
        self.assertEqual(ref("- Resume: check E659/e381 staging for previews."), "e381")
        self.assertEqual(ref("viewer evidence gi448653 PASS"), "gi448653")
        self.assertEqual(ref("generation-3H7he1"), "generation-3H7he1")
        self.assertEqual(ref("E659 world-map labels"), "e659")
        self.assertIsNone(ref("e3810 e38 xe381 E6590 gi4486530 3H7he12"))
        build = self.build("e672", "yo_da1mg")
        self.assertEqual(stage.handoff_reference("rebuild yo_da1mg first", build), "yo_da1mg")
        self.assertIsNone(stage.handoff_reference("e388 and generation-3H7he1", build))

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
        self.assertIn("handoff names 'e381'", report)
        self.assertIn("named in keep.json: pending comparison", report)
        self.assertIn("Dry run", report)
        self.assertTrue((stale / "work/resources").is_dir())

        report = self.retire(apply=True)
        for unit in (newest, named, cited, failed):
            self.assertTrue((unit / "work/resources").is_dir(), unit.name)
        self.assertFalse((stale / "work/resources").exists())
        receipt = json.loads((stale / "retired-dataset.json").read_text())
        self.assertEqual(receipt["files"], 1)
        self.assertEqual(receipt["reason"], "Retired stage dataset, superseded by e387-d386")
        self.assertEqual(receipt["archive_bytes"], 7)
        self.assertEqual(receipt["restore"], "python3 scripts/cold_storage.py --root stage/e655-validation/staging "
                         "restore target/validation/units/e655-e380-stage-q1w2e3r4/work/resources")
        self.assertEqual(self.packed, [(stale.name, "work/resources")])
        self.assertIn("FAIL: owner decides", report)

    def test_failed_packing_keeps_the_dataset_and_its_build(self):
        self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        stale = self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        build = self.build("e655", "b1b2b3b4")
        self.pack = mock.Mock(side_effect=ValueError("Activity scope already leased"))
        report = self.retire(apply=True)
        self.assertIn("packing failed, unchanged (Activity scope already leased)", report)
        self.assertTrue((stale / "work/resources").is_dir())
        self.assertFalse((stale / "retired-dataset.json").exists())
        self.assertIn(f"{build.relative_to(self.root)} build: its stage keeps a hot dataset", report)
        self.assertEqual(self.pack.call_count, 1)

    def test_unfinished_units_protect_their_inputs(self):
        self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        running = self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        leased = self.dataset("e653", 379, "r1r2r3r4", "GhIjKl")
        finished = self.dataset("e652", 378, "s1s2s3s4", "MnOpQr")
        build = self.build("e655", "b1b2b3b4")
        self.consumer("e681-reader-retry-wine-aaaaaaaa", [running / f"work/resources/{ROM}", build / "work/bin/recomp.exe"],
                      "running")
        # A timed-out unit records FAIL but keeps its lease: its children may live.
        self.consumer("e679-proof-wine-bbbbbbbb", [next(leased.glob("work/resources/*/v1/*/generation-*"))],
                      "FAIL", lease=True)
        self.consumer("e677-proof-wine-cccccccc", [finished / "work/resources"], "PASS")

        report = self.retire(apply=True)
        self.assertIn("protected by unfinished unit stage/e614-validation/wine/target/validation/units/"
                      "e681-reader-retry-wine-aaaaaaaa", report)
        self.assertIn("e679-proof-wine-bbbbbbbb", report)
        self.assertTrue((running / "work/resources").is_dir())
        self.assertTrue((leased / "work/resources").is_dir())
        self.assertTrue((build / "work/bin/recomp.exe").is_file())
        self.assertEqual(self.packed, [(finished.name, "work/resources")])

    def test_builds_follow_their_stage(self):
        self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        self.dataset("e654", 379, "z9y8x7w6", "ZyXwVu", status="FAIL")
        current = self.build("e670", "c1c2c3c4")
        stale = self.build("e655", "b1b2b3b4")
        failed_stage = self.build("e654", "f1f2f3f4")
        proof_only = self.build("e679", "p1p2p3p4")
        shared = self.build("e614", "w1w2w3w4")
        failed_build = self.build("e655", "x1x2x3x4", status="FAIL")
        retired_long_ago = self.build("e650", "o1o2o3o4")
        (retired_long_ago.parents[4] / "staging/target/validation/units/e650-e376-stage-o1").mkdir(parents=True)
        (retired_long_ago.parents[4] / "staging/target/validation/units/e650-e376-stage-o1/retired-dataset.json"
         ).write_text("{}")

        report = self.retire(apply=True, run=lambda: stage.cli_main(["retire", "--apply"]))
        self.assertEqual(sorted(self.packed), sorted([
            ("e655-e380-stage-q1w2e3r4", "work/resources"), (stale.name, "work"), (retired_long_ago.name, "work")]))
        receipt = json.loads((stale / "retired-build.json").read_text())
        self.assertEqual(receipt["reason"], "Retired stage build: every dataset of e655-validation is retired")
        self.assertEqual(receipt["restore"], "python3 scripts/cold_storage.py --root stage/e655-validation/build "
                         f"restore target/validation/units/{stale.name}/work")
        for unit, why in ((current, "its stage keeps a hot dataset"), (failed_stage, "its stage keeps a hot dataset"),
                          (proof_only, "its stage has retired no dataset"), (shared, "shared canonical stage"),
                          (failed_build, "FAIL: owner decides")):
            self.assertTrue((unit / "work/bin/recomp.exe").is_file(), unit.name)
            self.assertIn(f"{unit.relative_to(self.root)} build: {why}", report)
        with self.assertRaises(SystemExit):
            stage.cli_main(["retire", "--keep-predecessor"])

    def test_disk_report_names_the_rule_that_keeps_each_dataset(self):
        self.dataset("e670", 387, "7_c0l0ee", "sSjPFQ")
        self.dataset("e659", 381, "gi448653", "3H7he1")
        self.dataset("e655", 380, "q1w2e3r4", "AbCdEf")
        self.dataset("e654", 379, "z9y8x7w6", "ZyXwVu", status="FAIL")
        self.build("e655", "b1b2b3b4")
        stage.HANDOFF.write_text("- Resume: check E659/e381 staging.\n")
        rules = {revision[0]: rule for revision, _, _, rule in disk_report.datasets()}
        self.assertEqual(rules[387], "newest PASS")
        self.assertEqual(rules[381], "handoff names 'e381'")
        self.assertIn("superseded", rules[380])
        self.assertEqual(rules[379], "FAIL: owner decides")
        (unit, rule), = disk_report.builds()
        self.assertEqual(unit.name, "e655-windows-build-b1b2b3b4")
        self.assertIn("retire --apply", rule)


class RunnerRetentionTests(StageFixture):
    """A PASS unit of any driver that keeps `resources` under a stage staging
    root packs the superseded stage outputs (validation_unit -> retire)."""

    def setUp(self):
        super().setUp()
        for target, name, value in ((validation_unit, "STAGE", self.root / "stage"),
                                    (validation_unit, "ensure_untracked", mock.Mock()),
                                    (validation_unit.shutil, "disk_usage",
                                     mock.Mock(return_value=mock.Mock(free=20 * validation_unit.GIB)))):
            patch = mock.patch.object(target, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def run_stage_unit(self, root):
        code = ("from pathlib import Path; import json; "
                f"g = Path('resources/{ROM}/v1/e391-d390/generation-new'); g.mkdir(parents=True); "
                "(g / 'manifest.toml').write_text('revision = 391'); "
                "Path('result.json').write_text(json.dumps({'status': 'PASS'}))")
        args = Namespace(name="e901-e391-stage", result=["result.json"], evidence=[], protect=[], env=[],
                         wine=False, wine_host=False, wineserver=None, timeout=60, keep_work=None,
                         keep_path=["resources"], keep_reason="Current synthetic dataset",
                         keep_hot="Current synthetic dataset", min_free_gib=5, reserve_gib=1,
                         space_exception=None, command=[sys.executable, "-c", code])
        root.mkdir(parents=True, exist_ok=True)
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()), \
                mock.patch.object(stage, "pack_path", self.pack):
            return validation_unit.run_unit(args, root=root)

    def test_pass_unit_of_any_driver_packs_superseded_outputs(self):
        stale = self.dataset("e900", 390, "q1w2e3r4", "AbCdEf")
        build = self.build("e900", "b1b2b3b4")
        unit = self.run_stage_unit(self.root / "stage/e901-validation/staging")
        self.assertTrue(next(unit.glob("work/resources/*/v1/e391-d390/generation-new")).is_dir())
        self.assertEqual(self.packed, [(stale.name, "work/resources"), (build.name, "work")])
        self.assertTrue((stale / "retired-dataset.json").is_file())

    def test_other_roots_and_errors_leave_outputs_hot(self):
        stale = self.dataset("e900", 390, "q1w2e3r4", "AbCdEf")
        self.run_stage_unit(self.root / "stage/e901-validation/wine")
        self.assertEqual(self.packed, [])
        with mock.patch.object(stage, "unfinished_inputs", side_effect=ValueError("bad receipt")):
            unit = self.run_stage_unit(self.root / "stage/e902-validation/staging")
        self.assertEqual(json.loads((unit / "unit-result.json").read_text())["status"], "PASS")
        self.assertTrue((stale / "work/resources").is_dir())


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
