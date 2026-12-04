"""E679 reader attestation: EUR M4A keymap and rhythm note readers against e391.

Reference for a proof unit: the reader windows are disassembled under Wine and
every halfword is checked against the ROM (scripts/stage_proof.py).
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import Readers, readers_main  # noqa: E402
from stage_validation import ROOT  # noqa: E402

E678 = ROOT / "stage/e678-validation"
SPEC = Readers(
    name="e679-eur-m4a-note-readers",
    stage_unit=E678 / "staging/target/validation/units/e678-e391-stage-hhqpd9wd",
    revision="e391-d390", manifest_sha="67d722e2566d87dc2b5e71081afd0876e67193a34ad2c565cb18a574a9fc876c",
    cli=E678 / "build/target/validation/units/e678-remaining-compact-obj-windows-build-qh0ygfo2/work/bin/recomp.exe",
    cli_sha="5f83c7b7d2bf9fbf7f9544c04ebc9844857e47349749142b5d66da6a1e4b18c3",
    windows=((0x1483d0, 0x148420), (0x1485a0, 0x1485f0), (0x1487cc, 0x1488b0)),
    inputs=[ROOT / "stage/e653-validation/candidates.json"],
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
