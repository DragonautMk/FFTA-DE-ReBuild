"""Recheck E690's original queued-color copies on its verified dataset."""
import json
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import e690  # noqa: E402
from stage_validation import (ROOT, build_executables, build_receipts, checksum, inventory,
                              passed, proof_result, reader_test, require, save, wine_unit)  # noqa: E402

SCRIPT = Path(__file__).resolve()
SPEC = e690.SPEC
ORIGINAL_BUILD = ROOT / "stage/e690-validation/build/target/validation/units/e690-branch-palettes-windows-build-uw14nt6l"
ORIGINAL_STAGE = ROOT / "stage/e690-validation/staging/target/validation/units/e690-e396-stage-k2yi2htr"
EXPECTED_CHANGES = {
    "crates/recomp/src/rom_data/branch_palette_tests.rs",
    "crates/recomp/src/rom_data/palette_program_runtime_tests.rs",
}


def inputs(test_build):
    passed(ORIGINAL_BUILD / "unit-result.json")
    original = passed(ORIGINAL_STAGE / "unit-result.json")
    receipt = passed(ORIGINAL_STAGE / "evidence/result.json")
    require(original["status"] == "PASS" and receipt["revision"] == SPEC.label
            and receipt["wine_server_drained"] and receipt["cli_created_verified_reused"])
    prior_wine = passed(ROOT / receipt["wine_unit"] / "unit-result.json")
    require(prior_wine["wine_server_drained"] and not prior_wine.get("leases_retained"))
    old_build = passed(ORIGINAL_BUILD / "evidence/result.json")
    new_build = passed(test_build / "evidence/result.json")
    require(old_build["target"] == new_build["target"] == stage_target()
            and old_build["toolchain_image"] == new_build["toolchain_image"]
            and receipt["build_inputs_sha256"] == old_build["inputs_sha256"])
    old = json.loads((ORIGINAL_BUILD / "evidence/inputs.json").read_text())
    new = json.loads((test_build / "evidence/inputs.json").read_text())
    changed = {key for key in old.keys() | new.keys() if old.get(key) != new.get(key)}
    require(changed == EXPECTED_CHANGES, f"unexpected source changes since CLI build: {sorted(changed)}")
    dataset = ORIGINAL_STAGE / "work" / receipt["dataset"]
    require(checksum(dataset / "manifest.toml") == receipt["manifest_sha256"])
    proof = proof_result(SPEC)
    resource_sha, _, _ = e690.sources(SPEC, dataset, proof)
    require(resource_sha == receipt["resource_sha256"])
    return dataset, receipt, build_executables(test_build)["test"]


def stage_target():
    return "x86_64-pc-windows-gnu"


def main():
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        test_build = Path(os.environ["FFTA_BRANCH_TEST_BUILD"])
        dataset, receipt, test_exe = inputs(test_build)
        before = inventory(dataset)
        result = reader_test(SPEC, test_exe, work, dataset)
        require(inventory(dataset) == before, "the reader changed the verified dataset")
        result.update(revision=SPEC.label, dataset=dataset.relative_to(ROOT).as_posix(),
                      manifest_sha256=receipt["manifest_sha256"], resource_sha256=receipt["resource_sha256"],
                      original_stage=ORIGINAL_STAGE.relative_to(ROOT).as_posix(),
                      test_build=test_build.relative_to(ROOT).as_posix(), original_cli_lifecycle=True)
        save(work / "result.json", result)
    else:
        require(len(sys.argv) == 2)
        test_build = Path(sys.argv[1]).resolve()
        dataset, _, test_exe = inputs(test_build)
        protected = [SCRIPT, Path(e690.__file__).resolve(), ROOT / "scripts/stage_validation.py",
                     SPEC.rom, SPEC.previous, dataset, *build_receipts(ORIGINAL_BUILD),
                     ORIGINAL_BUILD / "evidence/inputs.json", *build_receipts(test_build),
                     test_build / "evidence/inputs.json", test_exe, ORIGINAL_STAGE / "unit-result.json",
                     ORIGINAL_STAGE / "evidence/result.json", SPEC.proof_file, SPEC.proof / "unit-result.json"]
        wine_unit("e690-queued-color-confirm-wine", SCRIPT, "check", protected, ["result.json"],
                  ["test-result.json", "wine-test.log"],
                  env=[f"FFTA_BRANCH_TEST_BUILD={test_build}"], timeout=SPEC.timeout)


if __name__ == "__main__":
    main()
