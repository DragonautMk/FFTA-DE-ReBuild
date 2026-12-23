"""Attest the selected switch arm and return that preserve the saved registers."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e687_readers import SPEC, readers_main  # noqa: E402

LEAF = replace(
    SPEC, name="e687-eur-effect-argument-register-leaf",
    windows=((0x0cb828, 0x0cb82c), (0x0cb93c, 0x0cb940), (0x0cbace, 0x0cbad6)),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e687_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(LEAF, __file__)
