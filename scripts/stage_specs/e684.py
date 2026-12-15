"""Publish the EUR M4A track tails as a separate packed resource (e393)."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e684", name="e684-m4a-track-tails", revision=(393, 392),
    previous=ROOT / "stage/e680-validation/staging/target/validation/units/e680-e392-stage-n4xhmas8/work"
    / "resources" / EUR_HASH / "v1/e392-d391/generation-ij9KPa",
    previous_manifest_sha="0de4fedad3c306f8ed0a484820101e2f2d921c59b060e4e39d47ad5bd40b7161",
    resource="audio.m4a-track-tails", filename="audio-track-tails.bin", format="audio-track-tails-v1-bin",
    dependencies=["audio.m4a-directory", "audio.m4a-sequences"],
    proof=WINE_ROOT / "target/validation/units/e683-eur-m4a-track-tails-wine-yu5pnrs4",
    proof_sha="5bce8db700659597012b0cbb9c6034adb4584db18787c2d84e2fc3f54ccb742c",
    test="rom_data::audio_track_tail_tests::european_m4a_track_tails_feed_original_and_host_readers",
    test_env=dict(FFTA_TAIL_PROOF="proof", FFTA_TAIL_PREVIOUS="previous",
                  FFTA_TAIL_DATASET="dataset", FFTA_TAIL_RESULT="result"),
    expected=dict(status="PASS", jumps=401, source_bytes=46942, original_read_bytes=46948,
                  host_bytes=46942, mixed_mirror_checks=50526, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
