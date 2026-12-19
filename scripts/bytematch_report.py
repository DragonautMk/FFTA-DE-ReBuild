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
from match_eur_cancel_setter import (
    ASSEMBLER_FLAGS, COMPILER_FLAGS, CPP_FLAGS, ROUTINES, execute,
    extract_function_text, inspect_calls, inspect_literals, literal_padding_matches,
    require_symbols,
)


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
SAMPLE_CATEGORY = 'eur-thumb-matched'
SAMPLE_VERSION = 'EUR-Thumb-sample'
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


def build_linked_candidate(rom, compiler, agbcc, source, routine, work):
    """Compile at the real address, then return the bounded instruction bytes."""
    tool_bin = Path(compiler).parent
    tools = {name: (tool_bin / f'arm-none-eabi-{name}').resolve(strict=True)
             for name in ('as', 'ld', 'objcopy', 'nm', 'readelf')}
    source_data = source.read_bytes()
    (work / 'source.c').write_bytes(source_data)
    offset = routine.entry - ROM_BASE
    original = rom[offset:offset + routine.size]
    if offset < 0 or len(original) != routine.size:
        raise ValueError('Selected routine lies outside the ROM')
    if not all(item['candidate_helper_target_matches'] for item in inspect_calls(original, routine)):
        raise ValueError('An original call target does not match the selected routine')
    original_end = max([routine.size, *(literal.address - routine.entry + 4
                                        for literal in routine.literals)])
    original_section = rom[offset:offset + original_end]
    if not all(item['candidate_pool_address_matches'] and item['candidate_pool_value_matches']
               for item in inspect_literals(original, original_section, routine)):
        raise ValueError('An original literal pool does not match the selected routine')

    helper_targets = {}
    for call in routine.calls:
        if call.symbol in helper_targets and helper_targets[call.symbol] != call.target:
            raise ValueError(f'Conflicting helper addresses for {call.symbol}')
        helper_targets[call.symbol] = call.target
    declarations = ''.join(
        f'.global {symbol}\n.type {symbol}, %function\n.thumb_set {symbol}, 0x{target:08x}\n'
        for symbol, target in helper_targets.items())
    data_targets = {}
    for literal in routine.literals:
        if literal.symbol in data_targets and data_targets[literal.symbol] != literal.value:
            raise ValueError(f'Conflicting data addresses for {literal.symbol}')
        if literal.symbol in helper_targets:
            raise ValueError(f'Symbol used as both code and data: {literal.symbol}')
        data_targets[literal.symbol] = literal.value
    (work / 'helper.s').write_text('.syntax unified\n.thumb\n' + declarations, encoding='ascii')
    execute([compiler, *CPP_FLAGS, 'source.c', '-o', 'candidate.i'], work)
    execute([agbcc, *COMPILER_FLAGS, '-o', 'candidate.s', 'candidate.i'], work)
    execute([tools['as'], *ASSEMBLER_FLAGS, '-o', 'candidate.o', 'candidate.s'], work)
    execute([tools['as'], *ASSEMBLER_FLAGS, '-o', 'helper.o', 'helper.s'], work)
    definitions = [f'--defsym={symbol}=0x{value:08x}' for symbol, value in data_targets.items()]
    execute([tools['ld'], f'-Ttext=0x{routine.entry:08x}', f'--entry={routine.symbol}',
             *definitions, '-o', 'candidate.elf', 'candidate.o', 'helper.o'], work)
    require_symbols(execute([tools['nm'], '-S', '--defined-only', 'candidate.elf'], work), routine)
    if 'There are no relocations in this file.' not in execute(
            [tools['readelf'], '-rW', 'candidate.elf'], work):
        raise ValueError('The linked candidate still contains relocations')
    execute([tools['objcopy'], '-O', 'binary', '--only-section=.text',
             'candidate.elf', 'candidate.bin'], work)
    section = (work / 'candidate.bin').read_bytes()
    candidate = extract_function_text(section, routine)
    if (not all(item['candidate_pool_address_matches'] and item['candidate_pool_value_matches']
                for item in inspect_literals(candidate, section, routine))
            or not literal_padding_matches(original_section, section, routine)):
        raise ValueError('The linked candidate literal pool or alignment differs from the ROM')
    if source.read_bytes() != source_data:
        raise ValueError('A source changed during report generation')
    return candidate


