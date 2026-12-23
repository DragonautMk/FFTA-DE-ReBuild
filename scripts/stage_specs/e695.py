"""Publish the six EUR compact OBJ producer sources and test their readers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e695", name="e695-residual-obj", revision=(399, 398),
    previous=ROOT / "stage/e694-validation/staging/target/validation/units/e694-e398-stage-nqsk2nm5/work"
    / "resources" / EUR_HASH / "v1/e398-d397/generation-mtp33e",
    previous_manifest_sha="06d66841760dfbeac7d8c17c2983695d8d145f630129464c539b894574c4f369",
    resource="graphics.residual-obj-sources", filename="residual-obj-sources.bin",
    format="residual-obj-sources-v1-bin",
    dependencies=["graphics.physical-compact-obj-banks"],
    proof=WINE_ROOT / "target/validation/units/e681-eur-six-obj-source-e398-wine-56x2ujno",
    proof_sha="2a0057b726a152115c24de739795ac2a6b9e1ff34af0e13c721c15dbe7fc54fb",
    test="rom_data::residual_obj_tests::european_residual_obj_sources_feed_original_readers",
    test_env=dict(FFTA_RESIDUAL_OBJ_PROOF="proof", FFTA_RESIDUAL_OBJ_PREVIOUS="previous",
                  FFTA_RESIDUAL_OBJ_DATASET="dataset", FFTA_RESIDUAL_OBJ_RESULT="result"),
    expected=dict(status="PASS", source_bytes=204, producer_cases=10, descriptor_cases=8,
                  mixed_mirror_boundary_checks=672, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
