"""Attest the nested helper while effect arguments remain in saved registers."""
from dataclasses import replace
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e687_readers import SPEC, readers_main  # noqa: E402

CALLEE = replace(
    SPEC, name="e687-eur-effect-argument-register-callee",
    windows=((0x0cb7fc, 0x0cb880),),
    inputs=[*SPEC.inputs, Path(__file__).with_name("e687_readers.py").resolve()],
)

if __name__ == "__main__":
    readers_main(CALLEE, __file__)
