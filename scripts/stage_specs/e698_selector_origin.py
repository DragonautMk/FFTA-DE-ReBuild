"""Authenticate the setup of a UI selector setter argument."""
from e698_readers import SPEC as READER_SPEC
from stage_proof import Readers, readers_main

SPEC = Readers(
    name="e698-eur-selector-update-origin",
    stage_unit=READER_SPEC.stage_unit, revision=READER_SPEC.revision,
    manifest_sha=READER_SPEC.manifest_sha, cli=READER_SPEC.cli, cli_sha=READER_SPEC.cli_sha,
    windows=((0x054680, 0x0547c0),), inputs=READER_SPEC.inputs,
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
