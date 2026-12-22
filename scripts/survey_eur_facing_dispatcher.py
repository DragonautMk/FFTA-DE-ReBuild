#!/usr/bin/env python3
"""Survey an independently written EUR facing dispatcher and its synthetic behavior.

A successful survey does not imply a byte match. The input ROM is only read, and
candidate code is inserted into a private emulator image in memory. The survey
also runs four original sprite helpers; other calls remain deterministic stubs,
so this is not a gameplay or port comparison.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from scripts.match_eur_cancel_setter import (  # noqa: E402
    ROM_SHA256, ROM_SIZE, thumb_bl_target, thumb_literal_target,
)

ENTRY = 0x0809BA84
CODE_END = 0x0809C0C0
END = 0x0809C0C4  # Includes the literal read by the final loop.
SYMBOL = 'ffta_eur_set_figure_facing_mode'
HARNESS = ROOT / 'scripts/eur_facing_differential.rs'
SOURCE = ROOT / 'matching/eur_cancel_facing.c'

HELPERS = {
    'ffta_eur_reset_figure': 0x0809B848,
    'ffta_eur_remove_sprite': 0x08022D44,
    'ffta_eur_apply_figure_animation': 0x0809ACF8,
    'ffta_eur_set_sprite_flags': 0x08022F54,
    'ffta_eur_set_sprite_mode': 0x08022F98,
    'ffta_eur_finish_sprite': 0x08022FD8,
    'ffta_eur_item_property': 0x080CE1EC,
    'ffta_eur_create_sprite': 0x08022788,
    'ffta_eur_set_sprite_palette': 0x08022FD4,
    'ffta_eur_effect_enable': 0x08022D78,
}
DATA = {
    'ffta_eur_extra_sprite_frames': 0x08398DE8,
    'ffta_eur_extra_sprite_other_frames': 0x08398DEA,
}
LITERALS = (
    (0x0809BAC2, 0x0809BACC, 0x0809BAD0),
    (0x0809BDFA, 0x0809BE04, 0x0809BE08),
    (0x0809BE7E, 0x0809BE88, 0x0809BE8C),
    (0x0809BEC8, 0x0809BED0, 0x0809BED4),
    (0x0809BF08, 0x0809BF10, 0x0809BF14),
    (0x0809BF48, 0x0809BF50, 0x0809BF54),
    (0x0809BFE4, 0x0809C034, 0x08398DEA),
    (0x0809C068, 0x0809C0C0, 0x08398DE8),
)
TABLES = (
    (0x0809BAD0, (0x0809BB06, 0x0809BC30, 0x0809BC90, 0x0809BD1E,
                  0x0809BCF0, 0x0809BD4C, 0x0809BDCA, 0x0809BDCA,
                  0x0809BDCA, 0x0809BB06, 0x0809BB00, 0x0809BBAE)),
    (0x0809BE08, (0x0809BE54, 0x0809BE54, 0x0809BE54, 0x0809BE54,
                  0x0809BE54, 0x0809BE54, 0x0809BE54, 0x0809BE58,
                  0x0809BE54, 0x0809BE64, 0x0809BE64, 0x0809BE64,
                  0x0809BE5C, 0x0809BE5C, 0x0809BE58, 0x0809BE64,
                  0x0809BE6C, 0x0809BE68, 0x0809BE60)),
    (0x0809BE8C, (0x0809BEBC, 0x0809BEFC, 0x0809BF3C, 0x0809BFBC,
                  0x0809BFBC, 0x0809BFBC, 0x0809BF7C, 0x0809BF8E,
                  0x0809BF9E, 0x0809BF9E, 0x0809BFA4, 0x0809BFA8)),
    (0x0809BED4, (0x0809BEE8, 0x0809BEEC, 0x0809BEF0, 0x0809BF70, 0x0809BEF4)),
    (0x0809BF14, (0x0809BF28, 0x0809BF2C, 0x0809BF30, 0x0809BF70, 0x0809BF34)),
    (0x0809BF54, (0x0809BF68, 0x0809BF6C, 0x0809BF70, 0x0809BF70, 0x0809BF74)),
)
CALLS = (
    (0x0809BB02, 0x0809B848), (0x0809BB20, 0x08022D44),
    (0x0809BB38, 0x0809ACF8), (0x0809BB44, 0x08022F54),
    (0x0809BB58, 0x08022F54), (0x0809BB80, 0x08022F98),
    (0x0809BB8C, 0x08022F54), (0x0809BBA0, 0x08022F54),
    (0x0809BBC8, 0x08022D44), (0x0809BC02, 0x0809ACF8),
    (0x0809BC0E, 0x08022F54), (0x0809BC22, 0x08022F54),
    (0x0809BC4A, 0x08022D44), (0x0809BC62, 0x0809ACF8),
    (0x0809BC6E, 0x08022F54), (0x0809BC82, 0x08022F54),
    (0x0809BCAA, 0x08022D44), (0x0809BCC2, 0x0809ACF8),
    (0x0809BCCE, 0x08022F54), (0x0809BCE2, 0x08022F54),
    (0x0809BD06, 0x08022D44), (0x0809BD34, 0x08022D44),
    (0x0809BD66, 0x08022D44), (0x0809BD88, 0x0809ACF8),
    (0x0809BD94, 0x08022F54), (0x0809BDA8, 0x08022F54),
    (0x0809BDB6, 0x08022FD8), (0x0809BDC4, 0x0809ACF8),
    (0x0809BDD8, 0x080CE1EC), (0x0809BDE2, 0x080CE1EC),
    (0x0809BDEC, 0x080CE1EC), (0x0809BFCA, 0x0809ACF8),
    (0x0809BFF4, 0x08022788), (0x0809C024, 0x08022FD4),
    (0x0809C07A, 0x08022788), (0x0809C09A, 0x08022D78),
    (0x0809C0A6, 0x08022FD4),
)
CODE_SPANS = (
    (ENTRY, 0x0809BACC), (0x0809BB00, 0x0809BE04),
    (0x0809BE54, 0x0809BE88), (0x0809BEBC, 0x0809BED0),
    (0x0809BEE8, 0x0809BF10), (0x0809BF28, 0x0809BF50),
    (0x0809BF68, 0x0809C034), (0x0809C038, CODE_END),
)
MUTATIONS = (
    ('case_1_animation', ((b'ffta_eur_apply_figure_animation(figure, 4, facing, 1);',
                           b'ffta_eur_apply_figure_animation(figure, 5, facing, 1);'),
                          (b'ffta_eur_apply_figure_animation(figure, 4, (int)shifted_facing >> 24, 1);',
                           b'ffta_eur_apply_figure_animation(figure, 5, (int)shifted_facing >> 24, 1);'))),
    ('item_category_animation', ((b'case 1: animation = 80; break;',
                                  b'case 1: animation = 81; break;'),
                                 (b'case 1: work.animation = 80; break;',
                                  b'case 1: work.animation = 81; break;'))),
)

GETTER_LOAD = 0x080CE204
GETTER_POOL = 0x080CE210
GETTER_TABLE = 0x080CE214
GETTER_RETURN = 0x080CE340
GETTER_FIELDS = ((3, 0x080CE26C, 'byte', 8),
                 (8, 0x080CE280, 'byte', 13),
                 (9, 0x080CE284, 'halfword', 14))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def mutate_source(source, name, alternatives):
    matches = [(previous, changed) for previous, changed in alternatives
               if source.count(previous) == 1]
    if len(matches) != 1 or sum(source.count(previous) for previous, _ in alternatives) != 1:
        raise ValueError(f'Negative-control source pattern is ambiguous: {name}')
    previous, changed = matches[0]
    return source.replace(previous, changed, 1)


def inspect_item_getter(image):
    """Verify the getter fields whose widths bound the synthetic item cases."""
    def data(address, size):
        offset = address - 0x08000000
        if offset < 0 or offset + size > len(image):
            raise ValueError(f'Getter address 0x{address:08X} lies outside the image')
        return image[offset:offset + size]

    def halfword(address):
        return int.from_bytes(data(address, 2), 'little')

    if (thumb_literal_target(data(GETTER_LOAD, 2), 0, GETTER_LOAD) != GETTER_POOL
            or int.from_bytes(data(GETTER_POOL, 4), 'little') != GETTER_TABLE):
        raise ValueError('Item getter jump-table literal differs from the selected layout')
    fields = []
    for selector, target, width, offset in GETTER_FIELDS:
        if int.from_bytes(data(GETTER_TABLE + 4 * selector, 4), 'little') != target:
            raise ValueError(f'Item getter selector {selector} has an unexpected target')
        opcode = halfword(target)
        expected = 0x7800 if width == 'byte' else 0x8800
        stride = 1 if width == 'byte' else 2
        if (opcode & 0xF800 != expected or opcode & 7 != 0 or (opcode >> 3) & 7 != 4
                or ((opcode >> 6) & 31) * stride != offset):
            raise ValueError(f'Item getter selector {selector} has an unexpected field load')
        branch = halfword(target + 2)
        if branch & 0xF800 != 0xE000:
            raise ValueError(f'Item getter selector {selector} has no expected return branch')
        displacement = branch & 0x7FF
        if displacement & 0x400:
            displacement -= 0x800
        if target + 6 + displacement * 2 != GETTER_RETURN:
            raise ValueError(f'Item getter selector {selector} has an unexpected return target')
        fields.append({'selector': selector, 'width': width, 'record_offset': offset})
    # pop {r4, r5}; pop {r1}; bx r1: the shared return does not change r0.
    if tuple(halfword(GETTER_RETURN + 2 * index) for index in range(3)) != (0xBC30, 0xBC02, 0x4708):
        raise ValueError('Item getter return epilogue has changed')
    return fields


def inspect_original(image):
    """Check every declared pool, table target and direct call in the selected span."""
    def data(address, size):
        offset = address - 0x08000000
        if offset < 0 or offset + size > len(image):
            raise ValueError(f'Original address 0x{address:08X} lies outside the image')
        return image[offset:offset + size]

    def word(address):
        return int.from_bytes(data(address, 4), 'little')

    for load, address, value in LITERALS:
        if thumb_literal_target(data(load, 2), 0, load) != address or word(address) != value:
            raise ValueError(f'Original literal at 0x{address:08X} differs from the selected layout')
    for address, expected in TABLES:
        if tuple(word(address + index * 4) for index in range(len(expected))) != expected:
            raise ValueError(f'Original jump table at 0x{address:08X} differs from the selected layout')
    found = []
    for start, end in CODE_SPANS:
        for address in range(start, end - 2, 2):
            try:
                target = thumb_bl_target(data(address, 4), 0, address)
            except ValueError:
                continue
            found.append((address, target))
    if tuple(found) != CALLS:
        raise ValueError('Original direct-call inventory differs from the selected layout')
    return {'code_bytes': CODE_END - ENTRY, 'trailing_literal_bytes': END - CODE_END,
            'jump_tables': len(TABLES), 'table_entries': sum(len(entries) for _, entries in TABLES),
            'literal_loads': len(LITERALS), 'direct_calls': len(CALLS),
            'unique_direct_targets': len(set(target for _, target in CALLS))}


def execute(command, cwd):
    result = subprocess.run([str(value) for value in command], cwd=cwd,
                            capture_output=True, text=True, env=dict(os.environ, LC_ALL='C'))
    if result.returncode:
        raise ValueError(f'{Path(command[0]).name} failed: {result.stderr.strip()[:3000]}')
    return result


def compile_candidate(source, work, compiler, tools):
    (work / 'candidate.c').write_bytes(source)
    execute([tools['gcc'], '-E', '-P', '-ffreestanding', '-x', 'c',
             'candidate.c', '-o', 'candidate.i'], work)
    execute([compiler, '-mthumb-interwork', '-O2', '-fhex-asm', '-fprologue-bugfix',
             '-o', 'candidate.s', 'candidate.i'], work)
    execute([tools['as'], '-mcpu=arm7tdmi', '-o', 'candidate.o', 'candidate.s'], work)
    definitions = [f'--defsym={name}=0x{address:08x}' for name, address in DATA.items()]
    execute([tools['ld'], f'-Ttext=0x{ENTRY:08x}', f'--entry={SYMBOL}', *definitions,
             '-o', 'candidate.elf', 'candidate.o', 'helper.o'], work)
    symbols = execute([tools['nm'], '-S', '--defined-only', 'candidate.elf'], work).stdout
    lines = [line.split() for line in symbols.splitlines() if line.split() and line.split()[-1] == SYMBOL]
    if len(lines) != 1 or len(lines[0]) != 4 or int(lines[0][0], 16) != ENTRY or lines[0][2] != 'T':
        raise ValueError('Linked candidate function address or symbol is invalid')
    size = int(lines[0][1], 16)
    relocations = execute([tools['readelf'], '-rW', 'candidate.elf'], work).stdout
    if 'There are no relocations in this file.' not in relocations:
        raise ValueError('The linked candidate still contains relocations')
    execute([tools['objcopy'], '-O', 'binary', '--only-section=.text', 'candidate.elf', 'candidate.bin'], work)
    candidate = (work / 'candidate.bin').read_bytes()
    if not candidate or len(candidate) > END - ENTRY or size != len(candidate):
        raise ValueError('Candidate text exceeds the selected span or differs from its linked symbol')
    return candidate


def run_harness(work, rom, truncate_item_sprite=False, real_sprite_helpers=False,
                mutate_sprite_helper=None):
    command = [work / 'facing-differential', rom, 'candidate.bin']
    if truncate_item_sprite:
        command.append('--truncate-item-sprite')
    if real_sprite_helpers:
        command.append('--real-sprite-helpers')
    if mutate_sprite_helper is not None:
        if mutate_sprite_helper not in {'flags', 'mode', 'palette', 'finish'}:
            raise ValueError('Unknown sprite-helper mutation')
        command.append(f'--mutate-sprite-{mutate_sprite_helper}')
    result = execute(command, work)
    report = json.loads(result.stdout)
    if (report.get('status') != 'PASS' or report.get('cases') != 14660
            or report.get('real_sprite_helpers') is not real_sprite_helpers):
        raise ValueError('The synthetic harness returned an unexpected result')
    if real_sprite_helpers:
        calls = report.get('real_helper_calls', {})
        if set(calls) != {'flags', 'mode', 'palette', 'finish'} or any(calls[name] <= 0 for name in calls):
            raise ValueError('The synthetic cases did not exercise all four real sprite helpers')
    return report, result.stderr


def survey(rom, source, compiler, tool_bin, rustc, rlib):
    tools = {name: (tool_bin / f'arm-none-eabi-{name}').resolve(strict=True)
             for name in ('gcc', 'as', 'ld', 'objcopy', 'nm', 'readelf')}
    inputs = {'rom': rom, 'source': source, 'compiler': compiler, 'rustc': rustc,
              'gba_core_rlib': rlib, 'harness': HARNESS, **tools}
    before = {name: digest(path.read_bytes()) for name, path in inputs.items()}
    image = rom.read_bytes()
    if len(image) != ROM_SIZE or digest(image) != ROM_SHA256:
        raise ValueError('The selected EUR ROM size or SHA-256 does not match')
    layout = inspect_original(image)
    getter_fields = inspect_item_getter(image)
    original = image[ENTRY - 0x08000000:END - 0x08000000]
    source_data = source.read_bytes()
    rust_version = execute([rustc, '--version'], Path.cwd()).stdout.strip()
    compiler_result = subprocess.run([str(compiler), '-version'], input='', capture_output=True,
                                     text=True, check=True, cwd=Path.cwd())
    compiler_version = next((line for line in compiler_result.stderr.splitlines()
                             if line.startswith('GNU C version ')), None)
    if not compiler_version:
        raise ValueError('Could not identify the agbcc compiler version')

    with tempfile.TemporaryDirectory(prefix='ffta-facing-survey-', dir=Path.cwd()) as temp:
        work = Path(temp)
        helper = '.syntax unified\n.thumb\n' + ''.join(
            f'.global {name}\n.type {name}, %function\n.thumb_set {name}, 0x{address:08x}\n'
            for name, address in HELPERS.items())
        (work / 'helper.s').write_text(helper, encoding='ascii')
        execute([tools['as'], '-mcpu=arm7tdmi', '-o', 'helper.o', 'helper.s'], work)
        execute([rustc, '--edition=2021', '-O', HARNESS, '--extern', f'gba_core={rlib}',
                 '-L', f'dependency={rlib.parent}', '-o', 'facing-differential'], work)
        candidate = compile_candidate(source_data, work, compiler, tools)
        baseline, diagnostic = run_harness(work, rom)
        if not baseline.get('equivalent_in_cases') or baseline.get('mismatches') != 0:
            raise ValueError(f'Candidate differs in synthetic cases: {diagnostic[:2000]}')
        truncated, _ = run_harness(work, rom, truncate_item_sprite=True)
        if truncated.get('equivalent_in_cases') or truncated.get('mismatches', 0) <= 0:
            raise ValueError('The truncated getter-stub negative control was not detected')
        controls = [{'mutation': 'getter_9_truncation', 'kind': 'stub',
                     'mismatches': truncated['mismatches']}]
        for name, alternatives in MUTATIONS:
            compile_candidate(mutate_source(source_data, name, alternatives), work, compiler, tools)
            result, _ = run_harness(work, rom)
            if result.get('equivalent_in_cases') or result.get('mismatches', 0) <= 0:
                raise ValueError(f'Negative control was not detected: {name}')
            controls.append({'mutation': name, 'kind': 'source', 'mismatches': result['mismatches']})
        # Restore the selected candidate after the source mutations. Execute only
        # the four matched leaves from ROM; all other helpers remain stubs.
        (work / 'candidate.bin').write_bytes(candidate)
        real_helpers, diagnostic = run_harness(work, rom, real_sprite_helpers=True)
        if not real_helpers.get('equivalent_in_cases') or real_helpers.get('mismatches') != 0:
            raise ValueError(f'Candidate differs with real sprite helpers: {diagnostic[:2000]}')
        helper_controls = []
        for name in ('flags', 'mode', 'palette', 'finish'):
            mutated_helper, _ = run_harness(work, rom, real_sprite_helpers=True, mutate_sprite_helper=name)
            if mutated_helper.get('equivalent_in_cases') or mutated_helper.get('mismatches', 0) <= 0:
                raise ValueError(f'The real sprite-{name} helper negative control was not detected')
            helper_controls.append({'mutation': f'sprite_{name}', 'kind': 'helper',
                                    'mismatches': mutated_helper['mismatches']})

    if any(digest(path.read_bytes()) != before[name] for name, path in inputs.items()):
        raise ValueError('An input or tool changed during the survey')
    difference = next((i for i, (a, b) in enumerate(zip(original, candidate)) if a != b), None)
    if difference is None and len(original) != len(candidate):
        difference = min(len(original), len(candidate))
    return {
        'schema': 1,
        'status': 'PASS',
        'scope': 'layout and synthetic execution survey; not a byte match unless exact is true',
        'rom_sha256': ROM_SHA256,
        'source_sha256': before['source'],
        'original_layout': layout,
        'item_getter_fields': getter_fields,
        'byte_comparison': {'entry': f'0x{ENTRY:08X}', 'original_span_bytes': len(original),
                            'candidate_text_bytes': len(candidate), 'first_differing_offset': difference,
                            'same_position_bytes': sum(a == b for a, b in zip(original, candidate)),
                            'exact': original == candidate, 'original_span_sha256': digest(original),
                            'candidate_sha256': digest(candidate)},
        'synthetic': {'cases': baseline['cases'], 'mismatches': baseline['mismatches'],
                      'helper_model': 'deterministic stubs', 'negative_controls': controls},
        'real_sprite_helpers': {
            'cases': real_helpers['cases'], 'mismatches': real_helpers['mismatches'],
            'calls': real_helpers['real_helper_calls'],
            'other_helper_model': 'deterministic stubs',
            'negative_controls': helper_controls,
        },
        'compiler_version': compiler_version,
        'rustc_version': rust_version,
        'input_sha256': {name: value for name, value in before.items() if name not in ('rom', 'source')},
        'limitations': ['Other external helper effects, gameplay, port behavior and other regions are not proven.'],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path)
    parser.add_argument('--compiler', required=True, type=Path, help='Built agbcc executable')
    parser.add_argument('--tool-bin', required=True, type=Path, help='ARM GCC/binutils bin directory')
    parser.add_argument('--rustc', required=True, type=Path, help='rustc compatible with the supplied rlib')
    parser.add_argument('--gba-core-rlib', required=True, type=Path, help='Existing gba-core rlib with dependencies beside it')
    parser.add_argument('--source', type=Path, default=SOURCE)
    parser.add_argument('--output', type=Path, help='Write a JSON receipt after the survey passes')
    args = parser.parse_args()
    try:
        rom, source, compiler, tool_bin, rustc, rlib = (
            path.resolve(strict=True) for path in
            (args.rom, args.source, args.compiler, args.tool_bin, args.rustc, args.gba_core_rlib))
        if args.output is not None:
            output = args.output.resolve()
            protected = {rom, source, compiler, rustc, rlib, HARNESS.resolve(), Path(__file__).resolve()}
            protected.update((tool_bin / f'arm-none-eabi-{name}').resolve()
                             for name in ('gcc', 'as', 'ld', 'objcopy', 'nm', 'readelf'))
            if output in protected:
                raise ValueError('Receipt path must not overwrite an input or a tool')
        report = survey(rom, source, compiler, tool_bin, rustc, rlib)
        rendered = json.dumps(report, indent=2, sort_keys=True) + '\n'
        print(rendered, end='')
        if args.output is not None:
            output.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', dir=output.parent,
                                             prefix='.facing-survey-', delete=False) as file:
                temporary = Path(file.name)
                try:
                    file.write(rendered)
                except BaseException:
                    temporary.unlink(missing_ok=True)
                    raise
            try:
                temporary.replace(output)
            finally:
                temporary.unlink(missing_ok=True)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(2, f'Facing survey failed: {error}\n')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
