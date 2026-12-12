#!/usr/bin/env python3
"""Inspect a pinned fftadecomp snapshot and locate USA functions in EUR images.

The reference and both game images are read-only inputs. Reports contain
identities, addresses, sizes, hashes, methods and counts, never image bytes or
reference source. A location is a lead for a separate EUR behavior review.
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import sys

import decomp_reference_map as old

ROOT = Path(__file__).resolve().parents[1]
SEEDS = ROOT / "docs/development/rom-coverage/code-seeds.json"
USA_SHA1 = "4ac05441f4de70a4ec3dd932116346c61b8783d9"
INDEX_ROW = re.compile(r"^([0-9a-fA-F]{8})\s+([0-9a-fA-F]{8})\s+(\d+)\s+(\d+)\s+(\S+)$")
REPORT_NAME = re.compile(r"^[0-9a-fA-F]{8}\.md$")
HEX_REVISION = re.compile(r"^[0-9a-f]{40}$")
HEX_SHA256 = re.compile(r"^[0-9a-f]{64}$")
ACCEPTED_EXTENTS = {
    "complete ELF function symbol, including literal pools",
    "complete original ELF function symbol, including literal pools",
    "complete original ELF function symbol including referenced literal pools",
}


def digest(data: bytes, algorithm: str = "sha256") -> str:
    return hashlib.new(algorithm, data).hexdigest()


def single(pattern: str, text: str) -> str | None:
    found = re.findall(pattern, text, re.MULTILINE)
    return found[0] if len(found) == 1 else None


def inspect_report(data: bytes, address: int, index_size: int) -> tuple[dict, list[str]]:
    """Check the report's stated extent and equal byte strings without exporting them."""
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        return {}, ["invalid_report_encoding"]
    heading = single(r"^# (?:match report - 0x|0x|Match )([0-9A-Fa-f]{8})$", text)
    verification = single(r"^\* verification: `([^`]+)`$", text)
    compiler = single(r"^\* compiler: `([^`]+)`$", text)
    extent = single(r"^\* verified extent: (.+)$", text)
    counts = re.findall(r"^\*\*MATCH - byte identical\*\* - (\d+)/(\d+) bytes$", text, re.MULTILINE)
    original = re.findall(r"^\* ROM bytes: `([0-9a-fA-F]+)` \((\d+) bytes\)$", text, re.MULTILINE)
    compiled = single(r"^\* compiled\s*: `([0-9a-fA-F]+)`$", text)
    if not heading or int(heading, 16) != address:
        return {}, ["report_address_mismatch"]
    if not verification or extent not in ACCEPTED_EXTENTS or len(counts) != 1:
        return {}, ["incomplete_report"]
    if not (verification.startswith("elf-symbol-") or verification == "original-oam-list-context-v1"):
        return {}, ["unknown_verification"]
    flags = compiler.split() if compiler else []
    if flags:
        if (not re.search(r"(?:^|/)(?:old_)?agbcc$", flags[0])
                or "-mthumb-interwork" not in flags or "-marm" in flags):
            return {}, ["unsupported_mode"]
    elif "thumb" not in verification.split("-"):
        return {}, ["unsupported_mode"]
    if len(original) != 1 or compiled is None:
        return {}, ["missing_report_bytes"]
    matched, total = map(int, counts[0])
    rom_hex, declared = original[0]
    if matched != total:
        return {}, ["incomplete_report"]
    if total != int(declared) or total != index_size:
        return {}, ["extent_mismatch"]
    try:
        rom_bytes, compiled_bytes = bytes.fromhex(rom_hex), bytes.fromhex(compiled)
    except ValueError:
        return {}, ["invalid_report_bytes"]
    if len(rom_bytes) != total or len(compiled_bytes) != total or rom_bytes != compiled_bytes:
        return {}, ["report_bytes_mismatch"]
    return {"size": total, "sha256": digest(rom_bytes)}, []


