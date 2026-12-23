"""Attest palette constructor callers outside the retained E685 code window."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685 import calls  # noqa: E402
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import EUR_ROM, ROOT, require  # noqa: E402

E688 = ROOT / "stage/e688-validation"
BUILD = E688 / "build/target/validation/units/e688-effect-groups-windows-build-3zrafv9t"
rom = EUR_ROM.read_bytes()
outside = sorted(pc for pc, dest in calls(rom) if dest in (0xd8214, 0xd8234)
                 and not 0xe7400 <= pc < 0x11e840)
require(len(outside) == 35)
windows = []
for pc in outside:
    start, end = max(0, pc - 256), pc + 4
    if windows and start <= windows[-1][1]:
        windows[-1] = (windows[-1][0], max(windows[-1][1], end))
    else:
        windows.append((start, end))

SPEC = Readers(
    name="e689-eur-palette-branch-readers",
    stage_unit=E688 / "staging/target/validation/units/e688-e395-stage-066i_yw8",
    revision="e395-d394", manifest_sha="287131d8a778279c9ac2570859539ce273d7cc6c08d2158144e4ba3ce9867042",
    cli=BUILD / "work/bin/recomp.exe",
    cli_sha="7fec069a70dd293fdf2b11e26af5255daf6b000a959b1d45d0addfb76fe5c98d",
    windows=tuple(windows),
    inputs=[BUILD / "unit-result.json", BUILD / "evidence/result.json",
            Path(__file__).with_name("e685.py")],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
