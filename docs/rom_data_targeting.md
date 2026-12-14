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
mode-`0` checks are described below; neither path establishes this callback's
complete area behavior.

## Callback for distinct input pointers

For mode 5, when the selector's second and third input pointers differ and the
earlier ability checks pass with bit `0x40` of byte `+0x06` clear, it can
choose `080C27C0`. This callback also dispatches on the unsigned halfword at
context `+0x1B8`:

| State on entry | Observed branch |
|---|---|
| `0` | Calls `080C2044` and branches on the signed low halfword of its result. |
| `1` | Builds a request and calls the candidate generator in modes `0` and `1`. |
| `2` | Enters a separate block at `080C28C8`. |
| `3` | Enters a separate block at `080C2CD4`. |
| Other values | Returns `1` immediately. |

For state `0`, the callback saves the helper's low halfword at context
`+0x208`. Zero returns `0`; a negative value stores state `3` and returns `1`.
For a positive value, it builds a request with the context's ability ID and
calls `080B82A4` in mode `1`. The subsequent membership check at `080BB728`
sets the state to `1` on a match or `2` otherwise; the callback then returns
`1`. The final effects of those states remain unconfirmed.

### Initial candidate filtering in state 0

`080C2044` builds a request using the context's ability ID and the two
coordinate bytes supplied by the caller. It calls `080B82A4` in mode `1` to
populate a candidate buffer. If the returned count is nonpositive, `080C2044`
returns `-1` immediately.

For a positive candidate count, it calls `080C1E8C` for each candidate. When
that helper returns a positive signed value, `080C2044` writes the candidate's
two coordinate bytes and the returned word into an eight-byte output entry.
After further processing, it returns the number of such positive results. The
meaning of `080C1E8C`'s value and the final target outcome are still unknown.
The caller interprets the returned low halfword as signed, as described above.

### Membership check in state 0

Before generating candidates, the callback copies bytes `+0xF6` and `+0xF7`
from the second input's object into the request. These offsets are used as
tile coordinates elsewhere in the [unit layout](rom_data_gameplay.md).
After the generator returns, the callback reads the two request bytes again
and passes them, the generated buffer and the returned count to `080BB728`.
If the request bytes have not changed, it checks the original pair.

The helper scans records of four bytes, comparing only the first two bytes of
each with the supplied pair. In the line-generator path, those bytes contain
the candidate coordinates. A match returns `1`; no match, including a
nonpositive count, returns `0`. It interprets each supplied low byte as signed
but loads the record bytes as unsigned. Consequently an input byte of `128` or
more cannot match a record byte in this helper. The check ignores the other
two bytes and does not by itself establish the final target outcome.

For example, if the ability uses mode 5 with the high bits of
`horizontal_range` clear, the object override is inactive and
`horizontal_area` is `64` at the first mode-`1` generator call, that call
returns zero under the conditions below. `080C2044` therefore returns `-1` and
the callback stores state `3` without reaching the later membership check.

An earlier example combined a positive result from `080C2044` with those same
conditions at the later generator call and reported state `2`. The positive
result cannot arise under those conditions at the first call. A state-`2`
transition remains possible after a positive first result and a later
membership miss, but a change in conditions between the calls has not been
established in play.

In state `1`, the callback places the ability ID in a request and calls
`080B82A4` with mode `0`. It stores the returned low halfword at context
`+0x20C`, calls another helper, then passes the same request pointer to
`080B82A4` with mode `1`. The second output pointer is advanced by four times
the signed halfword read back from `+0x20C` after that intervening call.

For a nonzero mode-5 ability with the high bits of `horizontal_range` clear,
the object override inactive and the relevant request fields unchanged, both
generator calls take the line branch. With `horizontal_range: 2` and
`horizontal_area: 64`, the previously documented bounds give two iterations
for the mode-`0` call and zero for the mode-`1` call. These are bounds inside
one callback state, not the final set of accepted targets.

## Range checks in the mode-0 line generator

The mode-`0` line helper calls `080A372C` for a candidate. For a nonzero
ability with bit `0x80` of `horizontal_range` clear, this reader checks
`self_target` and can reject a candidate at the source coordinates. Another
helper, `08131E30`, can then return a result that makes the reader return `0`
or `1` immediately. The range checks below apply when that helper returns a
value other than `0` or `1`, and the earlier map checks have passed.

The reader obtains `vertical_range` through selector 5 and masks it with
`0x7F`. If the result is nonzero, a terrain-height difference greater than that
result returns `0`. If it is zero, this particular comparison is skipped. For
example, `2` and `0x82` produce the same limit of two in this check.

It also obtains `horizontal_range` through selector 4 and masks it to the low
six bits. For shape class `0x30`, it rejects a candidate when both coordinates
differ from the source. When the masked range is nonzero, it also rejects an
aligned candidate whose distance exceeds it. A masked zero skips this
particular distance comparison. Other shape classes and earlier returns have
their own paths.

The line helper separately obtains an iteration bound from `080BB51C`. When
the ability ID is nonzero, the two high bits of `horizontal_range` are clear,
and the object override is inactive, a nonzero `horizontal_range` is returned
as that bound before the helper consults `horizontal_area`. For example, with
`horizontal_area: 64`, range `2` gives a bound of two iterations; range `0`
reaches a fallback that gives zero. This applies when the line helper is
actually invoked. Each position still has to pass the reader and later checks.

The earlier mode-`1` line path uses `horizontal_area` for its bound and gives
zero iterations for area `64` under its documented conditions. These two
observations describe separate candidate paths and do not determine the
ability's overall target set.

## Candidate-direction dispatch

After the preceding checks pass, callback `080C3648` can call `080B82A4` with
its third argument set to `1` and save the returned halfword at context `+0x20C`.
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

In the `080C3648` callback path, the call to `080B8024` supplies mode `1`. For
each position it examines, this helper calls `080A396C` and includes the
position only when that check returns nonzero. The following observations apply
when the ability ID is nonzero, bit `0x80` of record byte `+0x06` is clear and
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

`dref2-mode0-decode-n9paicgf` decoded the mode-`0` reader and range helper.
`dref2-mode0-static-proof-4xk2d67u` checks the field selectors, early returns,
height and distance branches, and the two area-`64` iteration-bound examples.
Its retained `proof.py` states the exact instruction assertions.

The distinct-input callback was decoded in
`dref2-distinct-callback-decode-7vm3elwy`. Static proof
`dref2-distinct-callback-proof-w9l82820` checks its entry dispatch, selected
state transitions, request and output-pointer flow, and the conditions linking
both generator calls to the prior area-`64` bounds.

`dref2-target-match-decode-q5ubt6rb` decoded the membership helper, and
`dref2-target-match-proof-uoblybhe` checks its loop, caller arguments, state
selection and the conditional zero-count path. Its area-`64` state-`2` result
assumed a positive first helper result and did not establish that the premises
could coexist under unchanged conditions. The proof below supersedes that
inference for the first generator call.

`dref2-initial-search-decode-k1hsydn0` decoded the initial filter, and
`dref2-initial-search-proof-egsafzh_` checks its request, generator result,
positive-result filtering and caller transition. Its synthetic examples model
the decoded branches without executing guest code.

No scene, guest execution, Windows or device test was run for this analysis.
The full callback behavior, final target acceptance and other uses of the two
area fields need further evidence. Keep modes 5–7 as numeric values until their
meanings are independently established.
