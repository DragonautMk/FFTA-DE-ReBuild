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

The linked review also records conditional area and range checks, including
different iteration bounds for code `64`, which the asset guide describes as
whole-map. Keep the existing numeric values while target acceptance, other
handlers and ordinary-play and Windows behavior remain unverified. For the
mode-5 distinct-pointer callback, the linked review now identifies a position
score based on both groups' unit distances and a preceding map-byte check. The
score itself does not directly read the ability's area fields; surrounding
generation and checks still can. A zero from the map check can also save a
fallback, so it does not by itself describe the final target outcome. The
linked [movement-cost trace](../rom_data_targeting.md#movement-cost-behind-the-fallback)
explains the compared byte under a documented search-state condition.

The [shape-`0x40` generator review](../rom_data_targeting.md#shape-0x40-generators)
adds bounded candidate results for mode 3, including area codes `64` and
`128`. These are static candidate paths, not a basis for changing the asset
schema or asserting the final target set.

## Equipment list capacity

At commit `f19f0980`, `data/items.json` exposes `type` and `place`; the
implementation accepts `one_hand` and `two_hands` as place values and
`shield` as a type. The [EUR targeting analysis](../rom_data_targeting.md#effect-value-and-equipment-list-constraint)
identifies a conditional write past a two-entry local list if at least three
equipped items meet the original helper's checks. In the traced caller, a
fifth matching item can also change the context pointer used immediately
afterward; the linked analysis describes the conditions. Changing item
metadata or equipment records could be relevant, but no particular mod or
ordinary-game configuration has been shown to reach the path.

Before a format freeze, the asset owner can consider documenting the
constraint and designing a cross-resource or runtime warning. Do not reject
item edits solely on this static finding: existing equipment, the original
guards and the actual effect of the overwritten saved registers still need
a representative test. Check both unchanged equipment and edited item
metadata when gameplay validation is resumed. This review changes no schema
and does not establish USA behavior.
