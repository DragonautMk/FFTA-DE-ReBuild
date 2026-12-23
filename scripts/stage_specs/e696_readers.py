"""Authenticate the EUR effect constructor and its ten direct callers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E695 = ROOT / "stage/e695-validation"
BUILD = E695 / "build/target/validation/units/e695-residual-obj-windows-build-upqlec7k"
SPEC = Readers(
    name="e696-eur-effect-constructor-readers",
    stage_unit=E695 / "staging/target/validation/units/e695-e399-stage-sc76g7zh",
    revision="e399-d398", manifest_sha="927203184bfc2a394ee4716735e0b19b43871c2ad6a7145a04f12029997078a9",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="13cb02c207ce70d8da6d4b92c6e396f595279b90f9d2c75b709f34150e2d2bcf",
    windows=((0x0e1fc0, 0x0e2180), (0x0f8ac0, 0x0f8b70), (0x0f94d0, 0x0f9530),
             (0x0fb7f0, 0x0fb850), (0x0fbf50, 0x0fbfb0), (0x0fdd60, 0x0fddc0),
             (0x0fe1d0, 0x0fe240), (0x101880, 0x1018e0), (0x10fba0, 0x10fc00),
             (0x11cd20, 0x11cda0), (0x11d5c0, 0x11d650)),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
