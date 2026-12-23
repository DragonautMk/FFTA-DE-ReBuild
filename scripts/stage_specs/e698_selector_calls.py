"""Authenticate candidate calls that update the UI selector byte."""
from e698_readers import SPEC as READER_SPEC
from stage_proof import Readers, readers_main

SPEC = Readers(
    name="e698-eur-selector-update-calls",
    stage_unit=READER_SPEC.stage_unit, revision=READER_SPEC.revision,
    manifest_sha=READER_SPEC.manifest_sha, cli=READER_SPEC.cli, cli_sha=READER_SPEC.cli_sha,
    windows=((0x054120, 0x054260), (0x054760, 0x0547c0), (0x05bc70, 0x05bce0),
             (0x05bee0, 0x05bf50), (0x05c050, 0x05c0c0), (0x05d5b0, 0x05d6e0),
             (0x06c370, 0x06c400)), inputs=READER_SPEC.inputs,
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
