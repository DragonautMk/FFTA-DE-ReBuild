"""Attest two EUR effect table constructors and their adjacent callbacks."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E690 = ROOT / "stage/e690-validation"
BUILD = E690 / "build/target/validation/units/e690-branch-palettes-windows-build-uw14nt6l"
SPEC = Readers(
    name="e691-eur-effect-table-readers",
    stage_unit=E690 / "staging/target/validation/units/e690-e396-stage-k2yi2htr",
    revision="e396-d395", manifest_sha="0acff295d7ab9faf432f533830a6cd9c9210d91f6fd44adb81161725b82d961b",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="46ed103aed7e8867b15bee9503bd6a49d28a50bcf09a40844463879b4542f6d7",
    windows=((0x0dd100, 0x0dd520),),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
