"""Publish EUR effect groups and verify the original element readers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e688", name="e688-effect-groups", revision=(395, 394),
    previous=ROOT / "stage/e686-validation/staging/target/validation/units/e686-e394-stage-q9g55uyc/work"
    / "resources" / EUR_HASH / "v1/e394-d393/generation-zMIV8q",
    previous_manifest_sha="bb4c46a1644c71f9aa124d6958e09e03013af5ed52f0bdfc3c7c5cf7fa21edf4",
    resource="graphics.effect-group-sources", filename="effect-group-sources.bin",
    format="effect-group-sources-v1-bin",
    proof=WINE_ROOT / "target/validation/units/e687-eur-effect-groups-wine-nxkcrob0",
    proof_sha="fa315c0827e244fd6d8f5cacfd934b8328128305d6551677b76f0e666640622f",
    test="rom_data::effect_group_tests::european_effect_groups_feed_original_readers",
    test_env=dict(FFTA_GROUP_PROOF="proof", FFTA_GROUP_PREVIOUS="previous",
                  FFTA_GROUP_DATASET="dataset", FFTA_GROUP_RESULT="result"),
    expected=dict(status="PASS", source_bytes=912, elements=126, literal_loads=92,
                  selector_cases=8, conditional_cases=4, mixed_mirror_boundary_checks=21696,
                  predecessor_attached=True, invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
