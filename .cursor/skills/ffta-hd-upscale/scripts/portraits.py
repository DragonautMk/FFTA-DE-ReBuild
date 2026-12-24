#!/usr/bin/env python3
"""Prepare FFTA portrait references or package approved redraws. Requires Python 3 and JDK 17+."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED


def select(args):
    if args.character:
        catalog = args.export / "data/portraits.json"
        rows = json.loads(catalog.read_text(encoding="utf-8"))["portraits"]
        slots = [slot for slot, row in rows.items()
                 if any(name.casefold() == args.character.casefold() for name in row["used_by"])]
        if not slots:
            raise ValueError(f"No match for {args.character!r} in {catalog}. Check names or use --slots.")
        for slot in slots:
            print(f"{slot} used by {', '.join(rows[slot]['used_by'])}")
    else:
        slots = args.slots
    if len(set(slots)) != len(slots) or not all(re.fullmatch(r"[0-9]{4}", s) for s in slots):
        raise ValueError("Use distinct four-digit slot IDs, for example 0058 0071.")
    return sorted(slots)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def convert(mode, originals, art, output, slots):
    if not shutil.which("java"):
        raise ValueError("Install a JDK (17 or later) with the Java source launcher.")
    helper = Path(__file__).resolve().with_name("Portraits.java")
    subprocess.run(["java", "-Djava.awt.headless=true", str(helper), mode, str(originals),
                    str(art), str(output), *slots], check=True)


def prepare(args, output):
    slots = select(args)
    originals = args.export.resolve() / "graphics/portraits"
    hashes = {s: digest(originals / f"{s}.png") for s in slots}
    convert("prepare", originals, output, output, slots)
    selection = {"originals": str(originals), "sha256": hashes}
    (output / "selection.json").write_text(json.dumps(selection, indent=2) + "\n", encoding="utf-8")
    print("Inspect ref-NNNN.png. Save one approved transparent redraw per slot as art-NNNN.png.")


def archive(root, slots, base, title, version, native):
    suffix, api, area = ("native", 2, "portraits") if native else ("hd", 3, "hd_pictures")
    name = f"{base}-{suffix}"
    folder = root / name
    relative = Path("graphics/portraits" if native else "hd/graphics/portraits")
    (folder / relative).mkdir(parents=True)
    label = "Native" if native else "HD"
    description = ("64x104 portraits. Use separately from the HD pack." if native else
                   "8x watercolor portraits. Use the original portraits as the base.")
    manifest = (f'id = "{name}"\napi = {api}\nname = {json.dumps(title + " " + label, ensure_ascii=False)}\n'
                f'version = "{version}"\ndescription = "{description}"\nchanges = ["{area}"]\n')
    (folder / "mod.toml").write_text(manifest, encoding="utf-8", newline="\n")
    files = [folder / "mod.toml"]
    for slot in slots:
        file = folder / relative / f"{slot}.png"
        (root / f"{slot}-{suffix}.png").rename(file)
        files.append(file)
    path = root / f"{name}.zip"
    with ZipFile(path, "x") as z:
        for file in files:
            entry = ZipInfo(file.relative_to(root).as_posix())
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            z.writestr(entry, file.read_bytes(), compress_type=ZIP_DEFLATED)
    with ZipFile(path) as z:
        if z.testzip() is not None or any(z.read(f.relative_to(root).as_posix()) != f.read_bytes() for f in files):
            raise ValueError(f"ZIP verification failed for {path.name}")
    print(f"{path.name}  SHA-256 {digest(path)}")


def pack(args, output):
    if not re.fullmatch(r"[a-z0-9][a-z0-9_-]{0,56}", args.id):
        raise ValueError("Base ID must start with a letter or digit and use 1–57 characters from a-z, 0-9, - or _.")
    if (not re.fullmatch(r"[0-9]+(?:\.[0-9]+){0,3}", args.version)
            or any(int(part) >= 2**64 for part in args.version.split("."))):
        raise ValueError("Use one to four numeric version components, e.g. 1.0.0.")
    if not args.name.strip() or not args.name.isprintable():
        raise ValueError("Supply a printable mod name.")
    selection = json.loads((args.work / "selection.json").read_text(encoding="utf-8"))
    originals = Path(selection["originals"])
    slots = sorted(selection["sha256"])
    if not slots or not all(re.fullmatch(r"[0-9]{4}", s) for s in slots):
        raise ValueError("Invalid portrait selection.")
    for slot in slots:
        if digest(originals / f"{slot}.png") != selection["sha256"][slot]:
            raise ValueError(f"The original for {slot} changed. Prepare new references.")
        if not (args.work / f"art-{slot}.png").is_file():
            raise ValueError(f"Missing approved redraw art-{slot}.png in {args.work}")
    convert("both" if args.native else "hd", originals, args.work, output, slots)
    archive(output, slots, args.id, args.name, args.version, False)
    if args.native:
        archive(output, slots, args.id, args.name, args.version, True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    prep = commands.add_parser("prepare", help="Crop and enlarge the selected references.")
    prep.add_argument("--export", type=Path, required=True, help="Local 'recomp assets export' directory.")
    group = prep.add_mutually_exclusive_group(required=True)
    group.add_argument("--character", help="Exact name from data/portraits.json, ignoring case.")
    group.add_argument("--slots", nargs="+", help="One or more four-digit portrait IDs.")
    build = commands.add_parser("pack", help="Fit art-NNNN.png files to the selected portraits and create ZIPs.")
    build.add_argument("--work", type=Path, required=True, help="Directory produced by prepare.")
    build.add_argument("--id", required=True, help="Base mod ID. The script adds -hd or -native.")
    build.add_argument("--name", required=True, help="Mod title before HD or Native.")
    build.add_argument("--version", default="1.0.0")
    build.add_argument("--native", action="store_true", help="Also make a separate API 2 pack at 64x104.")
    for command in [prep, build]:
        command.add_argument("--out", type=Path, required=True, help="New directory for these outputs.")
    args = parser.parse_args()
    try:
        if args.out.exists() or args.out.is_symlink():
            raise ValueError(f"Choose a new --out directory. Keeping {args.out} unchanged.")
        args.out.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=args.out.parent) as temp:
            output = Path(temp) / "output"
            output.mkdir()
            (prepare if args.command == "prepare" else pack)(args, output)
            output.rename(args.out)
        print(f"Saved to {args.out}")
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Portrait tool failed. {error}\n")


if __name__ == "__main__":
    main()
