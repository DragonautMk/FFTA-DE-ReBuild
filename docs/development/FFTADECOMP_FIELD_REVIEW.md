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

## Initial learned ability in job records

At commit `a21d5e0a`, `ffta-jobs-1` omits byte `+0x2C` as unsettled. The
[EUR job-field trace](../rom_data_gameplay.md#job-provided-initial-ability-eur)
identifies an initial learned-entry write on one construction path. If the
asset owner chooses to expose it, a nonzero value needs to refer to a valid
row of that job's race list, including after edits to the list; zero retains
the no-write case. The original path does not perform that bounds check. Keep
the existing format until the owner decides the field and tests an edited job,
unchanged export, mod ordering and gameplay. A previous replay attribution also
needs reconciliation as described in the trace.

## Job flags and cross-field effects

At commit `a21d5e0a`, the job asset omits byte `+0x31`, including two bits
whose roles were unsettled. The [EUR flag trace](../rom_data_gameplay.md#job-flags-in-animation-and-targeting-eur)
connects `0x02` to animation offsets and `0x04` to a targeting override on
selected paths. Keep the existing field format and labels until the asset
owner has decided how to represent these cross-field effects and the paths
have been checked in play. The trace does not establish every use of the byte.

## Mission region filter

At commit `a21d5e0a`, `ffta-missions-1` omits the three-bit value spanning
`+0x03` and `+0x04` because its purpose was unsettled. The
[EUR mission trace](../rom_data_gameplay.md#mission-region-filter-eur)
identifies a location-dependent comparison in one mission-list routine. It is
distinct from the existing `territory` field. If the asset owner later
exposes it, the zero case and the interaction with world placement need to be
preserved and verified with edited data in play. The separate flag at `+0x41`
bit 1 remains unexplained. This review changes no schema.

## Scene flags and actor state

At commit `a21d5e0a`, `ffta-scenes-1` omits `+0x07` bit 0 and `+0x08`
bit 2. The [EUR scene trace](../rom_data_gameplay.md#scene-flag-and-unit-marking-eur)
connects the latter to a conditional unit-state write and a later dispatcher
branch. The [byte-07 trace](../rom_data_gameplay.md#scene-byte-and-script-mode-eur)
connects the former to script and battle-mode branches. The code tests the
whole byte for nonzero. The [event 170 exits](../rom_data_gameplay.md#event-170-exits-and-restart-request-eur)
show why a field called `restart` would be misleading. A separate override
can select mode 3, and the script can queue event 162 instead of reaching
the restart check. Both omissions are listed in the [asset guide](../asset_pack.md#not-exported).
Before exposing either field, test edited scenes with both override values
and both exits, then check which actor receives and retains the mark.
The existing schema is unchanged.

## Battle objectives

The [EUR objective checks](../rom_data_gameplay.md#battle-objective-checks-eur)
give `objective` a second role beyond the displayed goal. Preserve the
primary and secondary header choice. When testing `defeat_leader`, compare
the auxiliary script's selected unit with the list callback's actual input
and filter byte. A changed objective banner alone cannot verify the result.
Leave header byte `+0x24` out of the editor pending evidence for nonzero
values in play.

## World-location event command

At commit `a21d5e0a`, the event format exposes opcode `1E` as `command_1e`
with a `value` argument. The [EUR trace](../rom_data_scripts.md#world-location-command-1e-eur)
identifies that argument as a live world-placement slot and documents the
additional counter reset. Keep the existing command and argument tokens for
compatibility. Edited-event and gameplay behavior remain unverified.

## Unit actor-population event command

The event format exposes opcode `37` as `command_37` with a `unit` argument.
The [EUR trace](../rom_data_scripts.md#unit-actor-population-flag-command-37-eur)
identifies a unit flag write and one actor-population gate. Keep the existing
command and argument tokens for compatibility. Immediate visibility, edited
events and gameplay behavior remain unverified.

## Effect-task event commands

The event format exposes opcodes `57` and `58` as `command_57` and
`command_58`. The [EUR trace](../rom_data_scripts.md#effect-task-commands-57-and-58-eur)
connects them to the effect task's creation, readiness and release. Keep both
tokens for compatibility; edited-event behavior and gameplay remain unverified.

## Scene-setup event command

The event format exposes opcode `48` as `command_48` with a `value` argument.
The [EUR trace](../rom_data_scripts.md#scene-setup-command-48-eur) identifies
the common reset, different callback paths and a conditional script wait.
Keep the existing tokens for compatibility; callback effects and edited-event
behavior remain unverified.

## Zero-HP actor cleanup event command

The event format exposes opcode `60` as `command_60`. The
[EUR trace](../rom_data_scripts.md#zero-hp-actor-cleanup-command-60-eur)
identifies its unit filters, effect, flag write and actor cleanup sequence.
Keep the existing token for compatibility; actual event and gameplay behavior
remain unverified.

## Battle event operands

The [EUR command review](../rom_data_scripts.md#battle-event-commands-4e-through-52-eur)
maps `command_4e` through `command_52` without changing the published tokens.
Keep `value` and `on` compatible. In `4F`, zero and nonzero `on` filter actors
differently. In `50`, `value` chooses between mission and clan names. For
edited events, check available unit slots and distinct placement indices
before assuming a second encounter is safe to load. Real edits remain untested.

## Choice result and published branch name

The [EUR branch review](../rom_data_scripts.md#question-results-and-branches-6e-and-71-eur)
shows why the published `if_answer` token cannot be used to infer a dialogue
reply. Keep it bound to opcode `6E`. The zero-choice branch is `command_71`.
Swapping the names would change existing event files.

## Packed background image parameters

The [EUR background image trace](../rom_data_scripts.md#background-images-62-and-63-eur)
connects the four published `command_62` values to six fields. Preserve their
layout. Changing only a fade duration requires keeping the high byte of
`value_2` (image index) or `value_4` (script wait). An index above 24
selects an address outside the known descriptor directory. Check editor
guidance and validation with the asset owner before changing any schema.

## Sprite mode and alpha argument names

The [EUR alpha trace](../rom_data_scripts.md#sprite-mode-and-alpha-commands-0a-and-0b-eur)
shows that `mosaic` interpolates two alpha coefficients. Existing files use
`from` for the first target and `to` for the second. Preserve both fields
and their order. A tool can label the controls “First alpha target” and
“Second alpha target” without changing the saved event.

## Event command coverage

The [EUR command guide](../rom_data_scripts.md#event-command-coverage-and-open-questions)
now describes all 115 entries. Future editor work can use the field
descriptions while preserving the published names. Two conditions matter
for placement edits. [Command 33](../rom_data_scripts.md#choose-a-cell-and-facing-33)
falls back to (0, 0) when every candidate has a matching actor.
[Command 5D](../rom_data_scripts.md#judge-placement-and-entrance-5d-and-5e)
stores the judge's cell independently of the flag that enables it.
Visual identification of particle modes and the held sprite animation,
actor lifetimes and behavior with exhausted slots still need verification.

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
