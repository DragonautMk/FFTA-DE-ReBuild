"""Stage validation with synthetic units: no ROM, Wine or Cargo."""
from argparse import Namespace
import contextlib
import dataclasses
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
import stage_proof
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


def toml_resource(row):
    sources = ", ".join(f"{{ offset = {s['offset']}, length = {s['length']} }}" for s in row["sources"])
    return (f'[[resources]]\nid = "{row["id"]}"\npath = "{row["path"]}"\nformat = "raw"\n'
            f'sha256 = "{row["sha256"]}"\nsources = [{sources}]\n')


class PublishSpecTests(StageFixture):
    """Extend-mode publish specs, proofs, build units and reader-only retries."""

    def setUp(self):
        super().setUp()
        self.rom = self.root / "rom.gba"
        self.rom.write_bytes(bytes((i * 7 + 3) % 256 for i in range(4096)))
        self.rom_hash = hashlib.sha256(self.rom.read_bytes()).hexdigest()
        rom = self.rom.read_bytes()
        old_spans = [dict(offset=0x100, length=16), dict(offset=0x300, length=8)]
        self.added = [dict(offset=0x200, length=4)]
        self.previous = self.write_dataset(self.root / "previous", (2, 1), {"a.bin": rom[:8], "r.bin": None},
                                           old_spans)
        new_spans = sorted(old_spans + self.added, key=lambda span: span["offset"])
        self.proof = self.root / "stage/e614-validation/wine/target/validation/units/e899-proof-wine-p1p2p3p4"
        (self.proof / "evidence").mkdir(parents=True)
        (self.proof / "unit-result.json").write_text(json.dumps({"status": "PASS", "wine_server_drained": True}))
        (self.proof / "evidence/result.json").write_text(json.dumps({
            "status": "PASS", "new_ranges": self.added, "source_rom_sha256": self.rom_hash,
            "manifest_sha256": stage.checksum(self.previous / "manifest.toml")}))
        self.stage_unit = self.root / "stage/e900-validation/staging/target/validation/units/e900-e3-stage-s1s2s3s4"
        self.label_dir = f"resources/{self.rom_hash}/v1/e3-d2/generation-new"
        self.dataset = self.write_dataset(self.stage_unit / "work" / self.label_dir, (3, 2),
                                          {"a.bin": rom[:8], "r.bin": None}, new_spans)
        self.spec = stage.Spec(task="e900", revision=(3, 2), mode="extend", previous=self.previous,
                               previous_manifest_sha=stage.checksum(self.previous / "manifest.toml"),
                               resource="r", filename="r.bin", test="t", proof=self.proof,
                               proof_sha=stage.checksum(self.proof / "evidence/result.json"), sizes=(24, 28),
                               rom=self.rom, rom_hash=self.rom_hash)

    def write_dataset(self, path, revision, files, spans):
        rom = self.rom.read_bytes()
        path.mkdir(parents=True)
        files = dict(files, **{"r.bin": b"".join(rom[s["offset"]:s["offset"] + s["length"]] for s in spans)})
        rows = []
        for name, data in files.items():
            (path / name).write_bytes(data)
            rows.append(dict(id=name[0], path=name, sha256=hashlib.sha256(data).hexdigest(),
                             sources=spans if name == "r.bin" else [dict(offset=0, length=8)]))
        (path / "manifest.toml").write_text(
            f'profile = "europe"\nsource_rom_sha256 = "{self.rom_hash}"\nextractor_revision = {revision[0]}\n'
            f'decoder_revision = {revision[1]}\ncoverage = ["a", "r"]\n\n' + "\n".join(map(toml_resource, rows)))
        return path

    def test_extension_keeps_predecessor_spans_and_adds_the_proof_ranges(self):
        proof = stage.proof_result(self.spec)
        sha, unchanged, files = stage.check_sources(self.spec, self.dataset, proof)
        self.assertEqual((sha, unchanged, files), (stage.checksum(self.dataset / "r.bin"), 1, 3))
        data = (self.dataset / "r.bin").read_bytes()
        manifest = (self.dataset / "manifest.toml").read_text()
        (self.dataset / "r.bin").write_bytes(data[:3] + b"\xff" + data[4:])
        with self.assertRaisesRegex(stage.CheckFailed, "differs from its manifest"):
            stage.check_sources(self.spec, self.dataset, proof)
        # A self-consistent manifest does not hide changed bytes: span checks catch them.
        for corrupt, message in ((data[:3] + b"\xff" + data[4:], "predecessor span changed"),
                                 (data[:17] + b"\x00" + data[18:], "differ from the ROM")):
            (self.dataset / "r.bin").write_bytes(corrupt)
            (self.dataset / "manifest.toml").write_text(manifest.replace(
                hashlib.sha256(data).hexdigest(), hashlib.sha256(corrupt).hexdigest()))
            with self.assertRaisesRegex(stage.CheckFailed, message):
                stage.check_sources(self.spec, self.dataset, proof)
        (self.dataset / "r.bin").write_bytes(data)
        (self.dataset / "manifest.toml").write_text(manifest)
        (self.dataset / "a.bin").write_bytes(b"changed!")
        with self.assertRaisesRegex(stage.CheckFailed, "a.bin"):
            stage.check_sources(self.spec, self.dataset, proof)

    def test_proof_is_pinned_and_spec_roles_are_checked(self):
        (self.proof / "evidence/result.json").write_text(json.dumps({"status": "PASS", "new_ranges": []}))
        with self.assertRaisesRegex(stage.CheckFailed, "proof result changed"):
            stage.proof_result(self.spec)
        with self.assertRaisesRegex(ValueError, "needs proof"):
            stage.Spec(task="e900", revision=(3, 2), previous=self.previous, previous_manifest_sha="",
                       resource="r", filename="r.bin", test="t", mode="extend")
        with self.assertRaisesRegex(ValueError, "roles"):
            stage.Spec(task="e900", revision=(3, 2), previous=self.previous, previous_manifest_sha="",
                       resource="r", filename="r.bin", test="t", test_env={"X": "proof"})

    def build_unit(self, name="e900-test-rebuild-b1b2b3b4"):
        build = self.root / f"stage/e900-validation/build/target/validation/units/{name}"
        (build / "work/bin").mkdir(parents=True)
        (build / "evidence").mkdir()
        (build / "work/bin/recomp-tests.exe").write_bytes(b"MZ test")
        (build / "unit-result.json").write_text(json.dumps({"status": "PASS"}))
        (build / "evidence/result.json").write_text(json.dumps({
            "status": "PASS", "target": stage.WINDOWS_TARGET, "artifacts": {"test": {
                "executable": "bin/recomp-tests.exe", "sha256": hashlib.sha256(b"MZ test").hexdigest()}}}))
        return build

    def failed_unit(self, **report):
        failed = self.root / "stage/e614-validation/wine/target/validation/units/e900-wine-f1f2f3f4"
        (failed / "work").mkdir(parents=True)
        (failed / "unit-result.json").write_text(json.dumps(
            dict({"status": "FAIL", "wine_server_drained": True, "leases_retained": False}, **report)))
        (failed / "work/cli-result.json").write_text(json.dumps({
            "status": "PASS", "revision": "e3-d2", "cli_created_verified_reused": True, "dataset": self.label_dir,
            "manifest_sha256": stage.checksum(self.dataset / "manifest.toml"),
            "resource_sha256": stage.checksum(self.dataset / "r.bin")}))
        return failed

    def test_build_executables_are_checked_against_their_receipt(self):
        build = self.build_unit()
        self.assertEqual(stage.build_executables(build), {"test": build / "work/bin/recomp-tests.exe"})
        (build / "work/bin/recomp-tests.exe").write_bytes(b"MZ other")
        with self.assertRaisesRegex(stage.CheckFailed, "test executable changed"):
            stage.build_executables(build)

    def test_retry_reuses_only_an_unchanged_verified_dataset(self):
        build, failed = self.build_unit(), self.failed_unit()
        dataset, receipt, test = stage.retry_inputs(self.spec, failed, build)
        self.assertEqual((dataset, test.name), (self.dataset, "recomp-tests.exe"))
        # A dataset changed after its CLI verification fails before any reader runs.
        rom = self.rom.read_bytes()
        (self.dataset / "a.bin").write_bytes(rom[8:16])
        with self.assertRaises(stage.CheckFailed):
            stage.retry_inputs(self.spec, failed, build)
        (self.dataset / "a.bin").write_bytes(rom[:8])
        shutil.rmtree(failed)
        with self.assertRaisesRegex(stage.CheckFailed, "finished FAIL"):
            stage.retry_inputs(self.spec, self.failed_unit(leases_retained=True), build)

    def test_main_dispatches_build_retry_and_build_unit_drive(self):
        build = self.build_unit()
        script = self.root / "spec.py"
        with mock.patch.object(stage, "build") as built, mock.patch.object(stage, "retry") as retried, \
                mock.patch.object(stage, "drive") as driven:
            stage.main(self.spec, script, ["build", "--test-only"])
            stage.main(self.spec, script, ["retry", str(self.proof), str(build)])
            stage.main(self.spec, script, [str(build)])
        built.assert_called_once_with(self.spec, script, test_only=True, target=stage.WINDOWS_TARGET)
        retried.assert_called_once_with(self.spec, script, self.proof, build)
        driven.assert_called_once_with(self.spec, script, build)
        with mock.patch.object(stage, "build") as built, mock.patch.object(stage, "linux") as linux, \
                mock.patch.object(stage, "linux_check") as linux_check:
            stage.main(self.spec, script, ["build", "--linux"])
            stage.main(self.spec, script, ["linux", str(build)])
            stage.main(self.spec, script, ["linux-check"])
        built.assert_called_once_with(self.spec, script, test_only=False, target=stage.LINUX_TARGET)
        linux.assert_called_once_with(self.spec, script, build)
        linux_check.assert_called_once_with(self.spec, script)
        for argv in (["build", "--release"], ["build", "--linux", "--linux"]):
            with self.assertRaises(SystemExit):
                stage.main(self.spec, script, argv)

    def linux_build_unit(self):
        build = self.root / "stage/e900-validation/build/target/validation/units/e900-linux-build-l1l2l3l4"
        (build / "work/bin").mkdir(parents=True)
        (build / "evidence").mkdir()
        artifacts = {}
        for key, name in (("cli", "recomp"), ("test", "recomp-tests")):
            (build / "work/bin" / name).write_bytes(b"\x7fELF " + name.encode())
            artifacts[key] = {"executable": f"bin/{name}", "sha256": stage.checksum(build / "work/bin" / name)}
        (build / "unit-result.json").write_text(json.dumps({"status": "PASS"}))
        (build / "evidence/result.json").write_text(json.dumps(
            {"status": "PASS", "target": stage.LINUX_TARGET, "artifacts": artifacts}))
        return build

    def published(self, unit, data):
        """A PASS unit whose result names self.dataset as the published one."""
        (unit / "evidence").mkdir(parents=True, exist_ok=True)
        (unit / "unit-result.json").write_text(json.dumps({"status": "PASS"}))
        (unit / "evidence/result.json").write_text(json.dumps(dict(
            status="PASS", revision="e3-d2", manifest_sha256=stage.checksum(self.dataset / "manifest.toml"), **data)))
        return unit

    def test_linux_build_uses_the_linux_image_and_keeps_an_executable(self):
        work = self.root / "work"
        work.mkdir()
        commands = []

        def run(command, cwd, stderr, stdout, check, timeout):
            commands.append(command)
            executable = work / "cargo-target/x86_64-unknown-linux-gnu/release/recomp"
            executable.parent.mkdir(parents=True, exist_ok=True)
            executable.write_bytes(magic)
            executable.chmod(0o755)
            for row in ({"reason": "compiler-artifact", "target": {"name": "recomp", "kind": ["bin"]},
                         "profile": {"test": False}, "executable": str(executable)},
                        {"reason": "build-finished", "success": True}):
                stdout.write((json.dumps(row) + "\n").encode())

        magic = b"\x7fELF synthetic"
        with mock.patch.object(stage.subprocess, "run", run):
            row = stage.compile_binary(work, "cli", False, stage.LINUX_TARGET)
            self.assertEqual(row["executable"], "bin/recomp")
            self.assertTrue(os.access(work / "bin/recomp", os.X_OK))
            command = commands[0]
            self.assertIn(stage.LINUX_IMAGE, command)
            self.assertEqual(command[command.index("--target") + 1], stage.LINUX_TARGET)
            self.assertFalse([arg for arg in command if "mingw" in arg])
            magic = b"MZ synthetic"
            with self.assertRaisesRegex(stage.CheckFailed, "not a x86_64-unknown-linux-gnu executable"):
                stage.compile_binary(work, "cli", False, stage.LINUX_TARGET)

    def test_build_receipt_carries_the_input_fingerprint(self):
        work, script = self.root / "build-work", self.root / "spec.py"
        work.mkdir()
        script.write_text("# spec\n")
        row = {"executable": "bin/recomp", "sha256": "0" * 64, "features": "default"}
        fields = {"inputs_sha256": "f" * 64, "input_files": 1, "extra_inputs": []}
        env = {"FFTA_VALIDATION_WORK": str(work), "FFTA_STAGE_TARGET": stage.LINUX_TARGET}
        with mock.patch.dict(os.environ, env), mock.patch.object(stage, "compile_binary", return_value=row), \
                mock.patch.object(stage.build_inputs, "snapshot", return_value={"Cargo.lock": "1" * 64}), \
                mock.patch.object(stage.build_inputs, "fingerprint",
                                  return_value=(fields, {"Cargo.lock": "1" * 64})) as fingerprint:
            stage.compile_executables(script)
        fingerprint.assert_called_once_with({"Cargo.lock": "1" * 64}, stage.ROOT, work / "cargo-target",
                                            exclude=[work])
        result = json.loads((work / "result.json").read_text())
        self.assertEqual((result["inputs_sha256"], result["target"]), ("f" * 64, stage.LINUX_TARGET))
        self.assertEqual(json.loads((work / "inputs.json").read_text()), {"Cargo.lock": "1" * 64})
        (work / "result.json").unlink()
        with mock.patch.dict(os.environ, env), mock.patch.object(stage, "compile_binary", return_value=row), \
                mock.patch.object(stage.build_inputs, "snapshot", return_value={}), \
                mock.patch.object(stage.build_inputs, "fingerprint", side_effect=ValueError("1 build inputs changed")):
            with self.assertRaisesRegex(stage.CheckFailed, "inputs changed"):
                stage.compile_executables(script)
        self.assertFalse((work / "result.json").exists())

    def test_windows_reference_is_the_one_published_dataset(self):
        wine_units = self.root / "stage/e614-validation/wine/target/validation/units"
        with mock.patch.object(stage, "WINE_ROOT", self.root / "stage/e614-validation/wine"):
            retry = self.published(wine_units / "e900-retry-wine-r1r2r3r4",
                                   {"dataset": self.dataset.relative_to(self.root).as_posix()})
            self.assertEqual(stage.windows_reference(self.spec)[::2], (self.dataset, retry))
            self.published(self.stage_unit, {"dataset": self.label_dir})
            with self.assertRaisesRegex(stage.CheckFailed, "found 2"):
                stage.windows_reference(self.spec)
            shutil.rmtree(retry)
            self.assertEqual(stage.windows_reference(self.spec)[::2], (self.dataset, self.stage_unit))
            (self.dataset / "manifest.toml").write_text("changed")
            with self.assertRaisesRegex(stage.CheckFailed, "changed"):
                stage.windows_reference(self.spec)

    def test_linux_check_matches_the_windows_dataset_and_runs_the_reader_natively(self):
        spec = dataclasses.replace(self.spec, test_env={"FFTA_X_DATASET": "dataset", "FFTA_X_RESULT": "result",
                                                        "FFTA_X_PROOF": "proof"},
                                   expected={"status": "PASS", "checks": 2}, positive=["checks"])
        build, script = self.linux_build_unit(), self.root / "spec.py"
        script.write_text("# spec\n")
        wine_units = self.root / "stage/e614-validation/wine/target/validation/units"
        self.published(wine_units / "e900-retry-wine-r1r2r3r4",
                       {"dataset": self.dataset.relative_to(self.root).as_posix()})
        seen = {}

        def execute(exe, work, log, args, env=None, timeout=1800, native=False):
            self.assertTrue(native)
            self.assertFalse([arg for arg in [*args, *(env or {}).values()] if arg.startswith("Z:")])
            if args[0] != "rom-data":
                seen.update(env)
                Path(env["FFTA_X_RESULT"]).write_text(json.dumps({"status": "PASS", "checks": 2}))
                return "test t ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored"
            verb, target = args[1], Path(args[3])
            if verb == "verify":
                return "ROM_DATA action=verified files=3 runtime=offline"
            revision = target / spec.rom_hash / "v1/e3-d2"
            generation = revision / "generation-native"
            if (revision / "current").exists():
                return f"ROM_DATA action=reused directory={generation}"
            generation.mkdir(parents=True)
            for name in ("manifest.toml", "a.bin", "r.bin"):
                shutil.copyfile(self.dataset / name, generation / name)
            (revision / "current").write_text("generation-native\n")
            return f"ROM_DATA action=created directory={generation}"

        for attempt in ("pass", "differs"):
            work = self.root / f"work-{attempt}"
            work.mkdir()
            env = {"FFTA_VALIDATION_WORK": str(work), "FFTA_STAGE_BUILD": str(build)}
            with mock.patch.dict(os.environ, env), mock.patch.object(stage, "execute", execute), \
                    mock.patch.object(stage, "WINE_ROOT", self.root / "stage/e614-validation/wine"):
                if attempt == "differs":
                    # Same manifest, one more file: the Windows dataset no longer matches.
                    (self.dataset / "extra.bin").write_bytes(b"x")
                    with self.assertRaisesRegex(stage.CheckFailed, "differs from the Windows-published"):
                        stage.linux_check(spec, script)
                    self.assertFalse((work / "result.json").exists())
                    continue
                stage.linux_check(spec, script)
            result = json.loads((work / "result.json").read_text())
            self.assertEqual((result["platform"], result["linux"], result["usa"], result["checks"]),
                             ("linux", "pass", "pending", 2))
            self.assertTrue(result["equal_to_windows"] and result["cli_created_verified_reused"])
            self.assertEqual(result["windows_reference"]["unit"],
                             "stage/e614-validation/wine/target/validation/units/e900-retry-wine-r1r2r3r4")
            self.assertEqual(seen["FFTA_STATE_TEST_ROM"], str(self.rom))
            self.assertEqual(seen["FFTA_X_PROOF"], str(self.proof / "evidence/result.json"))
            self.assertTrue(seen["FFTA_X_DATASET"].endswith("/v1/e3-d2/generation-native"))


