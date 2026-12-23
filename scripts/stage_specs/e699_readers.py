"""Authenticate selected EUR timed-sound calls and their shared reader."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E697 = ROOT / "stage/e697-validation"
BUILD = E697 / "build/target/validation/units/e697-single-effect-groups-windows-build-fjxcvesz"
SPEC = Readers(
    name="e699-eur-timed-sound-readers",
    stage_unit=E697 / "staging/target/validation/units/e697-e400-stage-cvy0aa3y",
    revision="e400-d399", manifest_sha="3afbae841bd6d96977bac9c1f82a52a7aa34ab7fa332658e9163851e075ce280",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="175ea16728a2dde6149f63e9575f1b6a269c92ddd03849297cece9e033070625",
    windows=((0x0e3800, 0x0e3a40), (0x0e2620, 0x0e2670), (0x0edaa0, 0x0edb00),
             (0x0f68b0, 0x0f6900), (0x0f8b50, 0x0f8bc0), (0x0fe070, 0x0fe0c0),
             (0x10fde0, 0x10fe20), (0x110060, 0x1100b0)),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
