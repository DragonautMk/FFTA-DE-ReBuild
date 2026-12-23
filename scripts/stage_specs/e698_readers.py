"""Authenticate the European halfword table helper and its direct callers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E697 = ROOT / "stage/e697-validation"
BUILD = E697 / "build/target/validation/units/e697-single-effect-groups-windows-build-fjxcvesz"
SPEC = Readers(
    name="e698-eur-halfword-helper-readers",
    stage_unit=E697 / "staging/target/validation/units/e697-e400-stage-cvy0aa3y",
    revision="e400-d399", manifest_sha="3afbae841bd6d96977bac9c1f82a52a7aa34ab7fa332658e9163851e075ce280",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="175ea16728a2dde6149f63e9575f1b6a269c92ddd03849297cece9e033070625",
    windows=((0x01ac54, 0x01ad80), (0x03b540, 0x03b5e0), (0x0450e0, 0x045160),
             (0x053830, 0x0538b0), (0x056ca0, 0x056d30), (0x05b290, 0x05b320),
             (0x05c640, 0x05c6d0), (0x05d540, 0x05d5b0), (0x06b7e0, 0x06b8a0)),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
