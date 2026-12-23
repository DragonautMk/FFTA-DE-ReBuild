"""Attest the helper called while the conditional group pointer is saved."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e687_readers import SPEC, readers_main  # noqa: E402

PRESERVE = replace(
    SPEC, name="e687-eur-effect-argument-register",
    windows=((0x0e1218, 0x0e1230),),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e687_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(PRESERVE, __file__)
