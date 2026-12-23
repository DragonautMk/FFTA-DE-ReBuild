"""Authenticate the timed-sound callback and remaining literal pools."""
from e699_readers import SPEC as READER_SPEC
from stage_proof import Readers, readers_main

SPEC = Readers(
    name="e699-eur-timed-sound-callback",
    stage_unit=READER_SPEC.stage_unit, revision=READER_SPEC.revision,
    manifest_sha=READER_SPEC.manifest_sha, cli=READER_SPEC.cli, cli_sha=READER_SPEC.cli_sha,
    windows=((0x0e3600, 0x0e3800), (0x0f8bf0, 0x0f8c20),
             (0x10fe20, 0x10fe40), (0x1100b0, 0x1100d0)), inputs=READER_SPEC.inputs,
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
