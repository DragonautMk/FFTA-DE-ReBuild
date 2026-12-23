"""Attest the three literal words after the outer effect caller windows."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e691_readers import SPEC, readers_main  # noqa: E402

POOLS = replace(
    SPEC, name="e691-eur-effect-table-pools",
    windows=((0x11f330, 0x11f334), (0x11f86c, 0x11f870), (0x11fc4c, 0x11fc50)),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e691_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(POOLS, __file__)
