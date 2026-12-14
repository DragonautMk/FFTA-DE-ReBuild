# Ability targeting fields in the EUR game

The EUR ability records at `08710E04` have 28 bytes each. The editable
`targeting_mode` field comes from byte `+0x08`, `horizontal_area` from
`+0x09` and `vertical_area` from `+0x0A`. These offsets are already used by
the [asset format](asset_pack.md#change-a-job-ability-or-mission).

## Reader and dispatch

The getter at `080D07A4` calculates the 28-byte record address and uses a
selector to choose a field. In the EUR switch table, selector 6 leads to the
byte load at `080D0890`. Selectors 7 and 8 lead to byte loads at `080D0894`
and `080D0898`. They read the three offsets above.

Two EUR routines call selector 6 and branch on the result. The following
observations apply when the ability ID is nonzero and bit `0x80` of record
byte `+0x06` is clear. Other paths handle those exceptions.

| Targeting mode | Routine at `080B7B6C` | Routine at `080B7C74` |
|---|---|---|
| 2 | Returns `4` | Returns `4` |
| 3 | Returns a value derived from its earlier flags | Returns `0x44` |
| 4 | ORs `0x20` into its earlier flags | Returns `0x23` |
| 5 | ORs `0x30` into its earlier flags | Returns `0x32` |
| 6 | ORs `0x30` into its earlier flags | Returns `0x32` |
| 7 | ORs `0x10` into its earlier flags | Returns `0x13` |

Values outside 2–7 take the default path in these routines. The meaning of the
returned bits and their effects on the displayed target or reachable tiles
have not yet been established by this check.

## Separate battle selector

The EUR routine at `080C3A68` also calls the getter with selector 6. The
following paths apply after its earlier checks for a nonzero ability ID, the
special ID `0x109` and bit `0x80` of byte `+0x06` allow the mode dispatch.

- Mode 4, 6 or 7 selects the function at `080C3648`.
- Mode 5 tests bit `0x40` of byte `+0x06`. If set, it selects `080C3648`.
- If that bit is clear, mode 5 compares the routine's second and third
  arguments. Equal arguments select `080C2360`; unequal arguments select
  `080C27C0`.

The three function pointers are stored with the Thumb bit set. The addresses
above identify the aligned entry points. Modes 5 and 6 share handlers in the
first two routines and can select different functions in this one. This
observation alone does not define the valid targets for either mode.

## Callback checks for the same target

The selector stores its second and third input pointers at context offsets
`+0x00` and `+0x04`, and the ability ID at `+0x08`. When the selected callback
at `080C3648` starts, it first reads a halfword at context `+0x1B8`. A nonzero
value returns `1` before the checks described below. The meaning of that state
and return value has not been established.

When that halfword is zero, the callback calls `080C1834` with the context. If
the ability ID is zero or its `self_target` flag is clear, and the two stored
input pointers are equal, this helper returns `0` and the callback exits with
`0` before generating candidates. For a nonzero ability with `self_target`
set, it passes this particular equality check and continues to other checks.

The callback next calls `080C813C` with the objects obtained by dereferencing
the two stored input pointers. This helper also rejects equal object pointers
when the ability ID is zero or `self_target` is clear. Its other checks can
reject the call as well. In the EUR ability getter, selector 11 tests bit 0 of
the word at record `+0x10`, which the existing asset format names
`self_target`. These observations apply to this callback path; they do not
establish every rule for selecting the acting unit in the game.

## Callback for equal input pointers

For mode 5, when the selector's second and third input pointers are equal and
the earlier ability checks pass with bit `0x40` of byte `+0x06` clear, the
selector can choose `080C2360`. Its first argument is the same context. This
callback dispatches on the unsigned halfword at context `+0x1B8`:

| State on entry | Observed branch |
|---|---|
| `0` or `1` | Calls the same `080C1834` guard described above. A zero result returns `0` before the following scan. |
| `2` | Enters a separate block with additional checks; it can call the candidate generator. |
| `3` | Enters a separate block at `080C2646`. |
| Other values | Returns `1` immediately. |

With equal context pointers and `self_target` clear, the guard rejects states
`0` and `1`. With that flag set, the guard can continue to other checks. For
states `2` and `3`, the initial dispatch enters their blocks without calling
this guard first; this alone does not establish whether the target succeeds.

After the guard passes, the callback can scan entries and re-read the state.
At that later update, a value of `1` is changed to `2`; any other value is
changed to `1`. The callback then returns `1`. The state names and the effects
of the intervening helpers remain unconfirmed.

In the state-`2` block, when its preceding conditions pass, the callback
copies the ability ID into a request and calls `080B82A4` with mode `0`. With
the object override inactive, that generator uses `080B7B6C`. If it selects
the line helper `080B8024`, mode `0` makes the helper call `080A372C` for a
candidate. The mode-`1` path described below calls `080A396C` instead. The
area-code observations for that mode-`1` path do not establish this callback's
complete area behavior.

## Candidate-direction dispatch

After the preceding checks pass, the callback can call `080B82A4` with its
third argument set to `1` and save the returned halfword at context `+0x20C`.
For a nonzero ability ID, with bit `0x80` of record byte `+0x06` clear and
the override at `080B82CA`–`080B82D6` inactive, this helper uses the
`080B7C74` result from the table above. That override applies when the
request's first pointer is non-null and selector 40 on it returns bit `0x04`.
The helper masks the `080B7C74` result with `0x70` and follows these paths for
each invocation:

| Targeting mode | Masked result | Calls to `080B8024` |
|---|---|---|
| 5 or 6 | `0x30` | One, using the supplied direction |
| 7 | `0x10` | Two, using table-adjusted directions |

The callback can itself iterate over directions, and later code can apply
other filters. These call counts therefore do not establish the final set or
shape of accepted targets. In particular, a set `self_target` flag passes
the equality checks above but does not guarantee a successful target.

## Area checks in the line generator

In the callback path above, the call to `080B8024` supplies mode `1`. For each
position it examines, this helper calls `080A396C` and includes the position
only when that check returns nonzero. The following observations apply when
the ability ID is nonzero, bit `0x80` of record byte `+0x06` is clear and
the object override described above is inactive. They cover this candidate
path, not every use of the area fields in the game.

The check reads `vertical_area` through selector 8. When the value is nonzero,
it compares the absolute difference between the source and candidate terrain
heights with that value. A difference greater than the value returns `0`.
For example, `vertical_area: 2` permits a difference of two through this
check and rejects a difference of three. A value of zero skips this particular
height comparison. The height helper is documented in
[live terrain state](rom_data_maps.md#live-terrain-and-display-state).

For modes 5, 6 and 7, the check also reads `horizontal_area` through selector
7 and masks it to its low six bits. It rejects a candidate if both its x and y
coordinates differ from the source. When the masked value is nonzero, it also
rejects an aligned candidate whose distance exceeds that value. A masked zero
skips this distance comparison. Earlier map checks still apply.

The line generator obtains a separate iteration bound from `080BB51C`. It uses
16 when bit `0x80` is set in `horizontal_area`, and otherwise uses the low six
bits:

| `horizontal_area` | Maximum iterations per generator call |
|---|---|
| `0` or `64` | `0` |
| `2` | `2` |
| `128` | `16` |

These are iterations, not a guarantee of accepted positions. In particular,
code `64` contributes no positions through this generator under the stated
conditions. The [asset guide](asset_pack.md#change-a-job-ability-or-mission)
describes `64` as whole-map; other handlers and ordinary play still need to be
checked before generalizing either observation. For code `128`, the candidate
check masks the distance value to zero, while the separate generator bound is
16. The overall ability and the remaining callbacks can apply other rules.

## Evidence and limits

The second USA reference led to the getter and these consumers. The prior
reference had already mapped the getter's entry. A bounded comparison located
five of seven selected USA entries uniquely and left two with one caller vote
each. The two EUR routines above were decoded and checked directly, so their
documented behavior does not rely on treating the one-vote USA mappings as
accepted. The mapping report is in
`dref2-targeting-map-70wxs134`; the two-function dependency report is in
`dref2-targeting-dependencies-nmtz_91f`.

The [ARM/Thumb decoder](../crates/armv4t/src/lib.rs) produced the instruction
windows in `dref2-targeting-decode-9qht1rb7` and
`dref2-targeting-cases-kf6o1h9z`. The read-only static proof in
`dref2-targeting-static-proof-z7eqlcxa` checks the EUR ROM identity, getter
field table, mode tables, exception branches and selected function pointers.
Its retained `proof.py` states the exact assertions. The USA and EUR images
and all source inputs were protected by the validation runner.

The callback and directly related EUR helpers were decoded in
`dref2-callback-disasm-s4x_h11s`,
`dref2-callback-helpers-decode-haj6e0um` and
`dref2-callback-direction-decode-fgusnwxs`. The static proofs in
`dref2-callback-static-proof-cgyr5t2s` and
`dref2-callback-direction-proof-hwyi7t78` assert the documented guards and
candidate dispatch. Helper entry candidates were first located by the bounded
comparison in `dref2-callback-helpers-map-69aalpqm`; the claims above are based
on the decoded EUR instructions and the existing asset field definition.

`dref2-area-decode-z273y_85`, `dref2-area-line-decode-q9dfkcp2` and
`dref2-area-extent-decode-r841cg9z` decoded the area reader and its callers.
`dref2-area-static-proof-m90e975o` checks the mode and ability arguments,
field selectors, conditions, height and distance branches, and iteration
bounds. Its retained `proof.py` states the exact instruction assertions.

The equal-input callback was decoded in
`dref2-self-callback-decode-pqozr45l`. Static proof
`dref2-self-callback-proof-24kr7qp1` checks its entry dispatch, shared guard,
state update and conditional mode-`0` call against the decoded EUR windows.
The earlier selector and guard proofs establish the pointer and field context.

No scene, guest execution, Windows or device test was run for this analysis.
The full callback behavior, final target acceptance and other uses of the two
area fields need further evidence. Keep modes 5–7 as numeric values until their
meanings are independently established.