def quarantine_overlaps(entries: list[dict]) -> None:
    """Exclude every eligible member of an intersecting interval group."""
    candidates = sorted((int(e["usa"], 16), int(e["usa"], 16) + e["size"], e)
                        for e in entries if e["status"] == "eligible")
    active: list[tuple[int, dict]] = []
    for start, end, entry in candidates:
        active = [(prior_end, prior) for prior_end, prior in active if prior_end > start]
        for _, prior in active:
            for item in (prior, entry):
                if "overlapping_verified_extent" not in item["reasons"]:
                    item["reasons"].append("overlapping_verified_extent")
                item["status"] = "excluded"
        active.append((end, entry))


def inspect_reference(reference: Path, revision: str) -> dict:
    """Read an index and reports from one reference snapshot without changing it."""
    if not HEX_REVISION.fullmatch(revision):
        raise ValueError("Reference revision must be 40 lowercase hexadecimal digits")
    index_path = reference / "symbols/functions.txt"
    report_dir = reference / "docs/match"
    index_data = index_path.read_bytes()
    lines = index_data.decode("utf-8").splitlines()
    if not report_dir.is_dir():
        raise ValueError("Reference report directory is missing")

    entries, invalid_lines = [], []
    for line_no, line in enumerate(lines, 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        row = INDEX_ROW.fullmatch(line)
        if row is None:
            invalid_lines.append(line_no)
            continue
        start, end = int(row[1], 16), int(row[2], 16)
        size = int(row[3])
        entry = {"usa": f"{start:08X}", "index_size": size, "status": "excluded", "reasons": []}
        if start % 2 or end % 2:
            entry["reasons"].append("unsupported_alignment")
        if not (old.ROM_BASE <= start < end <= old.ROM_BASE + 0x1000000) or size != end - start:
            entry["reasons"].append("invalid_index_extent")
        entries.append(entry)

    counts = Counter(e["usa"] for e in entries)
    snapshot = hashlib.sha256()
    snapshot.update(index_data)
    report_files = {p.name.upper(): p for p in report_dir.iterdir()
                    if p.is_file() and REPORT_NAME.fullmatch(p.name)}
    for entry in entries:
        if counts[entry["usa"]] > 1:
            entry["reasons"].append("duplicate_start")
        path = report_files.get(entry["usa"] + ".MD")
        if path is None:
            entry["reasons"].append("report_missing")
            continue
        data = path.read_bytes()
        entry["report_sha256"] = digest(data)
        snapshot.update(bytes.fromhex(entry["usa"]))
        snapshot.update(bytes.fromhex(entry["report_sha256"]))
        details, reasons = inspect_report(data, int(entry["usa"], 16), entry["index_size"])
        entry["reasons"].extend(reasons)
        entry.update(details)
        if not entry["reasons"]:
            entry["status"] = "eligible"
    quarantine_overlaps(entries)
    entries.sort(key=lambda e: (int(e["usa"], 16), e["index_size"], e.get("report_sha256", "")))
    reasons = Counter(reason for e in entries for reason in e["reasons"])
    indexed = {e["usa"] for e in entries}
    unindexed = sorted(name[:-3] for name in report_files if name[:-3] not in indexed)
    return {
        "schema": 1,
        "reference": {"revision_claimed": revision, "revision_verified": False,
                      "index_sha256": digest(index_data), "indexed_reports_sha256": snapshot.hexdigest()},
        "summary": {"rows": len(entries), "eligible": sum(e["status"] == "eligible" for e in entries),
                    "invalid_lines": invalid_lines, "excluded_reasons": dict(sorted(reasons.items())),
                    "unindexed_reports": unindexed},
        "entries": entries,
    }


def thumb_mask(data: bytes, address: int) -> bytearray:
    """Ignore Thumb BL operands and in-span PC-relative literal words."""
    mask = bytearray([1]) * len(data)
    literals = set()
    i = 0
    while i + 1 < len(data):
        half = int.from_bytes(data[i:i + 2], "little")
        if (half & 0xF800) == 0xF000 and i + 3 < len(data):
            following = int.from_bytes(data[i + 2:i + 4], "little")
            if (following & 0xF800) == 0xF800:
                mask[i:i + 4] = b"\0" * 4
                i += 4
                continue
        if (half & 0xF800) == 0x4800:
            target = ((address + i + 4) & ~3) + (half & 0xFF) * 4 - address
            if 0 <= target and target + 4 <= len(data):
                literals.add(target)
        i += 2
    for target in literals:
        mask[target:target + 4] = b"\0" * 4
    return mask


def comparable(mask: bytearray) -> bool:
    """Avoid weak masks and the legacy matcher's non-overlapping regex search."""
    longest = current = 0
    for bit in mask:
        current = current + 1 if bit else 0
        longest = max(longest, current)
    return longest >= 8 and sum(mask) * 2 >= len(mask)


def locate(usa: bytes, eur: bytes, start: int, size: int) -> dict:
    offset = start - old.ROM_BASE
    needle = usa[offset:offset + size]
    exact = old.find(eur, needle, None, 2, limit=2)
    result = {"usa": f"{start:08X}", "usa_size": size, "status": "none",
              "body_candidate_count": len(exact), "body_candidate_limit": 2,
              "body_method": "exact",
              "meaning": "unknown", "eur_extent_verified": False}
    if len(exact) == 1:
        result.update(status="unique", method="exact", eur=f"{old.ROM_BASE + exact[0]:08X}",
                      body_compared_bytes=size)
    elif len(exact) > 1:
        result.update(status="multiple", method="exact", body_compared_bytes=size)
    else:
        mask = thumb_mask(needle, start)
        if comparable(mask):
            hits = old.find(eur, needle, mask, 2, limit=2)
            result.update(body_candidate_count=len(hits), body_compared_bytes=sum(mask),
                          body_method="masked", method="masked")
            if len(hits) == 1:
                result.update(status="unique", eur=f"{old.ROM_BASE + hits[0]:08X}")
            elif len(hits) > 1:
                result["status"] = "multiple"
        else:
            result["masked_search"] = "insufficient_anchor"
    return result


def find_callers(usa: bytes, eur: bytes, entries: list[dict], context: int = 24) -> None:
    """Record unanimous independent caller votes as location leads."""
    wanted = {int(e["usa"], 16): e for e in entries if e["status"] in ("none", "multiple")}
    if not wanted:
        return
    sites: dict[int, list[int]] = {address: [] for address in wanted}
    for at in range(0, len(usa) - 3, 2):
        if (usa[at + 1] & 0xF8) == 0xF0:
            target = old.bl_target(usa, at)
            if target in sites:
                sites[target].append(at)
    for address, item in wanted.items():
        votes: Counter[int] = Counter()
        for at in sites[address]:
            start = max(0, at - context)
            end = min(len(usa), at + 4 + context)
            window = usa[start:end]
            mask = thumb_mask(window, old.ROM_BASE + start)
            if not comparable(mask):
                continue
            hits = old.find(eur, window, mask, 2, limit=2)
            if len(hits) != 1:
                continue
            target = old.bl_target(eur, hits[0] + at - start)
            if target is None or not old.ROM_BASE <= target < old.ROM_BASE + len(eur) or target % 2:
                continue
            if item["status"] == "multiple":
                size = item["usa_size"]
                source = usa[address - old.ROM_BASE:address - old.ROM_BASE + size]
                candidate = eur[target - old.ROM_BASE:target - old.ROM_BASE + size]
                if len(candidate) != size:
                    continue
                if item["method"] == "exact" and candidate != source:
                    continue
                if item["method"] == "masked":
                    body_mask = thumb_mask(source, address)
                    if any(keep and candidate[i] != source[i] for i, keep in enumerate(body_mask)):
                        continue
            votes[target] += 1
        item["callers"] = {"sites": len(sites[address]), "matched_sites": sum(votes.values()),
                           "candidate_targets": len(votes),
                           "targets": [{"eur": f"{target:08X}", "votes": votes[target]}
                                       for target in sorted(votes)]}
        if len(votes) == 1 and sum(votes.values()) >= 2:
            item.update(status="unique", method="call", eur=f"{next(iter(votes)):08X}")


def map_selected(index: dict, usa: bytes, eur: bytes, addresses: list[int],
                 expected_usa_sha1: str, expected_eur_sha256: str) -> dict:
    if digest(usa, "sha1") != expected_usa_sha1:
        raise ValueError("USA image SHA-1 does not match the requested identity")
    if digest(eur) != expected_eur_sha256:
        raise ValueError("EUR image SHA-256 does not match the requested identity")
    if index.get("schema") != 1 or not addresses or len(addresses) != len(set(addresses)):
        raise ValueError("Select distinct addresses from a supported index")
    by_address = {int(e["usa"], 16): e for e in index["entries"] if e["status"] == "eligible"}
    mapped = []
    for start in sorted(addresses):
        source = by_address.get(start)
        if source is None or not HEX_SHA256.fullmatch(source.get("sha256", "")):
            raise ValueError(f"{start:08X} is not an eligible indexed function")
        size = source["size"]
        offset = start - old.ROM_BASE
        if offset < 0 or size <= 0 or offset + size > len(usa):
            raise ValueError(f"{start:08X} is outside the USA image")
        if digest(usa[offset:offset + size]) != source["sha256"]:
            mapped.append({"usa": f"{start:08X}", "usa_size": size, "status": "excluded",
                           "reasons": ["usa_report_digest_mismatch"]})
            continue
        mapped.append(locate(usa, eur, start, size))
    find_callers(usa, eur, mapped)
    return {"schema": 1, "reference": index["reference"], "usa_sha1": expected_usa_sha1,
            "eur_sha256": expected_eur_sha256, "entries": mapped}


def write_new_json(path: Path, obj: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(obj, out, indent=2, sort_keys=True)
        out.write("\n")


def parse_address(value: str) -> int:
    if not re.fullmatch(r"(?:0x)?[0-9a-fA-F]{8}", value):
        raise argparse.ArgumentTypeError("Address must contain eight hexadecimal digits")
    return int(value, 16)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    inspect = commands.add_parser("inspect", help="Inspect index and matching reports")
    inspect.add_argument("--reference", type=Path, required=True)
    inspect.add_argument("--revision", required=True, help="Claimed 40-digit reference commit")
    inspect.add_argument("--output", type=Path, required=True)
    mapping = commands.add_parser("map", help="Map selected eligible functions")
    mapping.add_argument("--index", type=Path, required=True)
    mapping.add_argument("--reference", type=Path, required=True,
                         help="Reference snapshot used to create the index")
    mapping.add_argument("--usa", type=Path, required=True)
    mapping.add_argument("--eur", type=Path, required=True)
    selected = mapping.add_mutually_exclusive_group(required=True)
    selected.add_argument("--address", type=parse_address, action="append")
    selected.add_argument("--selection", type=Path, help="Frozen selection JSON")
    mapping.add_argument("--output", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "inspect":
            result = inspect_reference(args.reference, args.revision)
        else:
            index_data = args.index.read_bytes()
            index = json.loads(index_data)
            current = inspect_reference(args.reference, index["reference"]["revision_claimed"])
            if index != current:
                raise ValueError("Reference snapshot or index changed since inspection")
            addresses = args.address
            if args.selection:
                selection = json.loads(args.selection.read_text(encoding="utf-8"))
                reference = index["reference"]
                if (selection["schema"] != 1
                        or selection["metadata_index_sha256"] != digest(index_data)
                        or selection["reference_revision_claimed"] != reference["revision_claimed"]
                        or selection["reference_index_sha256"] != reference["index_sha256"]
                        or selection["indexed_reports_sha256"] != reference["indexed_reports_sha256"]):
                    raise ValueError("Frozen selection does not match the reference index")
                addresses = [parse_address(item["usa"]) for item in selection["selection"]]
                indexed = {item["usa"]: item for item in index["entries"] if item["status"] == "eligible"}
                for item in selection["selection"]:
                    source = indexed.get(item["usa"])
                    if (source is None or item["usa_size"] != source["size"]
                            or item["report_sha256"] != source["report_sha256"]
                            or item["reported_bytes_sha256"] != source["sha256"]):
                        raise ValueError("Frozen function does not match the reference index")
            expected_eur = json.loads(SEEDS.read_text(encoding="utf-8"))["rom_sha256"]
            result = map_selected(index, args.usa.read_bytes(), args.eur.read_bytes(), addresses,
                                  USA_SHA1, expected_eur)
        write_new_json(args.output, result)
    except (OSError, UnicodeError, ValueError, KeyError, TypeError, json.JSONDecodeError,
            argparse.ArgumentTypeError) as exc:
        print(f"fftadecomp reference: {exc}", file=sys.stderr)
        return 1
    print(f"Wrote {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
