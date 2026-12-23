"""Attest the initializer selected by the effect reader's bit-7 path."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685_readers import SPEC, readers_main  # noqa: E402

CALLBACK = replace(
    SPEC, name="e685-eur-effect-record-callback",
    windows=((0x0dfff0, 0x0e05e4), (0x145c14, 0x145ce0)),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e685_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(CALLBACK, __file__)
