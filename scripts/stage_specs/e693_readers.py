"""Authenticate EUR link-protocol string readers and direct callers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E692 = ROOT / "stage/e692-validation"
BUILD = E692 / "build/target/validation/units/e692-effect-tables-windows-build-pk0trq6d"
SPEC = Readers(
    name="e693-eur-link-string-readers",
    stage_unit=E692 / "staging/target/validation/units/e692-e397-stage-7p7l0kod",
    revision="e397-d396", manifest_sha="eea275afca85f4b0236b044872596296d11eb2c229eb76724bb1e5544a911626",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="bf698e862e9dba864b0f2b0e62bd1266a00b4a930d7d1cd08c5fd03998018e3b",
    windows=((0x003b80, 0x003c40), (0x0c9490, 0x0c94d0), (0x0c9b60, 0x0c9bb0),
             (0x0c9e20, 0x0c9e70), (0x0ca3b0, 0x0ca440), (0x0ca9f0, 0x0caa30),
             (0x0caf40, 0x0caf70)),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
