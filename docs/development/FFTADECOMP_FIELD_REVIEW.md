# Asset field review from decompilation references

This note gives the asset-pipeline owner findings and compatibility questions.
It does not change the asset schema or its implementation.

## Ability announcement

At commit `050c5f90`, ability record byte `+0x18` was exported as
`ai_condition`. The independently established EUR reader
`080AAF2C` uses that byte to choose a possible
[post-action announcement](../rom_data_gameplay.md#the-list-is-the-post-action-banner-queue).
The game checks the outcome before displaying a message. The EUR dispatch has
53 cases and the USA dispatch has 19.

The asset changes at commit `bf58ade7` rename that key to `announcement`
under the same `ffta-abilities-1` schema and correct its description. Its field lookup in
[`record_assets.rs`](../../crates/gba-core/src/rom_data/record_assets.rs)
requires a matching field name and rejects unknown keys. No compatibility alias
for `ai_condition` was found in the inspected ability schema and build path.
An older mod using that key is therefore expected to be rejected, although
this has not been exercised by a test.

Before freezing the ability schema, the asset owner can consider accepting
`ai_condition` as a legacy input alias while exporting `announcement`.
A synthetic regression should load an old-key edit, verify the same byte as the
new key, and define the result when both keys appear. The existing frozen
fixture was updated to the new key and no longer covers the old input. No
gameplay or Windows validation is claimed here.

## Targeting and area

`targeting_mode` still exposes codes 5–7 without established names. The
[EUR reader review](../rom_data_targeting.md) found that 5 and 6 share the
same branch in two routines, while another routine can select a different
callback for mode 5. Mode 7 takes a separate branch in the first two routines.
The linked review also covers parts of the selected callbacks and their
candidate generation. These observations describe static code paths. The
resulting target shapes remain unknown.

The linked review also records conditional area checks and an iteration-bound
case for code `64`, which the asset guide describes as whole-map. Its scope is
one callback path; keep the existing numeric values while target acceptance,
other handlers and ordinary-play and Windows behavior remain unverified.
