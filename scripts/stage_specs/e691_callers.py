"""Attest the three EUR effect constructor calls outside the E685 code window."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e691_readers import SPEC, readers_main  # noqa: E402

CALLERS = replace(
    SPEC, name="e691-eur-effect-table-callers",
    windows=((0x11f296, 0x11f31a), (0x11f7bc, 0x11f840), (0x11fbac, 0x11fc30)),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e691_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(CALLERS, __file__)
