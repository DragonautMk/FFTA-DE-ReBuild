"""Publish EUR effect records and scanline runs with their original readers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e692", name="e692-effect-tables", revision=(397, 396),
    previous=ROOT / "stage/e690-validation/staging/target/validation/units/e690-e396-stage-k2yi2htr/work"
    / "resources" / EUR_HASH / "v1/e396-d395/generation-pmeX3S",
    previous_manifest_sha="0acff295d7ab9faf432f533830a6cd9c9210d91f6fd44adb81161725b82d961b",
    resource="graphics.effect-table-sources", filename="effect-table-sources.bin",
    format="effect-table-sources-v1-bin",
    proof=WINE_ROOT / "target/validation/units/e691-eur-effect-tables-wine-_o2rijqo",
    proof_sha="5572284f7e32794d94887491742e61552862c57a4e56538b012512731a10a04c",
    test="rom_data::effect_table_tests::european_effect_tables_feed_original_readers",
    test_env=dict(FFTA_TABLE_PROOF="proof", FFTA_TABLE_PREVIOUS="previous",
                  FFTA_TABLE_DATASET="dataset", FFTA_TABLE_RESULT="result"),
    expected=dict(status="PASS", source_bytes=350, record_cases=11, records_copied=18,
                  scanline_cases=6, scanlines_expanded=960, literal_loads=19,
                  mixed_mirror_boundary_checks=3264, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
