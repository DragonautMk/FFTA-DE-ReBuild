"""Authenticate candidate UI state writers for the adjacent halfword table."""
from e698_readers import SPEC as READER_SPEC
from stage_proof import Readers, readers_main

SPEC = Readers(
    name="e698-eur-halfword-selector-producers",
    stage_unit=READER_SPEC.stage_unit, revision=READER_SPEC.revision,
    manifest_sha=READER_SPEC.manifest_sha, cli=READER_SPEC.cli, cli_sha=READER_SPEC.cli_sha,
    windows=((0x053500, 0x0538b8), (0x056780, 0x056d30), (0x05af60, 0x05b320),
             (0x05c300, 0x05c6e0), (0x06b200, 0x06b8a0)), inputs=READER_SPEC.inputs,
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
