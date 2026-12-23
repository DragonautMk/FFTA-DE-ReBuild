"""Publish EUR branch-selected timed sounds and test original readers."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import EUR_HASH, ROOT, WINE_ROOT, Spec, main, proof_result  # noqa: E402

SPEC = Spec(
    task="e700", name="e700-branch-timed-sounds", revision=(401, 400),
    previous=ROOT / "stage/e697-validation/staging/target/validation/units/e697-e400-stage-cvy0aa3y/work"
    / "resources" / EUR_HASH / "v1/e400-d399/generation-rpkjIV",
    previous_manifest_sha="3afbae841bd6d96977bac9c1f82a52a7aa34ab7fa332658e9163851e075ce280",
    resource="audio.branch-timed-sound-sources", filename="branch-timed-sound-sources.bin",
    format="branch-timed-sound-sources-v1-bin", dependencies=["audio.m4a-directory"],
    proof=WINE_ROOT / "target/validation/units/e699-eur-timed-sound-sources-wine-1oq95_ko",
    proof_sha="511b16d4f4c357b01b20f9b4fb74f6f2987b387cad0591bca76c93ea09853b52",
    test="rom_data::branch_timed_sound_tests::european_branch_timed_sounds_feed_original_readers",
    test_env=dict(FFTA_BRANCH_SOUND_PROOF="proof", FFTA_BRANCH_SOUND_PREVIOUS="previous",
                  FFTA_BRANCH_SOUND_DATASET="dataset", FFTA_BRANCH_SOUND_RESULT="result"),
    expected=dict(status="PASS", source_bytes=108, producer_cases=16, record_cases=19,
                  mixed_mirror_boundary_checks=1344, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    SPEC.sources = [(s["offset"], s["length"], s["role"]) for s in proof_result(SPEC)["new_ranges"]]
    main(SPEC, __file__)
