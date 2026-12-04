#!/usr/bin/env python3
"""Map an external USA decompilation's functions, symbols and tables onto the EUR ROM.

Read-only and metadata-only. The decompilation is a local reference clone passed
with --decomp; nothing from it is copied into this repository. Its claims are
USA (rev 0) addresses: this tool checks them against the USA ROM, then finds the
same bytes in the EUR ROM, and writes only addresses, sizes, methods and counts.

Matching methods, strongest first:
  exact    the USA bytes occur exactly once in EUR (at the alignment of the kind);
  masked   unique once relocatable words are ignored: Thumb BL pairs and
           PC-relative literal-pool words for code, pointer-looking words for data;
  literal  a RAM address read from the same literal-pool slot of a function
           already matched by exact or masked bytes (RAM has no bytes to compare).
Data tables also report their pointer deltas: one consistent delta is the
evidence that the EUR table is the same table relocated.

Optional cross-checks: EUR code seeds (default: the committed coverage seeds)
and a dataset manifest, to list the extracted resources overlapping each table.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CODE_SEEDS = ROOT / "docs/development/rom-coverage/code-seeds.json"
ROM_BASE = 0x08000000
SYMBOL_LINE = re.compile(r"^\s*(\w+)\s*=\s*0x([0-9A-Fa-f]{8})\s*;(.*)$")
RECORDS = re.compile(r"(\d+)\s*x\s*(\d+)-byte")
NAMED_PROBE = 64  # bytes compared for an asm/driver address without a size

# Tables the reference documents (USA address, record size, record count).
# They are claims to verify, not facts: --table adds or overrides entries.
TABLES = {
    "ability": (0x0855187C, 0x1C, 347),
    "job": (0x08521A14, 0x34, 116),
    "item": (0x0851D180, 0x20, 376),
    "mission": (0x0855AE4C, 0x46, 512),
    "map": (0x08569104, 0x58, 162),
}
# Text pointer tables the reference documents (USA address, entry count). EUR keeps one
# table per language; they are matched by string content, not bytes (see map_text).
TEXT_TABLES = {
    "menus-abilities": (0x085567F0, 767),
    "jobs-monsters-clans-items": (0x08526680, 753),
    "story-names": (0x085516D0, 107),
    "first-names": (0x085680DC, 725),
    "mission-names": (0x0855A64C, 512),
    "clan-adjectives": (0x08569034, 52),
    "clan-names": (0x08565F14, 128),
    "places-shops": (0x085668B0, 84),
}
TEXT_ROOTS = ROOT / "crates/gba-core/src/rom_data/text_roots.rs"


def sha(data: bytes, name: str = "sha256") -> str:
    return hashlib.new(name, data).hexdigest()


def is_rom_pointer(word: int) -> bool:
    return 0x08000000 <= word < 0x0A000000


def is_pointer(word: int) -> bool:
    return is_rom_pointer(word) or 0x02000000 <= word < 0x02040000 or 0x03000000 <= word < 0x03008000


def word(rom: bytes, offset: int) -> int:
    return int.from_bytes(rom[offset:offset + 4], "little")


def thumb_mask(code: bytes) -> tuple[bytearray, list[int]]:
    """1 for each byte to compare; also the offsets of PC-relative literal words."""
    mask, literals, i = bytearray([1]) * len(code), set(), 0
    while i + 1 < len(code):
        half = code[i] | code[i + 1] << 8
        if (half & 0xF800) == 0xF000 and i + 3 < len(code) and (code[i + 2] | code[i + 3] << 8) & 0xF800 == 0xF800:
            mask[i:i + 4] = b"\0\0\0\0"  # BL: its offset depends on both ends
            i += 4
            continue
        if (half & 0xF800) == 0x4800:  # LDR Rd, [PC, #imm8*4]
            target = ((i + 4) & ~3) + (half & 0xFF) * 4
            if target + 4 <= len(code):
                literals.add(target)
        i += 2
    for target in literals:
        mask[target:target + 4] = b"\0\0\0\0"
    return mask, sorted(literals)


def data_mask(data: bytes) -> bytearray:
    mask = bytearray([1]) * len(data)
    for i in range(0, len(data) - 3, 4):
        if is_pointer(word(data, i)):
            mask[i:i + 4] = b"\0\0\0\0"
    return mask


def find(haystack: bytes, needle: bytes, mask: bytearray | None, align: int, limit: int = 3) -> list[int]:
    """Aligned offsets where needle matches haystack on its masked-in bytes."""
    if mask is None or all(mask):
        hits, at = [], haystack.find(needle)
        while at >= 0 and len(hits) < limit:
            if at % align == 0:
                hits.append(at)
            at = haystack.find(needle, at + 1)
        return hits
    runs, start = [], None  # the longest compared run is the search anchor
    for i, keep in enumerate(list(mask) + [0]):
        if keep and start is None:
            start = i
        elif not keep and start is not None:
            runs.append((i - start, start))
            start = None
    if not runs or sum(mask) * 2 < len(mask):
        return []  # too little left to compare to call it a match
    if max(runs)[0] < 8:  # no long anchor (records interleaving pointers): scan with a pattern
        head = min(len(needle), 256)
        pattern = re.compile(b"".join(re.escape(needle[i:i + 1]) if mask[i] else b"." for i in range(head)),
                             re.DOTALL)
        hits = []
        for found in pattern.finditer(haystack):
            base = found.start()
            if base % align == 0 and base + len(needle) <= len(haystack) and all(
                    not keep or haystack[base + i] == needle[i] for i, keep in enumerate(mask)):
                hits.append(base)
                if len(hits) >= limit:
                    break
        return hits
    length, anchor = max(runs)
    pattern = bytes(needle[anchor:anchor + length])
    hits, at = [], haystack.find(pattern)
    while at >= 0 and len(hits) < limit:
        base = at - anchor
        if base >= 0 and base % align == 0 and base + len(needle) <= len(haystack) and all(
                not keep or haystack[base + i] == needle[i] for i, keep in enumerate(mask)):
            hits.append(base)
        at = haystack.find(pattern, at + 1)
    return hits


def match(usa: bytes, eur: bytes, offset: int, size: int, kind: str) -> dict:
    data = usa[offset:offset + size]
    align = 2 if kind == "code" else 4
    hits = find(eur, data, None, align)
    method = "exact"
    if len(hits) != 1:
        mask = thumb_mask(data)[0] if kind == "code" else data_mask(data)
        masked = find(eur, data, mask, align) if not all(mask) else []
        if len(masked) == 1 or not hits:
            hits, method = masked, "masked"
    result = {"usa": f"{ROM_BASE + offset:08X}", "size": size}
    if len(hits) == 1:
        result |= {"status": "unique", "method": method, "eur": f"{ROM_BASE + hits[0]:08X}",
                   "shift": hits[0] - offset}
    else:
        result |= {"status": "multiple" if hits else "none"}
    return result


def pointer_deltas(usa: bytes, eur: bytes, usa_off: int, eur_off: int, size: int) -> dict:
    deltas = Counter()
    for i in range(0, size - 3, 4):
        a, b = word(usa, usa_off + i), word(eur, eur_off + i)
        if is_rom_pointer(a) and is_rom_pointer(b):
            deltas[b - a] += 1
    return {"pointers": sum(deltas.values()), "deltas": [[d, n] for d, n in deltas.most_common(4)]}


def read_symbols(decomp: Path) -> dict[str, dict]:
    symbols = {}
    for path in sorted((decomp / "data").glob("*.txt")):
        for line in path.read_text(errors="replace").splitlines():
            found = SYMBOL_LINE.match(line)
            if found:
                name, address, comment = found.group(1), int(found.group(2), 16), found.group(3)
                records = RECORDS.search(comment)
                symbols[name] = {"address": address, "file": path.name,
                                 "size": int(records.group(1)) * int(records.group(2)) if records else None}
    return symbols


def map_functions(usa: bytes, eur: bytes, functions: list[dict]) -> list[dict]:
    out = []
    for f in functions:
        data = usa[f["offset"]:f["offset"] + f["size"]]
        if sha(data) != f["sha256"]:
            raise SystemExit(f"{f['name']}: USA bytes do not match the reference sha256")
        out.append({"name": f["name"]} | match(usa, eur, f["offset"], f["size"], "code"))
    return out


def map_named(usa: bytes, eur: bytes, symbols: dict[str, dict], known: set[int]) -> list[dict]:
    """ROM addresses without a recorded size: probe up to the next known start."""
    starts = sorted(known | {s["address"] for s in symbols.values() if is_rom_pointer(s["address"])})
    out = []
    for name, s in sorted(symbols.items(), key=lambda kv: kv[1]["address"]):
        address = s["address"]
        if not is_rom_pointer(address) or address in known:
            continue
        later = [a for a in starts if a > address]
        kind = "data" if s["size"] or name.startswith("g") else "code"
        size = s["size"] or min(NAMED_PROBE, (later[0] - address) if later else NAMED_PROBE)
        entry = {"name": name, "file": s["file"], "kind": kind} | match(usa, eur, address - ROM_BASE, size & ~1, kind)
        if kind == "data" and entry["status"] == "unique":
            entry |= pointer_deltas(usa, eur, address - ROM_BASE, int(entry["eur"], 16) - ROM_BASE, entry["size"])
        out.append(entry)
    return out


def map_tables(usa: bytes, eur: bytes, tables: dict[str, tuple[int, int, int]]) -> list[dict]:
    out = []
    for name, (address, stride, count) in tables.items():
        offset, size = address - ROM_BASE, stride * count
        entry = {"name": name, "stride": stride, "count": count} | match(usa, eur, offset, size, "data")
        if entry["status"] != "unique":
            # The whole table differs: anchor on its first records, then compare record by record.
            probe = min(size, max(stride, 64))
            anchored = match(usa, eur, offset, probe, "data")
            if anchored["status"] == "unique":
                at = int(anchored["eur"], 16) - ROM_BASE
                same = sum(usa[offset + i * stride:offset + (i + 1) * stride] == eur[at + i * stride:at + (i + 1) * stride]
                           for i in range(count))
                entry |= {"status": "unique", "method": "anchored-" + anchored["method"], "eur": anchored["eur"],
                          "shift": at - offset, "identical_records": same}
        if entry["status"] == "unique":
            entry |= pointer_deltas(usa, eur, offset, int(entry["eur"], 16) - ROM_BASE, size)
        out.append(entry)
    return out


def bl_target(rom: bytes, at: int) -> int | None:
    """Target of a Thumb BL pair at ROM offset `at`, as a guest address."""
    if at + 4 > len(rom):
        return None
    high, low = rom[at] | rom[at + 1] << 8, rom[at + 2] | rom[at + 3] << 8
    if (high & 0xF800) != 0xF000 or (low & 0xF800) != 0xF800:
        return None
    offset = ((high & 0x7FF) << 12) | ((low & 0x7FF) << 1)
    if offset & 0x400000:
        offset -= 0x800000
    return ROM_BASE + at + 4 + offset


def map_by_callers(usa: bytes, eur: bytes, entries: list[dict], context: int = 24, sites: int = 40) -> None:
    """Resolve unmapped code entries through their USA callers.

    Each USA BL to an unmapped entry gives a window of surrounding code (BL pairs and literal
    words masked); when it occurs once in EUR, the BL at the same position there names the
    EUR entry. Unanimous votes are accepted; masked byte similarity is reported when sized."""
    wanted = {int(e["usa"], 16): e for e in entries if e.get("status") != "unique" and e.get("kind", "code") == "code"}
    if not wanted:
        return
    callers: dict[int, list[int]] = {address: [] for address in wanted}
    for at in range(0, len(usa) - 3, 2):
        if (usa[at + 1] & 0xF8) == 0xF0:  # cheap prefilter on the BL high half
            target = bl_target(usa, at)
            if target in callers and len(callers[target]) < sites:
                callers[target].append(at)
    for address, entry in wanted.items():
        votes = Counter()
        for at in callers[address]:
            start = max(0, at - context)
            window = usa[start:at + 4 + context]
            hits = find(eur, window, thumb_mask(window)[0], 2, limit=2)
            if len(hits) == 1 and (target := bl_target(eur, hits[0] + at - start)) is not None:
                votes[target] += 1
        if len(votes) != 1:
            entry["callers"] = {"sites": len(callers[address]), "candidates": len(votes)}
            continue
        (target, count), = votes.items()
        usa_off, eur_off, size = address - ROM_BASE, target - ROM_BASE, entry["size"]
        mask = thumb_mask(usa[usa_off:usa_off + size])[0]
        compared = [i for i, keep in enumerate(mask) if keep]
        same = sum(usa[usa_off + i] == eur[eur_off + i] for i in compared)
        entry.update(status="unique", method="call", eur=f"{target:08X}", shift=eur_off - usa_off,
                     callers={"sites": len(callers[address]), "votes": count},
                     similar_bytes=[same, len(compared)])


def literal_ram(usa: bytes, eur: bytes, matched: list[dict], symbols: dict[str, dict]) -> dict:
    """RAM symbols and the RAM shift, from literal slots of matched functions."""
    by_address = {s["address"]: n for n, s in symbols.items() if not is_rom_pointer(s["address"])}
    seen, shifts = {}, Counter()
    for f in matched:
        if f.get("status") != "unique":
            continue
        usa_off, eur_off = int(f["usa"], 16) - ROM_BASE, int(f["eur"], 16) - ROM_BASE
        for slot in thumb_mask(usa[usa_off:usa_off + f["size"]])[1]:
            a, b = word(usa, usa_off + slot), word(eur, eur_off + slot)
            if is_pointer(a) and not is_rom_pointer(a):
                shifts[b - a] += 1
                if a in by_address:
                    seen.setdefault(by_address[a], Counter())[b] += 1
    found = []
    for name, eurs in sorted(seen.items()):
        (best, votes), = eurs.most_common(1)
        found.append({"name": name, "usa": f"{symbols[name]['address']:08X}", "eur": f"{best:08X}",
                      "method": "literal", "votes": votes, "conflicts": sum(eurs.values()) - votes})
    return {"symbols": found, "shifts": [[d, n] for d, n in shifts.most_common(6)]}


def eur_text_selectors(path: Path) -> list[dict]:
    """The authenticated EUR pointer selectors: reader, count and one root per language."""
    source = path.read_text()
    def block(name):  # the bracketed value after `pub const NAME: TYPE =`
        at = source.index("=", source.index(f"pub const {name}")) + 1
        depth, start = 0, source.index("[", at)
        for i in range(start, len(source)):
            depth += {"[": 1, "]": -1}.get(source[i], 0)
            if depth == 0:
                return source[start:i + 1]
        raise SystemExit(f"{path}: unterminated {name}")
    readers = [int(v, 16) for v in re.findall(r"0x([0-9a-f]+)", block("POINTER_READERS"))]
    counts = [int(v) for v in re.findall(r"\d+", block("POINTER_COUNTS"))]
    roots = [int(v, 16) for v in re.findall(r"0x([0-9a-f]+)", block("POINTER_ROOTS"))]
    if not (len(readers) == len(counts) == len(roots) // 5):
        raise SystemExit(f"{path}: unexpected pointer selector layout")
    return [{"reader": readers[i], "count": counts[i], "roots": roots[5 * i:5 * i + 5]} for i in range(len(counts))]


def strings(rom: bytes, table: int, count: int) -> list[bytes]:
    """Each entry's bytes up to the next entry's start (or its terminator for the last one)."""
    starts = [word(rom, table + 4 * i) - ROM_BASE for i in range(count)]
    if not all(0 <= p < len(rom) for p in starts):
        return []
    ordered = sorted(set(starts))
    out = []
    for p in starts:
        later = ordered[ordered.index(p) + 1] if p != ordered[-1] else None
        end = later if later is not None and later - p <= 512 else p + 1
        while later is None and end < min(len(rom), p + 512) and rom[end - 1] not in (0x00, 0xFF):
            end += 1
        out.append(rom[p:end])
    return out


def locate_text(usa: bytes, eur_english: list[bytes]) -> tuple[int, int] | None:
    """USA table start whose entries best match the EUR English strings, and its score."""
    votes = Counter()
    for k, text in enumerate(eur_english[:24]):
        if len(text) < 4:
            continue
        for hit in find(usa, text, None, 1, limit=4):
            pointer = (ROM_BASE + hit).to_bytes(4, "little")
            for slot in find(usa, pointer, None, 4, limit=4):
                votes[slot - 4 * k] += 1
    best = None
    for start, _ in votes.most_common(4):
        score = sum(a == b for a, b in zip(strings(usa, start, len(eur_english)), eur_english))
        if best is None or score > best[1]:
            best = (start, score)
    return best


def map_text(usa: bytes, eur: bytes, selectors: list[dict]) -> list[dict]:
    """Pair each USA text table with an EUR selector by string content, per language."""
    claims = {count: (name, address) for name, (address, count) in TEXT_TABLES.items()}
    out = []
    for selector in selectors:
        count = selector["count"]
        languages = [strings(eur, root, count) for root in selector["roots"]]
        name, claimed = claims.get(count, (None, None))
        found = locate_text(usa, languages[0]) if languages[0] else None
        usa_table = claimed - ROM_BASE if claimed else (found[0] if found else None)
        entry = {"eur_reader": f"{selector['reader']:08X}", "count": count, "reference_name": name,
                 "reference_usa": f"{claimed:08X}" if claimed else None,
                 "content_usa": f"{ROM_BASE + found[0]:08X}" if found else None}
        usa_strings = strings(usa, usa_table, count) if usa_table is not None else []
        if not usa_strings or not all(languages):
            entry["status"] = "unreadable"  # a pointer leaves the ROM: not this selector's table
        else:
            same = [sum(a == b for a, b in zip(usa_strings, lang)) for lang in languages]
            differing = [i for i in range(count) if usa_strings[i] != languages[0][i]]
            entry |= {"identical_per_language": same, "english_language": same.index(max(same)),
                      "english_edited": len(differing),
                      "english_moved": sum(usa_strings[i] in languages[0] for i in differing)}
        out.append(entry)
    return out


def analyzer_ranges(analyzer: Path, rom: Path, seeds: list[int], path: Path) -> list[tuple[int, int]]:
    """Run the coverage analyzer (rom_code_ranges) on a seed list; return its block spans."""
    path.write_text("".join(f"{key:08x}\n" for key in seeds))
    lines = subprocess.run([str(analyzer), str(rom), str(path)], check=True, capture_output=True,
                           text=True).stdout.splitlines()
    if len(lines) < 2 or not lines[0].endswith(f" seeds={len(seeds)}") or not lines[1].startswith("start\tend"):
        raise SystemExit(f"{analyzer}: unexpected analyzer output")
    return [(int(row.split("\t")[0]), int(row.split("\t")[1])) for row in lines[2:]]


def union_bytes(spans: list[tuple[int, int]]) -> int:
    total, end = 0, -1
    for a, b in sorted(spans):
        if b > end:
            total += b - max(a, end)
            end = b
    return total


def seed_supplement(analyzer: Path, rom: Path, seeds: set[int], entries: list[dict], work: Path) -> dict:
    """Code bytes the mapped Thumb entries add to the analyzer beyond the committed seeds.

    The committed seeds stay translation-derived; the supplement is a separate list."""
    reference = sorted({int(e["eur"], 16) | 1 for e in entries if e.get("status") == "unique"})
    new = [key for key in reference if key not in seeds]
    (work / "reference-seeds.txt").write_text("".join(f"{key:08x}\n" for key in reference))
    base = analyzer_ranges(analyzer, rom, sorted(seeds), work / "seeds-base.txt")
    plus = analyzer_ranges(analyzer, rom, sorted(seeds | set(new)), work / "seeds-plus.txt")
    return {"reference_entries": len(reference), "new_entries": len(new), "base_blocks": len(base),
            "plus_blocks": len(plus), "base_code_bytes": union_bytes(base),
            "added_code_bytes": union_bytes(plus) - union_bytes(base)}


def labels_toml(eur_sha256: str, entries: list[dict], ram: list[dict] = ()) -> str:
    """gba-labels v2 for the debug tools (`debug-labels.toml`): mapped Thumb functions and
    literal-confirmed RAM symbols.

    A name keeps the reference's USA identity (`usa_` prefix for its address-derived names)
    so it is never read as an EUR address. `end` is the matched byte extent of a reference
    function; named addresses (probed, not sized) get no end. RAM symbols have no known
    extent: their `[[data]]` record marks the start byte only (`size = 1`). Region bases and
    symbols with conflicting literal votes are left out."""
    lines = ["# Generated by scripts/decomp_reference_map.py from a local USA decompilation clone.",
             "# Names are reference identities, not EUR facts; extents are byte-matched sizes.",
             'format = "gba-labels"', "version = 2", "", "[image]", f'sha256 = "{eur_sha256}"']
    for e in sorted((e for e in entries if e.get("status") == "unique"), key=lambda e: e["eur"]):
        name = e["name"]
        if re.fullmatch(r"sub_[0-9A-Fa-f]{8}", name):
            name = "usa_" + name
        start = int(e["eur"], 16)
        lines += ["", "[[functions]]", f'name = "{name}"', f"address = 0x{start:08x}"]
        if "file" not in e:  # functions.json entries carry their real size
            lines.append(f"end = 0x{start + e['size']:08x}")
        lines.append('mode = "thumb"')
    for r in sorted(ram, key=lambda r: r["eur"]):
        start = int(r["eur"], 16)
        if r["conflicts"] or start & 0xFFFFFF == 0:
            continue
        name = r["name"]
        if re.fullmatch(r"gUnk_[0-9A-Fa-f]{8}", name):
            name = "usa_" + name
        lines += ["", "[[data]]", f'name = "{name}"', f"address = 0x{start:08x}", "size = 1"]
    return "\n".join(lines) + "\n"


def dataset_ranges(dataset: Path) -> list[tuple[int, int, str]]:
    manifest = tomllib.loads((dataset / "manifest.toml").read_text())
    return [(s["offset"], s["offset"] + s["length"], r["id"])
            for r in manifest["resources"] for s in r["sources"]]


def cross_check(entries: list[dict], seeds: set[int] | None, ranges: list | None) -> None:
    for e in entries:
        if e.get("status") != "unique":
            continue
        start = int(e["eur"], 16) - ROM_BASE
        if seeds is not None and e.get("kind", "code") == "code" and "stride" not in e:
            e["code_seed"] = (start + ROM_BASE) | 1 in seeds  # seeds carry the Thumb bit
        if ranges is not None:
            end = start + e["size"]
            owners = sorted({rid for lo, hi, rid in ranges if lo < end and start < hi})
            covered = sum(max(0, min(end, hi) - max(start, lo)) for lo, hi, _ in ranges)
            e["dataset"] = {"resources": owners, "overlap_bytes": min(covered, e["size"])}


def summary(entries: list[dict]) -> dict:
    status = Counter(e.get("status") for e in entries)
    methods = Counter(e["method"] for e in entries if e.get("status") == "unique")
    return {"total": len(entries), "status": dict(status), "methods": dict(methods)}


def parse_table(text: str) -> tuple[str, tuple[int, int, int]]:
    name, rest = text.split("=", 1)
    address, stride, count = (int(v, 0) for v in rest.split(":"))
    return name, (address, stride, count)


def main(argv: list[str] | None = None) -> dict:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--decomp", type=Path, required=True, help="local clone of the USA decompilation")
    parser.add_argument("--usa", type=Path, required=True, help="USA ROM the decompilation targets")
    parser.add_argument("--eur", type=Path, required=True, help="EUR ROM to map onto")
    parser.add_argument("--output", type=Path, required=True, help="JSON report (keep it under stage/)")
    parser.add_argument("--code-seeds", type=Path, default=CODE_SEEDS)
    parser.add_argument("--dataset", type=Path, help="dataset directory with manifest.toml, read-only")
    parser.add_argument("--text-roots", type=Path, default=TEXT_ROOTS, help="EUR text selector constants")
    parser.add_argument("--analyzer", type=Path,
                        help="rom_code_ranges executable: measure what the mapped entries add to the seeds")
    parser.add_argument("--labels", type=Path,
                        help="write gba-labels v2 for the debug tools (debug-labels.toml)")
    parser.add_argument("--table", action="append", default=[], metavar="NAME=ADDR:STRIDE:COUNT")
    args = parser.parse_args(argv)

    reference = json.loads((args.decomp / "data/functions.json").read_text())
    usa, eur = args.usa.read_bytes(), args.eur.read_bytes()
    if sha(usa, "sha1") != reference["rom_sha1"]:
        raise SystemExit(f"{args.usa}: SHA-1 differs from the reference ROM {reference['rom_sha1']}")
    seeds = None
    if args.code_seeds and args.code_seeds.is_file():
        seed_file = json.loads(args.code_seeds.read_text())
        if seed_file["rom_sha256"] != sha(eur):
            raise SystemExit(f"{args.code_seeds}: seeds belong to another ROM")
        seeds = {int(s, 16) for s in seed_file["entries"]}
    tables = dict(TABLES) | dict(parse_table(t) for t in args.table)

    symbols = read_symbols(args.decomp)
    functions = map_functions(usa, eur, reference["functions"])
    named = map_named(usa, eur, symbols, {f["offset"] + ROM_BASE for f in reference["functions"]})
    map_by_callers(usa, eur, functions + named)
    table_entries = map_tables(usa, eur, tables)
    text = map_text(usa, eur, eur_text_selectors(args.text_roots))
    ram = literal_ram(usa, eur, functions + [n for n in named if n["kind"] == "code"], symbols)
    ranges = dataset_ranges(args.dataset) if args.dataset else None
    for group in (functions, named, table_entries):
        cross_check(group, seeds, ranges)

    report = {
        "schema": 1,
        "usa_sha1": reference["rom_sha1"], "eur_sha256": sha(eur),
        "reference_note": "Addresses, sizes and counts only; no reference or ROM content.",
        "summary": {"functions": summary(functions), "named": summary(named), "tables": summary(table_entries),
                    "code_shifts": [[d, n] for d, n in Counter(
                        f["shift"] for f in functions if f.get("status") == "unique").most_common(6)]},
        "functions": functions, "named": named, "tables": table_entries, "text": text, "ram": ram,
    }
    if seeds is not None:
        mapped = [f for f in functions + named if "code_seed" in f]
        report["summary"]["code_seeds"] = {"checked": len(mapped), "seeded": sum(f["code_seed"] for f in mapped)}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    if args.analyzer:
        if seeds is None:
            raise SystemExit("--analyzer needs the code seeds")
        code = functions + [n for n in named if n["kind"] == "code" and n["file"] == "asm_symbols.txt"]
        report["summary"]["seed_supplement"] = seed_supplement(args.analyzer, args.eur, seeds, code,
                                                               args.output.parent)
    if args.labels:
        code = functions + [n for n in named if n["kind"] == "code" and n["file"] == "asm_symbols.txt"]
        args.labels.parent.mkdir(parents=True, exist_ok=True)
        args.labels.write_text(labels_toml(sha(eur), code, ram["symbols"]))
    args.output.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps(report["summary"], indent=1))
    for t in table_entries:
        print(f"table {t['name']}: {t['status']} {t.get('method', '')} USA {t['usa']} -> EUR {t.get('eur', '-')}"
              f" deltas {t.get('deltas', '-')}")
    for t in text:
        print(f"text {t['reference_name'] or '(not in reference)'}: EUR reader {t['eur_reader']} x{t['count']}"
              f" reference USA {t['reference_usa']} content USA {t['content_usa']}"
              f" identical/language {t.get('identical_per_language')} edited {t.get('english_edited')}")
    for s in ram["symbols"]:
        print(f"ram {s['name']}: USA {s['usa']} -> EUR {s['eur']} ({s['votes']} votes, {s['conflicts']} conflicts)")
    return report


if __name__ == "__main__":
    main(sys.argv[1:])
