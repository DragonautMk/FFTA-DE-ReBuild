"""Extend the EUR typed palette catalog with E689's branch-selected programs."""
import hashlib
import json
from pathlib import Path
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import stage_validation as stage  # noqa: E402

SPEC = stage.Spec(
    task="e690", name="e690-branch-palettes", revision=(396, 395),
    previous=stage.ROOT / "stage/e688-validation/staging/target/validation/units/e688-e395-stage-066i_yw8/work"
    / "resources" / stage.EUR_HASH / "v1/e395-d394/generation-gGF36b",
    previous_manifest_sha="287131d8a778279c9ac2570859539ce273d7cc6c08d2158144e4ba3ce9867042",
    resource="graphics.palette-programs", filename="palette-programs.json", format="palette-programs-v1-json",
    proof=stage.WINE_ROOT / "target/validation/units/e689-eur-palette-branches-wine-0k0cva12",
    proof_sha="04eea89214c471233c778dfa8cd9015cea22e666596e0da226daf3124ae63acd",
    test="rom_data::branch_palette_tests::european_branch_palettes_feed_original_readers",
    test_env=dict(FFTA_BRANCH_PALETTE_PROOF="proof", FFTA_BRANCH_PALETTE_PREVIOUS="previous",
                  FFTA_BRANCH_PALETTE_DATASET="dataset", FFTA_BRANCH_PALETTE_RESULT="result"),
    expected=dict(status="PASS", added_bytes=1136, programs=13, commands=67, branch_paths=14, queued_colors=7,
                  mixed_mirror_boundary_checks=2592, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["source_read_bytes", "color_cases"],
)


def sources(spec, dataset, proof=None):
    """Compare the typed catalog and every source byte with its predecessor."""
    old = tomllib.loads((spec.previous / "manifest.toml").read_text())
    new = tomllib.loads((dataset / "manifest.toml").read_text())
    stage.require(proof is not None and old["coverage"] == new["coverage"])
    stage.require((old["extractor_revision"], old["decoder_revision"]) == spec.previous_revision)
    stage.require((new["extractor_revision"], new["decoder_revision"]) == spec.revision)
    stage.require(old["profile"] == new["profile"] == spec.profile and new["source_rom_sha256"] == spec.rom_hash)
    stage.require(len(old["resources"]) == len(new["resources"]))
    before = after = None
    for a, b in zip(old["resources"], new["resources"], strict=True):
        stage.require(a["id"] == b["id"])
        if a["id"] == spec.resource:
            before, after = a, b
        else:
            stage.require(a == b and stage.checksum(spec.previous / a["path"])
                          == stage.checksum(dataset / b["path"]) == b["sha256"], a["id"])
    stage.require(before is not None and after["path"] == spec.filename)
    strip = lambda row: {k: v for k, v in row.items() if k not in ("sources", "sha256")}
    stage.require(strip(before) == strip(after))
    stage.require(stage.checksum(spec.previous / spec.filename) == before["sha256"])
    stage.require(stage.checksum(dataset / spec.filename) == after["sha256"])
    a = json.loads((spec.previous / spec.filename).read_text())
    b = json.loads((dataset / spec.filename).read_text())
    stage.require(len(a["programs"]) == 230 and len(b["programs"]) == 243)
    stage.require(len(a["producers"]) == 25 and len(b["producers"]) == 39)
    stage.require(b["programs"][:230] == a["programs"] and b["producers"][:25] == a["producers"])
    stage.require([p["source_offset"] for p in b["programs"][230:]] == proof["roots"])
    stage.require([p["source_offset"] for p in b["producers"][25:]] == [w["pool"] for w in proof["witnesses"]])
    rom = spec.rom.read_bytes()

    def covered(spans):
        result = set()
        for s in spans:
            offset, length = s["offset"], s["length"]
            stage.require(s["sha256"] == hashlib.sha256(rom[offset:offset + length]).hexdigest())
            positions = set(range(offset, offset + length))
            stage.require(not result.intersection(positions), "overlapping palette source spans")
            result.update(positions)
        return result

    old_bytes, new_bytes, added = covered(before["sources"]), covered(after["sources"]), covered(proof["new_ranges"])
    stage.require(not old_bytes.intersection(added) and new_bytes == old_bytes | added and len(added) == 1136)
    return after["sha256"], len(old["resources"]) - 1, len(new["resources"]) + 1


stage.check_sources = sources
if __name__ == "__main__":
    stage.main(SPEC, __file__)
