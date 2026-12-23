"""Authenticate direct callers of the selector refresh helper."""
from e698_readers import SPEC as READER_SPEC
from stage_proof import Readers, readers_main

SPEC = Readers(
    name="e698-eur-selector-refresh-callers",
    stage_unit=READER_SPEC.stage_unit, revision=READER_SPEC.revision,
    manifest_sha=READER_SPEC.manifest_sha, cli=READER_SPEC.cli, cli_sha=READER_SPEC.cli_sha,
    windows=((0x053fc0, 0x054020), (0x054180, 0x0541c0), (0x054250, 0x054290)),
    inputs=READER_SPEC.inputs,
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
