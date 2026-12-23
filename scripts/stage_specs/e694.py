"""Publish EUR link strings and exercise their original helpers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e694", name="e694-link-strings", revision=(398, 397),
    previous=ROOT / "stage/e692-validation/staging/target/validation/units/e692-e397-stage-7p7l0kod/work"
    / "resources" / EUR_HASH / "v1/e397-d396/generation-2pC6MZ",
    previous_manifest_sha="eea275afca85f4b0236b044872596296d11eb2c229eb76724bb1e5544a911626",
    resource="gameplay.link-string-sources", filename="link-string-sources.bin",
    format="link-string-sources-v1-bin",
    proof=WINE_ROOT / "target/validation/units/e693-eur-link-strings-wine-117ylii3",
    proof_sha="47f86eb8e4f3fd8763e855c1faa1a25623cd981580db69350db3e2be88c3ae61",
    test="rom_data::link_string_tests::european_link_strings_feed_original_readers",
    test_env=dict(FFTA_LINK_PROOF="proof", FFTA_LINK_PREVIOUS="previous",
                  FFTA_LINK_DATASET="dataset", FFTA_LINK_RESULT="result"),
    expected=dict(status="PASS", source_bytes=308, literal_loads=20, length_cases=20,
                  send_cases=20, compare_cases=40, mixed_mirror_boundary_checks=1152,
                  predecessor_attached=True, invalid_candidates_rejected=2,
                  full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
