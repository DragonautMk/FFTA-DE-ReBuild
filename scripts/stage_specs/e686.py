"""Publish EUR effect parameter records and verify the original readers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e686", name="e686-effect-parameters", revision=(394, 393),
    previous=ROOT / "stage/e684-validation/staging/target/validation/units/e684-e393-stage-uvfgf7xc/work"
    / "resources" / EUR_HASH / "v1/e393-d392/generation-W25qWn",
    previous_manifest_sha="cba76b87466e699ab9053e0cab725ef4f2add689ca713e3d3168c5b9e3262441",
    resource="graphics.effect-parameter-sources", filename="effect-parameter-sources.bin",
    format="effect-parameter-sources-v1-bin",
    proof=WINE_ROOT / "target/validation/units/e685-eur-effect-parameters-wine-nuf1f9h3",
    proof_sha="df53ae11bfd40303105ed5db9a540a31c19c82ede2082ecb6d190898839e29ad",
    test="rom_data::effect_parameter_tests::european_effect_parameters_feed_original_readers",
    test_env=dict(FFTA_EFFECT_PROOF="proof", FFTA_EFFECT_PREVIOUS="previous",
                  FFTA_EFFECT_DATASET="dataset", FFTA_EFFECT_RESULT="result"),
    expected=dict(status="PASS", source_bytes=5156, parameter_copies=232, literal_loads=184,
                  mixed_mirror_boundary_checks=38496, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
