#!/usr/bin/env python3
"""Generate an objdiff report for the single, local-ROM EUR Thumb pilot."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path('matching/eur_pilot.c')
ROM_SHA256 = '8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632'
ROM_SIZE = 16 * 1024 * 1024
ROM_OFFSET = 0x72338
ROUTINE_SIZE = 4
SYMBOL = 'ffta_eur_load_byte'
UNIT = 'pilot/eur/load_byte'
CATEGORY = 'eur-thumb-pilot'
TARGET_FLAGS = ('-mcpu=arm7tdmi', '-mthumb', '-Os', '-ffreestanding',
                '-fno-unwind-tables', '-fno-asynchronous-unwind-tables')


def executable(name):
    path = shutil.which(name)
    if path is None:
        raise ValueError(f'Executable not found: {name}')
    return str(Path(path).absolute())


def reference_assembly(code):
    # .inst.n gives the extracted halfwords Thumb mapping symbols in the ELF.
    # An .incbin would mark those same bytes as data in the text section.
    instructions = ''.join(f'    .inst.n {word:#06x}\n'
                           for (word,) in struct.iter_unpack('<H', code))
    return (f'.syntax unified\n.text\n.thumb\n'
            f'.global {SYMBOL}\n.type {SYMBOL}, %function\n'
            f'.thumb_func\n{SYMBOL}:\n{instructions}'
            f'.size {SYMBOL}, .-{SYMBOL}\n')


def reference_code(path):
    with path.open('rb') as source:
        rom = source.read(ROM_SIZE + 1)
    if hashlib.sha256(rom).hexdigest() != ROM_SHA256:
        raise ValueError('The pilot requires the supported European ROM (SHA-256 mismatch)')
    return rom[ROM_OFFSET:ROM_OFFSET + ROUTINE_SIZE]


def generate_report(code, compiler, objdiff, source=ROOT / SOURCE):
    config = {
        'build_base': False,
        'build_target': False,
        'units': [{
            'name': UNIT,
            'target_path': 'reference.o',
            'base_path': 'candidate.o',
            'metadata': {
                'source_path': SOURCE.as_posix(),
                'progress_categories': [CATEGORY],
            },
        }],
        'progress_categories': [{'id': CATEGORY, 'name': 'EUR Thumb pilot (one routine)'}],
    }
    with tempfile.TemporaryDirectory(prefix='ffta-bytematch-') as name:
        work = Path(name)
        (work / 'reference.s').write_text(reference_assembly(code), encoding='utf-8')
        (work / 'objdiff.json').write_text(json.dumps(config), encoding='utf-8')
        for input_file, output in ((source, 'candidate.o'), ('reference.s', 'reference.o')):
            subprocess.run([compiler, *TARGET_FLAGS, '-c', input_file, '-o', output],
                           cwd=work, check=True)
        report = json.loads(subprocess.check_output(
            [objdiff, 'report', 'generate', '-p', work], cwd=work, text=True))

    units = report.get('units', [])
    functions = units[0].get('functions', []) if len(units) == 1 else []
    if (len(functions) != 1 or units[0].get('name') != UNIT
            or units[0].get('metadata', {}).get('source_path') != SOURCE.as_posix()
            or functions[0].get('name') != SYMBOL
            or int(functions[0].get('size', 0)) != ROUTINE_SIZE):
        raise ValueError('objdiff returned a report outside the one-routine pilot')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path, help='Exact European FFTA ROM')
    parser.add_argument('--output', required=True, type=Path, help='Path to write the report JSON')
    parser.add_argument('--compiler', default='arm-none-eabi-gcc', help='ARM GCC executable')
    parser.add_argument('--objdiff', default='objdiff-cli', help='objdiff CLI executable')
    args = parser.parse_args()
    try:
        if args.rom.resolve() == args.output.resolve():
            raise ValueError('Report output must be separate from the ROM')
        report = generate_report(reference_code(args.rom),
                                 executable(args.compiler), executable(args.objdiff))
        args.output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix='.bytematch-report-', dir=args.output.parent) as name:
            temporary = Path(name) / 'report.json'
            temporary.write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
            temporary.replace(args.output)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f'ByteMatch report failed: {error}\n')
    print(f'EUR pilot report: {args.output}')


if __name__ == '__main__':
    main()
