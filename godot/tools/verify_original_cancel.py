#!/usr/bin/env python3
"""Check movement cancellation against one known EUR battle snapshot.

Usage: python3 godot/tools/verify_original_cancel.py FFTA_CALL EUR_ROM BATTLE_STATE

The state is private and is never modified. The fixture identity and addresses below are specific to the
previously inspected EUR slot; this is a narrow original-game observation, not a general parity proof.
"""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys

ROM_SHA256 = "8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632"
STATE_SHA256 = "eda24ca6a846878d58497ecea016dbde31c434b602db770c3ebe8be5ddd7e90f"


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def run(call, rom, state, direction):
    commands = []

    def frames(count, keys=0x3ff):
        commands.append(f"f {count:x} {keys:x}")

    def sample():
        # Figure position/facing and its source unit's original cell/facing.
        commands.extend(("r 020225fc 6", "r 02022613 1", "r 02000596 3"))

    sample()
    frames(3)
    frames(2, 0x3fe)  # A: Move
    frames(35)
    frames(2, direction)
    frames(5)
    frames(2, 0x3fe)  # A: destination
    frames(90)
    sample()
    frames(2, 0x3fd)  # B: return to movement selection
    frames(45)
    sample()
    frames(2, 0x3fd)  # B: leave movement selection
    frames(45)
    sample()
    output = subprocess.run([str(call), str(rom), str(state)], input="\n".join(commands) + "\n",
                            capture_output=True, text=True, timeout=90, check=True).stdout.splitlines()
    if len(output) != 12:
        raise ValueError(f"Expected 12 memory reads, got {len(output)}")
    return [{"position": list(struct.unpack("<3h", bytes.fromhex(output[i]))),
             "facing": int(output[i + 1], 16), "unit": list(bytes.fromhex(output[i + 2]))}
            for i in range(0, 12, 3)]


def action_order(call, rom, state, move_first):
    """Place an enemy in emulator RAM and observe a real Fight before or after movement."""
    commands = []

    def frames(count, keys=0x3ff):
        commands.append(f"f {count:x} {keys:x}")

    def press(keys, pause):
        frames(2, keys)
        frames(pause)

    def fight():
        press(0x3fe, 35)  # Action
        press(0x3fe, 35)  # Fight
        press(0x3ef, 10)  # target the arranged enemy
        press(0x3fe, 40)  # forecast
        press(0x3fe, 200 if move_first else 35)  # Do it / Cancel
        press(0x3fe, 600)  # execute and settle

    if move_first:
        frames(3)
        press(0x3fe, 35)
        press(0x3ef, 5)
        press(0x3fe, 90)
        commands.extend(("w 020033d2 0307", "w 020228cc 70002000f000"))
        frames(3)
        fight()
        commands.extend(("r 020032f4 2", "r 020225fc 6"))
        press(0x3fd, 45)
        commands.extend(("r 020032f4 2", "r 020225fc 6"))
    else:
        commands.extend(("w 020033d2 0207", "w 020228cc 50002000f000"))
        frames(3)
        press(0x37f, 10)  # select Action
        fight()
        commands.append("r 020032f4 2")
        press(0x3fe, 35)  # Move
        press(0x3df, 5)
        press(0x3fe, 90)
        commands.append("r 020225fc 6")
        press(0x3fd, 45)  # cancel facing, then the move
        commands.extend(("r 020225fc 6", "r 020032f4 2"))
    result = subprocess.run([str(call), str(rom), str(state)], input="\n".join(commands) + "\n",
                            capture_output=True, text=True, timeout=90, check=True).stdout.splitlines()
    expected = (["1c00", "50002000f000", "1c00", "50002000f000"] if move_first else
                ["1c00", "10002000f000", "30002000f000", "1c00"])
    if result != expected:
        raise AssertionError(f"Unexpected original action-order result: {result}")
    return {"enemy_hp_after": 28, "enemy_hp_after_cancel": 28,
            "position_after_cancel": [80, 32, 240] if move_first else [48, 32, 240]}


def main():
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    call, rom, state = map(Path, sys.argv[1:])
    if digest(rom) != ROM_SHA256 or digest(state) != STATE_SHA256:
        raise SystemExit("The EUR ROM or protected battle state does not match this narrow fixture.")
    cases = {"right": (0x3ef, [80, 32, 240], 3), "left": (0x3df, [16, 32, 240], 1)}
    observed = {}
    for name, (direction, destination, facing) in cases.items():
        initial, moved, returned, backed_out = run(call, rom, state, direction)
        if initial != {"position": [48, 32, 240], "facing": 3, "unit": [1, 7, 3]}:
            raise AssertionError(f"{name}: unexpected initial state")
        if moved["position"] != destination or moved["facing"] != facing or moved["unit"] != initial["unit"]:
            raise AssertionError(f"{name}: unexpected movement")
        if returned != initial or backed_out != initial:
            raise AssertionError(f"{name}: original position/facing was not restored")
        observed[name] = {"initial": initial, "moved": moved, "after_cancel": returned}
    orders = {"move_then_fight": action_order(call, rom, state, True),
              "fight_then_move": action_order(call, rom, state, False)}
    print(json.dumps({"status": "PASS", "scope": "two directions and action orders in one EUR battle snapshot; enemy rearranged in RAM for action tests", "cases": observed, "action_orders": orders}))


if __name__ == "__main__":
    main()
