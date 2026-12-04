"""The Windows stage build helper's receipt, with Docker and Cargo simulated."""
from pathlib import Path
import json
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import build_windows_stage as helper

REAL_RUN = subprocess.run


class ReceiptTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ffta windows build ")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        for name, text in {"Cargo.toml": "[workspace]\n", "Cargo.lock": "version = 4\n",
                           "crates/recomp/src/main.rs": "fn main() {}\n", ".gitignore": "/stage/\n",
                           "docs/development/TASK_HANDOFF.md": "# Handoff\n"}.items():
            (self.root / name).parent.mkdir(parents=True, exist_ok=True)
            (self.root / name).write_text(text)
        REAL_RUN(["git", "init", "-q", str(self.root)], check=True)
        REAL_RUN(["git", "-C", str(self.root), "add", "--all"], check=True)
        self.stage = self.root / "stage/e999-validation"
        self.stage.mkdir(parents=True)
        self.during = None  # edit made by the simulated Cargo run

    def cargo(self, stage, image, args, log):
        (stage / "cargo-home/registry").mkdir(parents=True, exist_ok=True)
        out = stage / f"cargo-target/x86_64-pc-windows-gnu/release/build/recomp/{log}/out"
        out.mkdir(parents=True, exist_ok=True)
        (out / "recomp.d").write_text(f"{out}/recomp: crates/recomp/src/main.rs\n\ncrates/recomp/src/main.rs:\n")
        (out / "recomp.exe").write_bytes(b"MZ " + log.encode())
        if self.during and log == "build-tests":
            name, text = self.during
            (self.root / name).write_text(text)
        return out / "recomp.exe"

    def run_helper(self):
        def run(command, *args, **kwargs):
            if command[:3] == ["docker", "image", "inspect"]:
                return subprocess.CompletedProcess(command, 0)
            return REAL_RUN(command, *args, **kwargs)

        with mock.patch.object(helper, "ROOT", self.root), mock.patch.object(helper, "cargo", self.cargo), \
                mock.patch.object(helper, "current_tag", return_value="tag"), \
                mock.patch.object(helper.subprocess, "run", run), \
                mock.patch.object(helper.subprocess, "check_output", return_value="abc123\n"), \
                mock.patch.object(sys, "argv", ["build_windows_stage.py", str(self.stage)]):
            helper.main()

    def receipt(self):
        return json.loads((self.stage / "bin/build.json").read_text())

    def test_receipt_fingerprints_the_compiler_inputs(self):
        self.during = ("docs/development/TASK_HANDOFF.md", "# Handoff\n\nEdited during the build.\n")
        self.run_helper()
        receipt = self.receipt()
        self.assertEqual((receipt["status"], receipt["git_head"], receipt["input_files"]), ("PASS", "abc123", 3))
        self.assertEqual(sorted(json.loads((self.stage / "bin/inputs.json").read_text())),
                         ["Cargo.lock", "Cargo.toml", "crates/recomp/src/main.rs"])
        self.assertEqual(sorted(receipt["sha256"]), ["recomp-tests.exe", "recomp.exe"])
        self.assertFalse((self.stage / "cargo-target").exists() or (self.stage / "cargo-home").exists())

    def test_a_source_edit_during_the_build_fails(self):
        self.during = ("crates/recomp/src/main.rs", "fn main() { changed() }\n")
        with self.assertRaisesRegex(SystemExit, "ambiguous.*crates/recomp/src/main.rs"):
            self.run_helper()
        receipt = self.receipt()
        self.assertEqual((receipt["status"], receipt["sources_changed_during_build"]), ("AMBIGUOUS_SOURCES", True))


if __name__ == "__main__":
    unittest.main()
