"""Attest the scheduled callback that receives the effect argument."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e687_readers import SPEC, readers_main  # noqa: E402

CALLBACK = replace(
    SPEC, name="e687-eur-effect-argument-callback",
    windows=((0x0e1728, 0x0e1a78),),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e687_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(CALLBACK, __file__)