class ProofHelperTests(StageFixture):
    def test_disassembly_is_checked_against_the_rom_and_signatures(self):
        rom_path = self.root / "rom.gba"
        rom_path.write_bytes(bytes(range(16)))
        text = "\n".join(f"{0x08000000 + pc:08x}:  {int.from_bytes(bytes(range(16))[pc:pc + 2], 'little'):04x}  op"
                         for pc in range(4, 10, 2))
        with mock.patch.object(stage_proof, "wine", return_value=text):
            operations, report = stage_proof.disassemble(Path("cli.exe"), self.root, [(4, 10)], rom_path)
        self.assertEqual(operations, {4: 0x0504, 6: 0x0706, 8: 0x0908})
        stage_proof.require_signatures(operations, {4: (0x0504, 0x0706)})
        with self.assertRaisesRegex(stage.CheckFailed, "signature"):
            stage_proof.require_signatures(operations, {6: (0x0504,)})
        with mock.patch.object(stage_proof, "wine", return_value=text.replace("0908", "0909")):
            with self.assertRaisesRegex(stage.CheckFailed, "differs from the ROM"):
                stage_proof.disassemble(Path("cli.exe"), self.root, [(4, 10)], rom_path)
        with mock.patch.object(stage_proof, "wine", return_value=text):
            with self.assertRaisesRegex(stage.CheckFailed, "incomplete"):
                stage_proof.disassemble(Path("cli.exe"), self.root, [(4, 12)], rom_path)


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
        rom, previous, work = root / "rom.gba", root / "previous", root / "work"
        staging = root / "stage/e900-validation/staging/target/validation/units/e900-e390-stage-x/work"
        for path in (previous, work, staging):
            path.mkdir(parents=True)
        rom.write_bytes(b"synthetic rom")
        (previous / "manifest.toml").write_text("revision = 1\n")
        spec = stage.Spec(task="e900", revision=(390, 389), previous=previous,
                          previous_manifest_sha=hashlib.sha256(b"revision = 1\n").hexdigest(),
                          resource="r", filename="r.json", format="raw", sources=[], test="t",
                          test_env={}, rom=rom, rom_hash=hashlib.sha256(b"synthetic rom").hexdigest())

        def cli(spec, exe, work, verb, target, expected, native=False):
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
                mock.patch.object(stage, "ROOT", root), \
                mock.patch.object(stage, "check_sources", return_value=("0" * 64, 0, 1)):
            with self.assertRaisesRegex(stage.CheckFailed, "verify did not accept"):
                stage.check(spec)
        self.assertEqual(sorted(path.name for path in work.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
