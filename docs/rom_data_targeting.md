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
caller interprets the returned low halfword as signed, as described above.
`080C1E8C`'s bounded counting behavior is described next; the final target
outcome remains unconfirmed.

### Per-candidate evaluation in state 0

For each candidate, `080C1E8C` builds another request with that candidate's
coordinate bytes and the context's ability ID. It calls `080B82A4` in mode
`1` again, writing the resulting four-byte records after the initial candidate
array. It then scans those generated positions against two arrays referenced
at context `+0x0C` and `+0x10`. These arrays have the group layout described
in the [gameplay analysis](rom_data_gameplay.md#where-priority-100-comes-from):
a count at array `+0x2908`, groups of `0x328` bytes and ability records at
group `+4` with stride `0x14` and count at group `+0x324`.

For each position and each array, the helper selects the first group whose
object's bytes `+0xF6` and `+0xF7` match the generated coordinate bytes. If
there is no match, or the group's first pointer equals the context's first
pointer, it skips that position in that array. It searches the selected group
for the first ability record whose ID equals the context's ability ID. For a
matched record, a signed halfword at record `+0x0C` of zero also skips it.

For a matched, nonzero record, the following checks either return `-1`
immediately or add one to the count:

1. Bit `0` of context byte `+0x218` returns `-1`. Bit `1` also returns `-1`
   when bit `1` of record byte `+0x11` is set.
2. Otherwise, `080C1764` is called with the first pointer from the context,
   the first pointer from the group, the ability ID and the halfword at
   context `+0x1A`. Its signed low halfword is
   converted to an absolute value. A negative record halfword makes this value
   negative and multiplies its magnitude by 100. A nonzero context byte `+0x28`
   reverses its sign, as does processing the second array.
3. A negative result returns `-1`; a result of zero or more increments the
   count. Thus an `080C1764` result of zero can still increment it.

If no check returns early, the helper returns the count, which `080C2044`
stores with the candidate only when it is positive. For example, if the
initial generator returns a positive count but the secondary generator returns
zero for every initial candidate, each evaluation returns zero, `080C2044`
returns zero, and the callback returns zero. This differs from a zero result
from the *initial* generator, which makes `080C2044` return `-1`.

The record search has an unresolved edge: if no ability record matches, the
code sets its record pointer to zero and reads a signed halfword from address
`0x0000000C`. The local consequences of that read in this project's BIOS
model are described below. An actual value at this point in play is not known;
the conclusions above for record fields require a matching record. The inner
calculations, full callback and actual target outcomes also remain unverified.
These observations assume valid pointers and completed calls; the local-buffer
constraint below has not been validated in gameplay.

#### Missing ability record and BIOS-protected reads

When the search reaches `080C1F88` without a match, it clears the record
pointer. The signed halfword at `0x0000000C` controls the next branch.
Zero skips this record. A nonzero value reaches the flag checks, which may
also read byte `0x00000011`. After a successful call to `080C1764`,
the code reads the halfword at `0x0000000C` again. A negative value on
this second read changes the absolute effect value to `-100 × abs(value)`
before the two later sign reversals. A nonnegative value leaves it nonnegative.

The current project's `MemMap` returns the appropriate byte lanes of
`bios_open` for these reads while execution is outside the BIOS. The
four values assigned by its HLE initialization and interrupt/SWI paths
give the following examples.

| HLE point | `bios_open` | Signed halfword at `0x0C` | Byte at `0x11` |
|---|---:|---:|---:|
| Startup | `E129F000` | −4096 | `F0` |
| After SWI | `E3A02004` | 8196 | `20` |
| During IRQ | `E25EF004` | −4092 | `F0` |
| After IRQ | `E55EC002` | −16382 | `C0` |

These are implementation states, not observations of this battle path.
In particular, the two reads can see different values if the latch changes
across the intervening call. With a real BIOS loaded, the project derives
the protected value from BIOS fetches instead of this HLE sequence.

Local unit `dref2-null-bios-transition-_qtkhz1v` exercised 544 synthetic
instruction-model cases, including all pairs of those four HLE values on the
two reads. The bus lanes and effect-helper return were supplied by the
model. No missing-record occurrence, real BIOS value or hardware result was
observed, and a zero or different protected value remains possible.

### Effect value and equipment-list constraint

`080C1764` first calls `080C813C` with the dereferenced context and group
pointers and the ability ID. If the returned low byte is zero, it returns
zero immediately. Under the matched-record and flag preconditions above, that
zero remains nonnegative through the caller's sign changes and increments
its count. Other entries can still make the evaluation return `-1`.

Otherwise, the helper obtains a base value from `08131D44`. That routine
selects `08130524` for ability ID zero or `08131820` for a nonzero ID. If its
initial result is nonzero and the target check `080D14B8` returns a nonzero
low byte, it substitutes `100`. The base value used by `080C1764` is its low
halfword; these branches do not establish its complete gameplay meaning.

The helper also obtains a list through `08132D60` → `081321E4` → `0813217C`.
The last routine scans the five equipment selectors 29–33, corresponding to
the unit halfwords `+0x2A` through `+0x32`. It appends each nonzero item ID
whose item property 6 is `1` or `2` and whose property 3 is not `20`. In the
current asset schema these properties correspond to `place` values
`one_hand`/`two_hands` and `type` value `shield`, respectively. An earlier
`080D13B0` check skips this enumeration when its low byte is nonzero.

When the list is empty, `080C1764` evaluates one zero entry instead. Ability
ID zero also limits the subsequent loop to one entry, after the list has been
built. For each selected entry the helper calls `08133E88` and accumulates the
result modulo 16 bits. If the resulting signed subtotal is negative, it
negates the base modulo 16 bits before adding it; otherwise it adds the base
unchanged. The final result is again the signed low halfword. Neither the
inner helper's meaning nor the possible values in ordinary play are established.
For invented inputs, a subtotal wrapping from `32767 + 1` to `-32768` and a
base of `5` produce `32763` after the final 16-bit addition; this illustrates
why a sign inferred before wrapping is not enough.

**Conditional stack risk.** The list builder can append up to five halfwords,
without a capacity argument. This caller reserves only two halfwords at
`sp+8..sp+11`. If `080C813C` passes, `080D13B0` allows enumeration and at
least three of the five equipment entries satisfy the item checks, the third
append writes at `sp+12`, overlapping the saved low half of `r8`. A fourth
can overlap its high half and a fifth the saved low half of `r9`. This is a
static consequence of the decoded path, not evidence that an unmodified game
or a particular mod reaches it. The asset-owner question and pending checks
are recorded in the [field review](development/FFTADECOMP_FIELD_REVIEW.md#equipment-list-capacity).

In the examined `080C1E8C` caller, the distinction between those writes
matters. With three or four matching entries, the saved `r8` is overwritten,
but the decoded paths after `080C1764` returns do not directly read that
restored value before assigning `r8` again or restoring the caller's own
saved register. This observation covers these explicit instructions only; it
does not establish that the overall calculation or other callers are safe.

With five matching entries, the fifth ID also replaces the low halfword of
the saved `r9`. Assuming no further writes to that saved slot, the caller
receives `(original_context & 0xFFFF0000) | fifth_item_id` in `r9`. It next
reads the byte at that address plus `0x28`. The address is unchanged if the
fifth ID equals the original low halfword; otherwise the different address
can still yield the same byte or alias the same memory. If the original and
substituted bytes differ in whether they are zero, and the intermediate
magnitude is nonzero, this entry's subsequent branch changes between
incrementing the count and returning `-1`. Actual addresses, reachability,
memory contents and final gameplay effects have not been observed.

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
`+0x20C`, calls the ordering helper described below, then passes the same
request pointer to `080B82A4` with mode `1`. The second output pointer is
advanced by four times the signed halfword read back from `+0x20C` after that
intervening call.

For a nonzero mode-5 ability with the high bits of `horizontal_range` clear,
the object override inactive and the relevant request fields unchanged, both
generator calls take the line branch. With `horizontal_range: 2` and
`horizontal_area: 64`, the previously documented bounds give two iterations
for the mode-`0` call and zero for the mode-`1` call. These are bounds inside
one callback state, not the final set of accepted targets.

### Ordering of mode-0 positions

In that state-`1` path, EUR `080C12C8` rearranges the mode-`0` generator's
four-byte position records before the mode-`1` generator appends its output.
It uses the request's bytes `+6` and `+7` as a reference pair and orders the
first records by this key, from largest to smallest:

```text
abs(record_x - reference_x) - abs(record_y - reference_y)
```

The record coordinates are read as unsigned bytes, while the reference
coordinates are interpreted as signed low bytes. For example, relative to
`(0, 0)`, `(2, 0)` has key `2` and `(0, 2)` has key `-2`, even though both
have the same Manhattan distance. Each swap moves all four bytes of a record;
the other two bytes do not participate in this comparison. With the signed
halfword count supplied by this caller, counts of one or less perform no swaps.

The comparison only swaps when a later key is strictly greater. That does not
make the overall ordering stable: if records `A` and `B` have equal keys and a
later record `C` has a higher key, `[A, B, C]` becomes `[C, B, A]`. This
ordering applies to the mode-`0` records before the separate mode-`1` append;
it is not a rule for all generated positions or proof of a final target.

<a id="position-score-in-states-2-and-3"></a>

### Position score in states 1 and 3

The EUR helper `080C1C50` scores a pair of candidate coordinates against the
same two group arrays at context `+0x0C` and `+0x10`. It skips any group entry
whose first pointer equals the context's first pointer. For every other entry,
it reads the unit coordinates at `+0xF6` and `+0xF7` and calculates:

```text
contribution = 32 - (abs(unit_x - candidate_x) + abs(unit_y - candidate_y))
```

When context byte `+0x28` is zero, the helper subtracts contributions from the
first array and adds those from the second. When it is nonzero, those signs
are reversed. It sums the signed contributions and returns the total. A
contribution at distance 32 is zero and one beyond 32 is negative; there is no
clamp in this helper. Candidate arguments use their signed low bytes, whereas
the unit coordinates are loaded as unsigned bytes. For example, candidate
byte `0x80` is `-128` in this calculation, while a unit byte `0x80` is `128`.
The helper does not directly read the ability's area fields; generation and
other checks around it can still depend on those fields.

In state `1`, one path computes this score for a generated position and
continues past the score comparison only if it is strictly greater than the
word at context `+0x1C`; further checks still apply. In state `3`, if the
preceding checks permit the scan, the callback visits coordinates `0..15`
for each axis, with `x` varying first. It calls `080C190C` before scoring and
skips a position when that helper returns zero. The best score starts at the
lowest signed 32-bit value. A strictly higher score replaces it and stores the
candidate coordinates at context `+0x1AC` and `+0x1AD`; an equal score leaves
the earlier candidate in place. For example, with both groups empty all scores
are zero, so the first position allowed by `080C190C` wins this comparison.

These are static properties of one callback path, not proof of final target
acceptance or gameplay. The scoring model assumes valid pointers and group
counts no greater than 127; the signed entry index wraps beyond that boundary.
Other callback behavior remains open.

### Map check before position scoring

`080C190C` reads a 16×16 byte map through context `+0x214`. Its candidate
coordinates are signed low bytes. A coordinate outside `0..15`, or a map byte
with bit `0x80` set, makes it return zero before the remaining checks.

When bit `0x04` of context byte `+0x218` is set, the helper returns one only
if the candidate coordinates equal the acting unit's bytes `+0xF6` and
`+0xF7`; the in-bounds and `0x80` checks still apply. When that bit is clear,
an in-bounds, unblocked map byte equal to `0x02` returns one. The state-3
scan passes the same coordinates as the start and end of the request, and
calls the distance score only for a return of one. For example, with bit
`0x04` clear, byte `0x02` passes this check while `0x82` does not. This is a
local check, not a demonstration of final target acceptance.

A return of zero does not necessarily mean the helper had no side effects.
With bit `0x04` clear, an in-bounds, unblocked, nonzero byte other than `0x02`
can update a fallback flag and four coordinate bytes at context `+0x1B2` to
`+0x1B6`. If a fallback already exists, the helper compares two unsigned bytes
from the acting unit's map: the current candidate and the saved fallback use
`map + 7 * (16 * y + x) + 4`. Only a strictly lower byte replaces the saved
fallback; equal values retain it. The comparison helper itself does not check
the saved coordinates' bounds, so this description assumes valid pointers and
saved coordinates.

### Movement cost behind the fallback

The actor's map pointer used by `080C190C` is at actor context `+0x3C`.
Existing [terrain observations](rom_data_maps.md#live-terrain-and-display-state)
identify a shared movement map used by path building. Independently decoded
EUR search code at `0814C524` gives a conditional meaning to the byte read by
`0814CD70`: in search state `3`, expanding a valid five-byte queued entry copies
it to bytes `+2..+6` of its seven-byte cell. The queued byte at `+2` therefore
becomes cell byte `+4`, which is what the fallback compares.

Search state `2` seeds that queued byte with zero. For an eligible neighbour,
state `3` calculates a new byte as
`(current_cost + (destination_cell[1] & 0x0F) + step_index) & 0xFF`, where
the step index is `0` or `1`. Other checks determine whether the neighbour is
queued. When the destination is already valid and its stored byte is lower,
this search skips the higher candidate. The cell initializer `0814CB84` sets
the destination byte's low nibble to `1`; later writes could change it.

The search compares the narrowed byte against a limit at search state `+0x983`
unless that limit is `0xFF`. For invented inputs, a current value of `4`, a
low nibble of `1` and step index `0` produce `5`; index `1` produces `6`.
The arithmetic is eight-bit: `250 + 15 + 1` produces `10`. These examples do
not establish that every input is reachable during play.

When the actor's pointer refers to a grid populated by this search, and the
cell's copied value is still current, the fallback comparison prefers a lower
stored movement cost. The byte reader does not check cell validity or bounds,
and the selected targeting path has not been observed with this search state.
The byte alone does not prove that the cell is reachable or that the value is
the globally shortest path. Other search modes, writers and actual movement
outcomes remain to be verified.

### Origin and preparation of the movement search

The EUR battle-owner initialization allocates a `0x98A`-byte search slot,
registers a pool of one slot with `0814CB10`, and stores the result of
`0814CD84` at owner `+0x1C`. When `0809A888` creates an actor, the
assignment at `0809A8D2` copies that pointer into actor `+0x3C`.
This explains the origin of the pointer read by `080C190C`, provided that
the actors belong to that initialized owner and their pointers have not
subsequently changed.

The actor routine `0809D5B8` prepares this same slot through `0814CBF4`.
After `080CDD30` updates movement properties, it supplies the signed
unit bytes `+0xFE/+0xFF` as the upward and downward limits, `0xFF`
as the cost limit, and unit coordinates `+0xF6/+0xF7` as the origin.
Movement mode `+0xFC` equal to 2 or 3, or movement class `+0xFD` equal
to 5, substitutes `+34/-34` for the height limits.

In state 3 of `080C1164`, the routine saves the selected actor's
halfword `+0x38`, sets it to 48, calls `0809D5B8` and then
`0809D618`. The latter clears the search slot's low seven state bits
and its bytes `+0x984/+0x985`, preserving the high bit. State 4 calls
`0809DCF8` and waits until `0814CD2C` sees low state 4, then restores
the actor halfword and continues. The `0809DCF8` call loads the owner's
`+0x1C` pointer and passes it to `0814C224` with budget 255, callback
`0809AF2C` and the selected actor as callback context. Registration is
skipped if the slot already reports state 4 or the scheduler has 16 tasks.
The scheduler at
`0814C3A6` takes the search pointer, callback and actor from the resulting
task record and passes them to `0814C524`. Its callback dispatch at
`0814C642` passes the search pointer and actor onward with each cell.

Local unit `dref2-grid-provenance2-7ds7aajt` exercised allocation,
pointer copying and these setup checks on 144 synthetic combinations.
`080CDD30` and `0809DCF8` were controlled stubs there. A second unit,
`dref2-grid-scheduling-y6po3i_d`, ran the registration and one scheduler
call in five synthetic states with an initially empty scheduler and a stub
for `0814C524`. It verified the task's search pointer, callback and actor.
The relationship holds for an actor whose copied pointer still equals its
owner's pointer. Ordering between this search and the particular targeting
callback is still unproved. The tests do not show that a given fallback
reads a completed or unmodified grid in play.

### How the saved fallback is used

For the ability stored alongside the position data, see
[the selected ability in battle context](rom_data_scripts.md#selected-ability-in-battle-context-eur).

The EUR dispatcher at `080C3CF4` passes its embedded context at outer offset
`+0x5290` to selector `080C3A68`, saves the returned callback and calls it in
phase `4`. A nonzero low byte from the callback ends that dispatch; a zero
low byte proceeds to cleanup and the phase-`5` checks. Phase `5` can also be
entered directly. The predicate's zero return described above is a separate
return value: it does not by itself mean the callback has finished.

In phase `5`, a nonzero byte at context `+0x1B1` takes the main-position
branch. The state-`3` scan sets this byte when it stores a new best position.
When that byte is zero, context `+0x1B2` is nonzero, and bit `0x01` of outer
byte `+0x54AF` is clear, the dispatcher sets that bit and copies the four
bytes at context `+0x1B3..+0x1B6` to outer `+0x54B6..+0x54B9`. While the
outer bit remains set, later alternatives do not overwrite this saved copy.
When there is no primary position, the dispatcher then advances its choice
index, whether or not a fallback was copied. Exhausting the relevant iteration
can move the dispatcher to phase `6`.

In phase `6`, if bits `0x08` and `0x40` of outer `+0x54AF` are clear and bit
`0x01` is set, the dispatcher passes the first two saved bytes at outer
`+0x54B6` and `+0x54B7` to `0809DD1C`. A positive return uses the first two
bytes of the corresponding last four-byte entry in that helper's output;
otherwise it uses the acting unit's coordinate bytes `+0xF6` and `+0xF7`.
The resulting pair is stored at outer `+0x54B4` and `+0x54B5` and passed to
`080C2288`. The phase-`6` path shown here does not establish a use for the
other two saved bytes. Their sources are described below.

These are static EUR control and data flows, assuming valid pointers and
helper output; they do not prove that a real battle reaches the path or moves
a unit. Real target outcomes and gameplay remain to be tested. The USA
`080C045C` to EUR `080C3CF4` reference correspondence is still a one-caller
lead, not an accepted regional function match.

### Where both fallback coordinate pairs come from

The EUR position check `080C190C` receives the first pair in arguments
`r1/r2` and the second in `r3` and the fifth stack argument. When it
chooses a fallback, it stores their low bytes in that order at context
`+0x1B3..+0x1B6`. The promotion at `080C42CC` copies all four bytes
to outer `+0x54B6..+0x54B9`.

A bounded direct-call search before `08158000` found five call sites.
Their local inputs distinguish two cases.

| EUR call | First pair | Second pair |
|---|---|---|
| `080C2904` | Bytes 0 and 1 of an eight-byte record through context `+0x200` | Same as first pair |
| `080C2C28` | Bytes 0 and 1 of a record through context `+0x204` | Bytes 0 and 1 of an eight-byte record through `+0x200` |
| `080C2D6C`, `080C2FD2` | Current scanned coordinates | Same as first pair |
| `080C3940` | Bytes 4 and 5 of the local request | Coordinates at `+0xF6/+0xF7` of the unit through context `+4` |

At `080C3940`, `080C389C..080C38A2` previously copied bytes from the
list through context `+0x204` into that request. The intervening call
`080B82A4` receives the request pointer. In the reviewed function body,
it reads the request's coordinates and does not directly write the request.
Unit `dref2-pair-buffer-proof2-f6h1c6xd` exercised 28 synthetic combinations
of shape, mode and job flag with controlled helper returns and separate
request and output buffers. Writes through nested pointers or aliased buffers
are not excluded. The call-site inputs can differ. The identified phase-6
consumer uses only outer `+0x54B6/+0x54B7`. A later use of the other pair
has not been established.

Local unit `dref2-pair-flow-_df4ox7c` ran 225 invented first-fallback
promotions and 59 call-site argument examples through the original EUR
instruction fragments. Those examples establish local data flow with
synthetic memory. Callback admission, indirect callers and gameplay
remain open.

### Facing calculated from the fallback position

The call to `080C2288` receives the chosen position and scans a separate
array of actor pointers. Its base is outer `+0x2980`, its stride is
`0x328`, and the unsigned halfword count is at outer `+0x5288`. It
skips the acting actor pointer, units with zero HP and units with Petrify
(`unit +0xE8` bit 6). It selects the first remaining unit at the
strictly smallest Manhattan distance from the chosen position. A later
unit at the same distance does not replace it.

The helper draws one random number at entry, even when it later finds a
unit. If no eligible unit is found, the result is that number modulo four.
Otherwise `080A0DD4` converts the selected unit's coordinate difference to
one of four directions. The dominant axis wins, with the x axis winning
equal magnitudes. Positive and negative x give 3 and 1, while positive
and negative y give 0 and 2. A zero difference returns `-1`. The chosen
position enters as signed low bytes and unit coordinates are unsigned
bytes. Distance is computed before each difference is narrowed to a signed
byte for the direction helper, so extreme bytes can yield different signs.

The caller stores the low result byte at outer `+0x54BA`. It also adds
action code 2 if the chosen position differs from the acting unit's
coordinates, then adds action code 0. This establishes local setup. The
final movement or facing in a running battle remains unverified.

Local unit `dref2-fallback-heading2-0l23nex7` exercised the original EUR
instructions on 2,500 invented arrays and five fixed cases, including
ties and zero difference. It checked the result and the single RNG advance.
Inputs and actor pointers were synthetic; live reachability remains open.

### How the facing reaches the actor

The fallback branch queues code 2 before code 0 when the chosen position
differs from the actor's current coordinates. At the same coordinates it
queues code 0 alone. The dispatcher reads the queue through `080C4D1C`.
Code 2 enters the path at `08096F10`, which reads the saved position
through `080C4D48` and passes it to `0809DD1C`. This alone does not
establish that a movement completes.

Code 0 enters `08096E74`. Getter `080C4D98` supplies the byte at outer
`+0x54BA`. The caller compares it with the actor's signed byte `+0x1F`.
If they differ, it calls `0809BA84(actor, 0, signed_direction, 0)`.
For a negative direction, `0809BA84` substitutes the actor's existing
direction. Its code-0 path calls `0809ACF8`, which writes the chosen byte
to actor `+0x1F`. Thus the `-1` from coincident positions is stored in
the decision context as `0xFF`, but this path preserves the actor's
existing direction. The code-0 path also performs animation work, whose
visible result is outside this check.

The original-instruction model in `dref2-facing-use-proof-1h98p9qp`
checked 1,536 queue setups, 1,024 actor/direction combinations and two queue
readbacks with synthetic memory. The bounded direct-call search
`dref2-facing-use-refs-t2gi3mnb` found one call to the direction getter
before `08158000`. Indirect calls, actual battle scheduling, animation
and completed movement remain unverified.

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
That selector reads the effective job's byte `+0x31`, as traced in the
[job flag review](rom_data_gameplay.md#job-flags-in-animation-and-targeting-eur).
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

## Shape `0x40` generators

When `080B82A4` masks its selected shape with `0x70` and gets `0x40`, its
mode-`0` path calls `080B7F00`; a nonzero mode calls `080B7D80`. For example,
the previously documented mode-`1` reader produces `0x44` for targeting mode
3 when the ability ID is nonzero, bit `0x80` of record byte `+0x06` is clear
and the object override is inactive. Masking that result selects these paths.
This does not extend the observation to the separate mode-5, mode-6 or mode-7
line paths.

The mode-`0` generator obtains a radius from `080BB51C`, truncates it to a
byte, and tries the center followed by successive rings through that radius.
Away from coordinate wrapping, each ring is a Manhattan-distance diamond.
Each attempted position is passed to `080A372C` and is written only if that
check returns nonzero. Even radius zero tries the center. For radii 0, 1, 2
and 4, an all-accepting check would write 1, 5, 13 and 41 positions,
respectively. When the request's first pointer is non-null and selector 40 on
it returns bit `0x04`, this generator uses radius 4 instead of the helper
result.

The nonzero-mode generator obtains a byte-sized budget using `080BB51C` with
mode `1`; the same object override replaces it with 1. Budget 1 is a special
case: it writes the center and its height, then returns 1 without calling
`080A396C`. Other budgets select radius 1 for 4 or 5, radius 2 for 12 or 13,
and radius 0 otherwise. The first ring has distance 0 for an odd budget and
1 for an even budget. Each attempted position calls `080A396C` and spends
one budget unit whether that check accepts or rejects it. Only accepted
positions are written. Coordinate wrapping, map checks and later acceptance
can change the result in play.

Under the nonzero-ability, clear-`+0x06`-bit-`0x80` and inactive-override
conditions above, mode `1` maps `horizontal_area` to budget 16 if its high
bit is set and otherwise to its low six bits. For invented interior
coordinates, the following counts assume that `080A396C` accepts every
position it is asked to check:

| `horizontal_area` | Budget | Written positions on this path |
|---|---:|---:|
| `0` or `64` | 0 | 0 |
| `1` | 1 | 1, through the direct center case |
| `2` | 2 | 0 |
| `4` | 4 | 4 |
| `5` | 5 | 5 |
| `12` | 12 | 12 |
| `13` | 13 | 13 |
| `128` | 16 | 0 |

These are results of the selected generator, not the ability's final target
set. The direct budget-1 case bypasses this particular candidate check, not
necessarily every earlier or later check. Other shapes, map edges, target
acceptance and ordinary play remain unverified.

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

`dref2-area-diamond-decode-yrs0z0ig` decoded the two EUR shape-`0x40`
generators. `dref2-area-diamond-proof-ybnlv3q6` checks their dispatch,
branches, write paths and ring steps against the authenticated EUR listings;
its retained script also compares invented interior-coordinate cases with
mathematical diamond sets. It did not execute guest code or test gameplay.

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

`dref2-candidate-eval-decode-toq19xxa` decoded `080C1E8C` from the
authenticated EUR ROM. `dref2-candidate-eval-proof-dd78hlue` checks the
secondary generator, two group scans, record lookup, signed branches and
caller result against the decoded instructions. Its synthetic examples cover
matched records and deliberately leave the missing-record read unresolved.

`dref2-target-effect-decode-e4_50edb` and the dependent decoder units
`dref2-effect-deps-decode-q25d0sli`, `dref2-list-helper-decode-93i59hwt`
and `dref2-list-source-decode-1b2gloq4` supply the EUR instruction windows.
`dref2-target-effect-proof-sa2y0lrh` checks the guard, signed arithmetic,
equipment selectors, append loop and caller stack layout. Its invented inputs
exercise the conditional third-through-fifth writes without executing guest
code or asserting that a real configuration reaches them.

`dref2-stack-caller-proof-q9bw_4ao` explores both sides of the decoded caller
branches after `080C1764` returns. It checks the first direct reads or
redefinitions of `r8` and `r9`, and models the saved-register writes and sign
branch with invented values. It does not execute guest code or prove memory
contents, aliases, real equipment combinations or the behavior of other callers.

`dref2-position-score-decode-_x3_uyho` decoded EUR `080C1C50`;
`dref2-position-score-proof-42_f2khy` checks the group loops, coordinate
widths, contribution signs and selected caller branches. It mislabeled the
`080C2A2C` call as state `2`; the dispatch check in
`dref2-candidate-order-dispatch-proof-gsab94pg` identifies it as state `1`.
Invented examples cover empty groups, zero and negative contributions, signed
coordinate boundaries and tied scores without executing guest code.

`dref2-candidate-order-decode-8nm5bf7c` decoded the EUR ordering helper.
`dref2-candidate-order-dispatch-proof-gsab94pg` checks its comparisons,
four-byte swaps and state-`1` caller sequence, with 1,555 invented lists and
explicit equal-key and signed-byte examples. Its two earlier proof attempts
are superseded by this dispatch check; no guest code was executed.

`dref2-predicate-decode-h0uf5amn` and
`dref2-predicate-metric-decode-7bz3gqu3` decoded the EUR map check and its
byte-reader helper. `dref2-predicate-proof-gu3fxhfu` checks the bounds, flag
branches, return values, fallback writes and state-3 call using invented map
and coordinate examples. On its own it does not identify the map byte's role.

`dref2-movement-cost-decode-jm50dql9` and
`dref2-movement-copy-decode-plu_ios6` decoded the EUR search and copy windows.
`dref2-movement-cost-proof-07qtem08` checks the seed, byte copy, candidate
arithmetic, selected queue comparisons and fallback reader. Its invented
arithmetic examples do not execute guest code or establish real reachability.

`dref2-fallback-decode-ewyzt3cz` decoded the dispatcher window.
`dref2-fallback-use-proof-50pmd63_` checks its phase table, callback context,
fallback promotion and selected later use against authenticated EUR
instructions. Invented cases exercise the flag and result branches; no guest
code was executed.

No scene, guest execution, Windows or device test was run for this analysis.
The full callback behavior, final target acceptance and other uses of the two
area fields need further evidence. Keep modes 5–7 as numeric values until their
meanings are independently established.
