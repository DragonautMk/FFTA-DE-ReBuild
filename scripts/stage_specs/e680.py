"""E680: EUR M4A conditional note sources extend audio.physical-tone-banks (e392).

Reference for an extend-mode publish unit: E679's proof unit lists the 29 new
ROM spans; the reader test ran again after a corrected count (`retry`).
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_validation import ROOT, WINE_ROOT, Spec, main  # noqa: E402

SPEC = Spec(
    task="e680", name="e680-conditional-audio", revision=(392, 391), mode="extend",
    previous=ROOT / "stage/e678-validation/staging/target/validation/units/e678-e391-stage-hhqpd9wd/work"
    "/resources/8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632/v1/e391-d390/generation-Ye25Jf",
    previous_manifest_sha="67d722e2566d87dc2b5e71081afd0876e67193a34ad2c565cb18a574a9fc876c",
    resource="audio.physical-tone-banks", filename="physical-tone-banks.bin", sizes=(57131, 57580),
    proof=WINE_ROOT / "target/validation/units/e679-eur-conditional-audio-source-wine-cttdyl0d",
    proof_sha="6bf62e52c8128545968d62604e0db6729a01b6c51a80585f60d23977118ee395",
    test="rom_data::conditional_audio_note_tests::european_conditional_m4a_note_sources_feed_original_and_host_readers",
    test_env=dict(FFTA_CONDITIONAL_AUDIO_PROOF="proof", FFTA_CONDITIONAL_AUDIO_PREVIOUS="previous",
                  FFTA_CONDITIONAL_AUDIO_DATASET="dataset", FFTA_CONDITIONAL_AUDIO_RESULT="result"),
    # The corrected reader counts 3,654 mixed mirror checks (the first run reported 1,827).
    expected=dict(status="PASS", source_bytes=449, view_bytes=928, map_cases=2048, rhythm_cases=256,
                  tone_records=325, mixed_mirror_checks=3654, predecessor_attached=True,
                  invalid_candidates_rejected=2, full_state_and_clock_equal=True),
    positive=["original_read_bytes"],
)

if __name__ == "__main__":
    main(SPEC, __file__)
