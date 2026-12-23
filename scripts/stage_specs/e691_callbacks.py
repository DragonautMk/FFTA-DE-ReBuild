"""Attest the scheduled callbacks for the EUR effect table constructors."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e691_readers import SPEC, readers_main  # noqa: E402

CALLBACKS = replace(
    SPEC, name="e691-eur-effect-table-callbacks",
    windows=((0x0dc910, 0x0dce60), (0x0dce60, 0x0dd100)),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e691_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(CALLBACKS, __file__)
