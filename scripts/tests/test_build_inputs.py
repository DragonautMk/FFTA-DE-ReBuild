"""Build-input fingerprints with a synthetic git workspace and dep-info files."""
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import build_inputs


class FingerprintTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="ffta inputs ")  # a space, as dep-info escapes it
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        files = {"Cargo.toml": "[workspace]\n", "Cargo.lock": "version = 4\n", "rust-toolchain.toml": "",
                 "crates/a/Cargo.toml": "[package]\n", "crates/a/src/lib.rs": "pub fn a() {}\n",
                 "assets/data.bin": "embedded", "assets/unused.bin": "not read",
                 "docs/development/TASK_HANDOFF.md": "# Handoff\n", ".gitignore": "/stage/\n/ignored/\n",
                 "ignored/generated.rs": "// ignored\n"}
        for name, text in files.items():
            (self.root / name).parent.mkdir(parents=True, exist_ok=True)
            (self.root / name).write_text(text)
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        subprocess.run(["git", "-C", str(self.root), "add", "--", *[n for n in files if not n.startswith("ignored/")]],
                       check=True)
        self.work = self.root / "stage/unit/work"
        self.target = self.work / "cargo-target"
        self.dep_info([r"crates/a/src/lib.rs", r"crates/a/src/../../../assets/data.bin"])

    def dep_info(self, workspace_relative, name="a"):
        """rustc's file (workspace-relative) plus Cargo's (absolute, spaces escaped)."""
        out = self.target / f"release/build/{name}/0123/out"
        out.mkdir(parents=True, exist_ok=True)
        registry = (self.work / "cargo-home/registry/src/x/lib.rs").as_posix().replace(" ", "\\ ")
        (out / f"{name}.d").write_text(f"{out}/lib{name}.rlib: {' '.join(workspace_relative)} {registry}\n\n"
                                       + "".join(f"{path}:\n" for path in workspace_relative)
                                       + "\n# env-dep:CARGO_PKG_NAME=a\n")
        absolute = " ".join((self.root / path).as_posix().replace(" ", "\\ ") for path in workspace_relative)
        (self.target / f"release/{name}.d").write_text(f"{self.target}/release/{name}: {absolute}\n")

    def fingerprint(self):
        before = build_inputs.snapshot(self.root)
        return build_inputs.fingerprint(before, self.root, self.target, exclude=[self.work])

    def test_inputs_are_manifests_crates_and_dep_info_files(self):
        fields, files = self.fingerprint()
        self.assertEqual(sorted(files), ["Cargo.lock", "Cargo.toml", "assets/data.bin", "crates/a/Cargo.toml",
                                         "crates/a/src/lib.rs", "rust-toolchain.toml"])
        self.assertEqual((fields["input_files"], fields["extra_inputs"]), (6, ["assets/data.bin"]))

    def test_handoff_edits_keep_it_and_a_new_module_changes_it(self):
        baseline = self.fingerprint()[0]["inputs_sha256"]
        (self.root / "docs/development/TASK_HANDOFF.md").write_text("# Handoff\n\nEdited.\n")
        (self.root / "assets/unused.bin").write_text("changed, never read")
        self.assertEqual(self.fingerprint()[0]["inputs_sha256"], baseline)
        (self.root / "crates/a/src/new_module.rs").write_text("pub fn b() {}\n")  # untracked
        self.assertNotEqual(self.fingerprint()[0]["inputs_sha256"], baseline)
        (self.root / "crates/a/src/new_module.rs").unlink()
        (self.root / "assets/data.bin").write_text("embedded, changed")
        self.assertNotEqual(self.fingerprint()[0]["inputs_sha256"], baseline)

    def test_cargo_directory_watches_cover_only_snapshotted_crate_files(self):
        baseline = self.fingerprint()
        self.dep_info(["crates/a/../", "crates/a/src"], name="watches")
        self.assertEqual(self.fingerprint(), baseline)
        before = build_inputs.snapshot(self.root)
        (self.root / "crates/a/src/new.rs").write_text("pub fn b() {}\n")
        with self.assertRaisesRegex(ValueError, "missing from the snapshot.*crates/a/src/new.rs"):
            build_inputs.fingerprint(before, self.root, self.target, exclude=[self.work])
        self.dep_info(["assets"], name="outside")
        with self.assertRaisesRegex(ValueError, "missing from the snapshot.*assets"):
            self.fingerprint()

    def test_changed_or_unlisted_inputs_fail(self):
        before = build_inputs.snapshot(self.root)
        (self.root / "assets/data.bin").write_text("edited during the build")
        with self.assertRaisesRegex(ValueError, "1 build inputs changed during the build: assets/data.bin"):
            build_inputs.fingerprint(before, self.root, self.target, exclude=[self.work])
        self.dep_info(["ignored/generated.rs"], name="b")
        with self.assertRaisesRegex(ValueError, "missing from the snapshot.*ignored/generated.rs"):
            self.fingerprint()


if __name__ == "__main__":
    unittest.main()
