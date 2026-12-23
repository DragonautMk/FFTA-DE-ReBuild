"""Publish the EUR single-element effect groups and exercise original readers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e697", name="e697-single-effect-groups", revision=(400, 399),
    previous=ROOT / "stage/e695-validation/staging/target/validation/units/e695-e399-stage-sc76g7zh/work"
    / "resources" / EUR_HASH / "v1/e399-d398/generation-oGtk2g",
    previous_manifest_sha="927203184bfc2a394ee4716735e0b19b43871c2ad6a7145a04f12029997078a9",
    resource="graphics.single-effect-group-sources", filename="single-effect-group-sources.bin",
    format="single-effect-group-sources-v1-bin", dependencies=["graphics.effect-group-sources"],
    proof=WINE_ROOT / "target/validation/units/e696-eur-single-effect-groups-wine-efg2e60d",
    proof_sha="78cd2889599381114de95248b58ef03a60ae1172bd6cd8a275a2baf899005695",
    test="rom_data::single_effect_group_tests::european_single_effect_groups_feed_original_readers",
    test_env=dict(FFTA_SINGLE_GROUP_PROOF="proof", FFTA_SINGLE_GROUP_PREVIOUS="previous",
                  FFTA_SINGLE_GROUP_DATASET="dataset", FFTA_SINGLE_GROUP_RESULT="result"),
    expected=dict(status="PASS", source_bytes=84, producer_cases=10, constructor_cases=10,
                  callback_cases=10, mixed_mirror_boundary_checks=2016, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
