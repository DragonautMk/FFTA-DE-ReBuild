"""Attest the EUR helper and callbacks selected by its effect arguments."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E686 = ROOT / "stage/e686-validation"
BUILD = E686 / "build/target/validation/units/e686-effect-parameters-windows-build-37wanpva"
SPEC = Readers(
    name="e687-eur-effect-argument-readers",
    stage_unit=E686 / "staging/target/validation/units/e686-e394-stage-q9g55uyc",
    revision="e394-d393", manifest_sha="bb4c46a1644c71f9aa124d6958e09e03013af5ed52f0bdfc3c7c5cf7fa21edf4",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="fc218fe1a0f3ec3c076341b6df877c1fbe4dd9f6ff38192eaf3de1492ea8f7a6",
    windows=((0x0e1a78, 0x0e1c3c),),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