def generate_report(rom, compiler, objdiff, source=ROOT / SOURCE, *, seed_data=None,
                    candidate_sources=None, agbcc=None):
    if len(rom) != ROM_SIZE or hashlib.sha256(rom).hexdigest() != ROM_SHA256:
        raise ValueError('The report requires the supported European ROM (SHA-256 mismatch)')
    if candidate_sources is not None and (seed_data is None or agbcc is None
                                           or set(candidate_sources) != set(ROUTINES)):
        raise ValueError('The EUR sample requires seeds, agbcc and all selected candidate sources')
    pilot_bytes = source.read_bytes()
    candidate_bytes = ({key: path.read_bytes() for key, path in candidate_sources.items()}
                       if candidate_sources is not None else {})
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
        if candidate_sources is not None:
            config['progress_categories'].append(
                {'id': SAMPLE_CATEGORY, 'name': 'EUR Thumb selected matching candidates'})
        (work / 'pilot.c').write_bytes(pilot_bytes)
        subprocess.run([compiler, *TARGET_FLAGS, '-c', 'pilot.c', '-o', 'candidate.o'],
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
            expected[unit_name] = (symbol, size, SOURCE.as_posix() if matched_source else None,
                                   category, None)
            code = rom[offset:offset + size]
            (work / 'reference.s').write_text(reference_assembly(code, symbol), encoding='utf-8')
            subprocess.run([compiler, *TARGET_FLAGS, '-c', 'reference.s', '-o', reference],
                           cwd=work, check=True)

        if candidate_sources is not None:
            spans = [(offset, offset + size) for offset, (size, _) in routines.items()]
            for key, routine in ROUTINES.items():
                offset, end = routine.entry - ROM_BASE, routine.entry - ROM_BASE + routine.size
                if offset < 0 or end > len(rom) or any(offset < stop and start < end
                                                        for start, stop in spans):
                    raise ValueError(f'The selected routine {key} overlaps another report unit')
                spans.append((offset, end))
                candidate_dir = work / f'candidate-{key}'
                candidate_dir.mkdir()
                candidate_source = candidate_dir / 'snapshot.c'
                candidate_source.write_bytes(candidate_bytes[key])
                candidate = build_linked_candidate(rom, compiler, agbcc,
                                                   candidate_source, routine, candidate_dir)
                original = rom[offset:end]
                reference = f'{routine.entry:08x}.o'
                base = f'{routine.entry:08x}-candidate.o'
                # objdiff cannot reliably read these linked ELFs. Reassemble the exact
                # linked instruction bytes in bounded, relocatable Thumb symbols.
                (work / 'reference.s').write_text(reference_assembly(original, routine.symbol), encoding='utf-8')
                subprocess.run([compiler, *TARGET_FLAGS, '-c', 'reference.s', '-o', reference],
                               cwd=work, check=True)
                (work / 'candidate.s').write_text(reference_assembly(candidate, routine.symbol), encoding='utf-8')
                subprocess.run([compiler, *TARGET_FLAGS, '-c', 'candidate.s', '-o', base],
                               cwd=work, check=True)
                unit_name = f'thumb-matched/{routine.entry:08x}'
                source_path = routine.source.relative_to(ROOT).as_posix()
                config['units'].append({
                    'name': unit_name, 'target_path': reference, 'base_path': base,
                    'metadata': {'source_path': source_path, 'progress_categories': [SAMPLE_CATEGORY]},
                })
                expected[unit_name] = (routine.symbol, routine.size, source_path, SAMPLE_CATEGORY,
                                       candidate == original)

        (work / 'objdiff.json').write_text(json.dumps(config), encoding='utf-8')
        report = json.loads(subprocess.check_output(
            [objdiff, 'report', 'generate', '-p', work], cwd=work, text=True))

    if source.read_bytes() != pilot_bytes or any(
            path.read_bytes() != candidate_bytes[key] for key, path in (candidate_sources or {}).items()):
        raise ValueError('A source changed during report generation')
    validate_report(report, expected)
    return report


def validate_report(report, expected):
    units = report.get('units', [])
    measures = report.get('measures', {})
    if (len(units) != len(expected) or {unit['name'] for unit in units} != set(expected)
            or int(measures.get('total_functions', 0)) != len(expected)
            or int(measures.get('total_code', 0)) != sum(item[1] for item in expected.values())
            or int(measures.get('matched_functions', 0)) != sum(
                int(unit.get('measures', {}).get('matched_functions', 0)) for unit in units)
            or int(measures.get('matched_code', 0)) != sum(
                int(unit.get('measures', {}).get('matched_code', 0)) for unit in units)):
        raise ValueError('objdiff totals differ from the selected Thumb routines')
    for unit in units:
        name = unit['name']
        symbol, size, source, category, exact = expected[name]
        functions = unit.get('functions', [])
        metadata = unit.get('metadata', {})
        counts = unit.get('measures', {})
        if (len(functions) != 1 or functions[0].get('name') != symbol
                or int(functions[0].get('size', 0)) != size
                or int(counts.get('total_code', 0)) != size
                or metadata.get('source_path') != source
                or metadata.get('progress_categories') != [category]
                or (exact is not None and (int(counts.get('matched_functions', 0)) != int(exact)
                                            or int(counts.get('matched_code', 0)) != (size if exact else 0)))
                or (source is None and (counts.get('matched_functions', 0)
                                        or int(counts.get('matched_code', 0))))):
            raise ValueError(f'Unexpected objdiff metadata or match count for {name}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path, help='Exact European FFTA ROM')
    parser.add_argument('--output', required=True, type=Path, help='Path to write the report JSON')
    parser.add_argument('--compiler', default='arm-none-eabi-gcc', help='ARM GCC executable')
    parser.add_argument('--objdiff', default='objdiff-cli', help='objdiff CLI executable')
    sample = parser.add_mutually_exclusive_group()
    sample.add_argument('--thumb-leaves', action='store_true',
                        help='Include verified reference-only Thumb leaf routines')
    sample.add_argument('--thumb-sample', action='store_true',
                        help='Include the leaf sample and selected linked EUR C candidates')
    parser.add_argument('--agbcc', help='Built agbcc executable for the selected EUR C candidates')
    parser.add_argument('--seeds', type=Path, default=ROOT / SEEDS_SOURCE,
                        help='Retained code-seed JSON for the Thumb leaf report')
    args = parser.parse_args()
    try:
        if args.rom.resolve() == args.output.resolve():
            raise ValueError('Report output must be separate from the ROM')
        seed_data = args.seeds.read_bytes() if args.thumb_leaves or args.thumb_sample else None
        sources = {key: routine.source for key, routine in ROUTINES.items()} if args.thumb_sample else None
        agbcc = executable(args.agbcc) if args.thumb_sample and args.agbcc else None
        if args.thumb_sample and agbcc is None:
            raise ValueError('--thumb-sample requires --agbcc')
        compiler, objdiff = executable(args.compiler), executable(args.objdiff)
        protected = {args.rom.resolve(), args.seeds.resolve(), Path(__file__).resolve(),
                     (ROOT / SOURCE).resolve(), (ROOT / 'scripts/bytematch_eur_leaves.py').resolve(),
                     (ROOT / 'scripts/match_eur_cancel_setter.py').resolve(),
                     Path(compiler).resolve(), Path(objdiff).resolve(),
                     *(routine.source.resolve() for routine in ROUTINES.values())}
        if agbcc is not None:
            protected.add(Path(agbcc).resolve())
            protected.update((Path(compiler).parent / f'arm-none-eabi-{name}').resolve()
                             for name in ('as', 'ld', 'objcopy', 'nm', 'readelf'))
        if args.output.resolve() in protected:
            raise ValueError('Report output must be separate from the ROM, source inputs and tools')
        report = generate_report(reference_rom(args.rom), compiler,
                                 objdiff, seed_data=seed_data,
                                 candidate_sources=sources, agbcc=agbcc)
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
