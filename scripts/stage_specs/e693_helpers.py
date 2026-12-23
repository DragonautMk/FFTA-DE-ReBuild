"""Authenticate the link string transfer and comparison helpers."""
from e693_readers import SPEC as READER_SPEC
from stage_proof import Readers, readers_main

SPEC = Readers(
    name="e693-eur-link-string-helpers",
    stage_unit=READER_SPEC.stage_unit, revision=READER_SPEC.revision,
    manifest_sha=READER_SPEC.manifest_sha, cli=READER_SPEC.cli, cli_sha=READER_SPEC.cli_sha,
    windows=((0x003eec, 0x003f70), (0x005058, 0x0050ec),
             (0x147d74, 0x147df0), (0x147e7c, 0x147ed4)), inputs=READER_SPEC.inputs,
)

if __name__ == "__main__":
    readers_main(SPEC, __file__)
