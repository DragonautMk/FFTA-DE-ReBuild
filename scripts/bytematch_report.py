#!/usr/bin/env python3
"""Generate local-ROM objdiff reports for the supported European release."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

from bytematch_eur_leaves import ROM_BASE, SEEDS_SOURCE, inventory, load_seeds


ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path('matching/eur_pilot.c')
ROM_SHA256 = '8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632'
ROM_SIZE = 16 * 1024 * 1024
ROM_OFFSET = 0x72338
ROUTINE_SIZE = 4
SYMBOL = 'ffta_eur_load_byte'
UNIT = 'pilot/eur/load_byte'
CATEGORY = 'eur-thumb-pilot'
LEAF_CATEGORY = 'eur-thumb-leaves'
LEAF_VERSION = 'EUR-Thumb-leaves'
TARGET_FLAGS = ('-mcpu=arm7tdmi', '-mthumb', '-Os', '-ffreestanding',
                '-fno-unwind-tables', '-fno-asynchronous-unwind-tables')


def executable(name):
    path = shutil.which(name)
    if path is None:
        raise ValueError(f'Executable not found: {name}')
    return str(Path(path).absolute())


def reference_assembly(code, symbol):
    # .inst.n gives the extracted halfwords Thumb mapping symbols in the ELF.
    # An .incbin would mark those same bytes as data in the text section.
    instructions = ''.join(f'    .inst.n {word:#06x}\n'
                           for (word,) in struct.iter_unpack('<H', code))
    return (f'.syntax unified\n.text\n.thumb\n'
            f'.global {symbol}\n.type {symbol}, %function\n'
            f'.thumb_func\n{symbol}:\n{instructions}'
            f'.size {symbol}, .-{symbol}\n')


def reference_rom(path):
    with path.open('rb') as source:
        rom = source.read(ROM_SIZE + 1)
    if hashlib.sha256(rom).hexdigest() != ROM_SHA256:
        raise ValueError('The report requires the supported European ROM (SHA-256 mismatch)')
    return rom


def generate_report(rom, compiler, objdiff, source=ROOT / SOURCE, *, seed_data=None):
    routines = {ROM_OFFSET: (ROUTINE_SIZE, [])}
    category, label = CATEGORY, 'EUR Thumb pilot (one routine)'
    if seed_data is not None:
        keys = load_seeds(seed_data, ROM_SHA256, len(rom))
        routines = inventory(rom, keys, ROM_OFFSET, ROUTINE_SIZE)
        category, label = LEAF_CATEGORY, 'EUR Thumb leaf routines (static sample)'

    expected = {}
    with tempfile.TemporaryDirectory(prefix='ffta-bytematch-') as name:
        work = Path(name)
        config = {
            'build_base': False,
            'build_target': False,
            'units': [],
            'progress_categories': [{'id': category, 'name': label}],
        }
        subprocess.run([compiler, *TARGET_FLAGS, '-c', source, '-o', 'candidate.o'],
                       cwd=work, check=True)
        for offset, (size, _) in routines.items():
            address = ROM_BASE + offset
            matched_source = offset == ROM_OFFSET
            unit_name = UNIT if matched_source else f'thumb-leaves/{address:08x}'
            symbol = SYMBOL if matched_source else f'func_{address:08X}'
            reference = f'{address:08x}.o'
            unit = {
                'name': unit_name,
                'target_path': reference,
                'metadata': {'progress_categories': [category]},
            }
            if matched_source:
                unit['base_path'] = 'candidate.o'
                unit['metadata']['source_path'] = SOURCE.as_posix()
            config['units'].append(unit)
            expected[unit_name] = (symbol, size)
            code = rom[offset:offset + size]
            (work / 'reference.s').write_text(reference_assembly(code, symbol), encoding='utf-8')
            subprocess.run([compiler, *TARGET_FLAGS, '-c', 'reference.s', '-o', reference],
                           cwd=work, check=True)

        (work / 'objdiff.json').write_text(json.dumps(config), encoding='utf-8')
        report = json.loads(subprocess.check_output(
            [objdiff, 'report', 'generate', '-p', work], cwd=work, text=True))

    validate_report(report, expected, category)
    return report


def validate_report(report, expected, category):
    units = report.get('units', [])
    measures = report.get('measures', {})
    if (len(units) != len(expected) or {unit['name'] for unit in units} != set(expected)
            or int(measures.get('total_functions', 0)) != len(expected)
            or int(measures.get('total_code', 0)) != sum(size for _, size in expected.values())):
        raise ValueError('objdiff totals differ from the selected Thumb routines')
    for unit in units:
        name = unit['name']
        symbol, size = expected[name]
        functions = unit.get('functions', [])
        metadata = unit.get('metadata', {})
        source = SOURCE.as_posix() if name == UNIT else None
        counts = unit.get('measures', {})
        if (len(functions) != 1 or functions[0].get('name') != symbol
                or int(functions[0].get('size', 0)) != size
                or int(counts.get('total_code', 0)) != size
                or metadata.get('source_path') != source
                or metadata.get('progress_categories') != [category]
                or (source is None and (counts.get('matched_functions', 0)
                                        or int(counts.get('matched_code', 0))))):
            raise ValueError(f'Unexpected objdiff metadata or match count for {name}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path, help='Exact European FFTA ROM')
    parser.add_argument('--output', required=True, type=Path, help='Path to write the report JSON')
    parser.add_argument('--compiler', default='arm-none-eabi-gcc', help='ARM GCC executable')
    parser.add_argument('--objdiff', default='objdiff-cli', help='objdiff CLI executable')
    parser.add_argument('--thumb-leaves', action='store_true',
                        help='Include verified reference-only Thumb leaf routines')
    parser.add_argument('--seeds', type=Path, default=ROOT / SEEDS_SOURCE,
                        help='Retained code-seed JSON for the Thumb leaf report')
    args = parser.parse_args()
    try:
        if args.rom.resolve() == args.output.resolve():
            raise ValueError('Report output must be separate from the ROM')
        seed_data = args.seeds.read_bytes() if args.thumb_leaves else None
        report = generate_report(reference_rom(args.rom), executable(args.compiler),
                                 executable(args.objdiff), seed_data=seed_data)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix='.bytematch-report-', dir=args.output.parent) as name:
            temporary = Path(name) / 'report.json'
            temporary.write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
            temporary.replace(args.output)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f'ByteMatch report failed: {error}\n')
    print(f'EUR report: {args.output}')


if __name__ == '__main__':
    main()
