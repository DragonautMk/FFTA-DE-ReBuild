"""Attest the EUR effect reader and the code region containing its 197 direct calls."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E684 = ROOT / "stage/e684-validation"
BUILD = E684 / "build/target/validation/units/e684-m4a-track-tails-windows-build-v3c1ikz9"
SPEC = Readers(
    name="e685-eur-effect-record-readers",
    stage_unit=E684 / "staging/target/validation/units/e684-e393-stage-uvfgf7xc",
    revision="e393-d392", manifest_sha="cba76b87466e699ab9053e0cab725ef4f2add689ca713e3d3168c5b9e3262441",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="97b0d2ddf5599f717d2b4a5d0954e218fbdd5b95a470107fc6700078ae2fff5a",
    # Keep caller branches and literal pools together in one disassembly.
    windows=((0x0e0af4, 0x0e0e60), (0x0e7400, 0x11e840)),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
