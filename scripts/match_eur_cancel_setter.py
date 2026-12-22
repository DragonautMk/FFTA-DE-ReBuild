#!/usr/bin/env python3
"""Compile and compare selected EUR cancellation-related routines locally."""

import argparse
from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
from typing import Optional


ROOT = Path(__file__).resolve().parents[1]
ROM_SHA256 = '8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632'
ROM_SIZE = 16 * 1024 * 1024
CPP_FLAGS = ('-E', '-P', '-ffreestanding', '-x', 'c')
COMPILER_FLAGS = ('-mthumb-interwork', '-O2', '-fhex-asm', '-fprologue-bugfix')
ASSEMBLER_FLAGS = ('-mcpu=arm7tdmi',)


@dataclass(frozen=True)
class Call:
    site: int
    target: int
    symbol: str


@dataclass(frozen=True)
class Literal:
    load_site: int
    address: int
    value: int
    symbol: str


@dataclass(frozen=True)
class Routine:
    source: Path
    entry: int
    size: int
    call_site: Optional[int]
    helper: Optional[int]
    symbol: str
    helper_symbol: Optional[str]
    additional_calls: tuple[Call, ...] = ()
    literals: tuple[Literal, ...] = ()
    symbol_size: Optional[int] = None

    @property
    def calls(self):
        if self.call_site is None:
            if self.helper is not None or self.helper_symbol is not None:
                raise ValueError('A routine without a first call cannot name its helper')
            return self.additional_calls
        if self.helper is None or self.helper_symbol is None:
            raise ValueError('A routine call requires a helper address and symbol')
        return (Call(self.call_site, self.helper, self.helper_symbol), *self.additional_calls)


ROUTINES = {
    'setter': Routine(ROOT / 'matching/eur_cancel_setter.c', 0x0809D580, 56,
                      0x0809D59E, 0x0809D334, 'ffta_eur_set_figure_grid_position',
                      'ffta_eur_figure_height'),
    'height': Routine(ROOT / 'matching/eur_cancel_height.c', 0x0809D334, 20,
                      0x0809D340, 0x08135858, 'ffta_eur_figure_height',
                      'ffta_eur_unit_position_value'),
    'terrain': Routine(ROOT / 'matching/eur_cancel_terrain.c', 0x08135858, 70,
                       0x0813586C, 0x0801DD88, 'ffta_eur_unit_position_value',
                       'ffta_eur_map_position_value',
                       (Call(0x08135878, 0x0801DE78, 'ffta_eur_map_position_flags'),)),
    'map-value': Routine(ROOT / 'matching/eur_map_position_value.c', 0x0801DD88, 26,
                         None, None, 'ffta_eur_map_position_value', None,
                         literals=(Literal(0x0801DD8E, 0x0801DDA4, 0x02007F10,
                                           'ffta_eur_map_context'),), symbol_size=32),
    'map-flags': Routine(ROOT / 'matching/eur_map_position_flags.c', 0x0801DE78, 26,
                         None, None, 'ffta_eur_map_position_flags', None,
                         literals=(Literal(0x0801DE7E, 0x0801DE94, 0x02007F10,
                                           'ffta_eur_map_context'),), symbol_size=32),
    'sprite-flags': Routine(ROOT / 'matching/eur_sprite_flags.c', 0x08022F54, 18,
                            None, None, 'ffta_eur_set_sprite_flags', None),
    'sprite-mode': Routine(ROOT / 'matching/eur_sprite_mode.c', 0x08022F98, 20,
                           None, None, 'ffta_eur_set_sprite_mode', None),
    'sprite-palette': Routine(ROOT / 'matching/eur_sprite_palette.c', 0x08022FD4, 4,
                              None, None, 'ffta_eur_set_sprite_palette', None),
    'sprite-finish': Routine(ROOT / 'matching/eur_sprite_finish.c', 0x08022FD8, 16,
                             None, None, 'ffta_eur_finish_sprite', None,
                             literals=(Literal(0x08022FDA, 0x08022FE8, 0xFFFDFF7F,
                                               'ffta_eur_finish_sprite_mask'),), symbol_size=20),
    'animation': Routine(
        ROOT / 'matching/eur_cancel_animation.c', 0x0809ACF8, 292,
        0x0809AD0E, 0x080221C4, 'ffta_eur_apply_figure_animation',
        'ffta_eur_animation_frame',
        (Call(0x0809AD38, 0x080D1728, 'ffta_eur_unit_animation_variant'),
         Call(0x0809AD70, 0x080CCC48, 'ffta_eur_unit_job_flags'),
         Call(0x0809ADA2, 0x08022788, 'ffta_eur_create_sprite'),
         Call(0x0809ADC4, 0x0809DC88, 'ffta_eur_set_figure_flags'),
         Call(0x0809ADDC, 0x0809DC88, 'ffta_eur_set_figure_flags'),
         Call(0x0809ADE4, 0x08022F08, 'ffta_eur_bind_sprite'),
         Call(0x0809ADF0, 0x08022D0C, 'ffta_eur_create_effect'),
         Call(0x0809ADFC, 0x08022DF4, 'ffta_eur_init_effect'),
         Call(0x0809AE04, 0x08022DA8, 'ffta_eur_effect_mode'),
         Call(0x0809AE0C, 0x08022D78, 'ffta_eur_effect_enable'))),
}


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def thumb_bl_target(code, offset, address):
    """Decode an ARMv4T Thumb BL pair; reject other instruction pairs."""
    if offset < 0 or offset + 4 > len(code) or address & 1:
        raise ValueError('Thumb BL lies outside the selected code')
    high = int.from_bytes(code[offset:offset + 2], 'little')
    low = int.from_bytes(code[offset + 2:offset + 4], 'little')
    if high & 0xF800 != 0xF000 or low & 0xF800 != 0xF800:
        raise ValueError('Expected a Thumb BL instruction pair')
    displacement = high & 0x07FF
    if displacement & 0x0400:
        displacement -= 0x0800
    return address + 4 + (displacement << 12) + ((low & 0x07FF) << 1)


def thumb_literal_target(code, offset, address):
    """Decode the address used by a Thumb PC-relative word load."""
    if offset < 0 or offset & 1 or offset + 2 > len(code) or address & 1:
        raise ValueError('Thumb literal load lies outside the selected code')
    instruction = int.from_bytes(code[offset:offset + 2], 'little')
    if instruction & 0xF800 != 0x4800:
        raise ValueError('Expected a Thumb PC-relative word load')
    return ((address + 4) & ~3) + 4 * (instruction & 0xFF)


def first_difference(expected, actual):
    for index, (left, right) in enumerate(zip(expected, actual)):
        if left != right:
            return index
    return min(len(expected), len(actual)) if len(expected) != len(actual) else None


def extract_function_text(section, routine):
    """Accept the selected code, its declared pools and bounded alignment."""
    if routine.entry & 1 or routine.size <= 0 or routine.size & 1:
        raise ValueError('Selected Thumb boundary is not halfword aligned')
    if routine.literals:
        cursor = routine.size
        for literal in sorted(routine.literals, key=lambda item: item.address):
            offset = literal.address - routine.entry
            gap = section[cursor:offset]
            expected_gap = (-(routine.entry + cursor)) & 3
            if (literal.address & 3 or offset < cursor or offset + 4 > len(section)
                    or len(gap) != expected_gap or gap not in (b'', b'\x00\x00', b'\xc0\x46')):
                raise ValueError('Linked literal pool or its alignment is outside the selected boundary')
            cursor = offset + 4
        if len(section) != cursor:
            raise ValueError('Linked text extends beyond the declared literal pool')
        return section[:routine.size]
    max_padding = (-(routine.entry + routine.size)) & 3
    padding = section[routine.size:]
    if (len(section) < routine.size or len(padding) > max_padding
            or padding not in (b'', b'\xc0\x46')):
        raise ValueError('Linked text extends beyond the selected function and alignment')
    return section[:routine.size]


def inspect_calls(code, routine):
    calls = []
    for call in routine.calls:
        helper_matches = False
        try:
            helper_matches = (thumb_bl_target(code, call.site - routine.entry,
                                              call.site) == call.target)
        except ValueError:
            pass
        calls.append({'call_site': f'0x{call.site:08X}',
                      'helper_target': f'0x{call.target:08X}',
                      'candidate_helper_target_matches': helper_matches})
    return calls


def require_call_free_leaf(code, routine):
    """Reject undeclared BL instructions in routines treated as call-free leaves."""
    if routine.calls:
        return
    for offset in range(0, len(code) - 2, 2):
        try:
            thumb_bl_target(code, offset, routine.entry + offset)
        except ValueError:
            continue
        raise ValueError(f'Undeclared Thumb call in leaf at 0x{routine.entry + offset:08X}')


def inspect_literals(code, section, routine):
    literals = []
    for literal in routine.literals:
        address_matches = False
        try:
            address_matches = (thumb_literal_target(code, literal.load_site - routine.entry,
                                                    literal.load_site) == literal.address)
        except ValueError:
            pass
        offset = literal.address - routine.entry
        data = section[offset:offset + 4] if 0 <= offset <= len(section) - 4 else b''
        literals.append({'load_site': f'0x{literal.load_site:08X}',
                         'pool_address': f'0x{literal.address:08X}',
                         'expected_value': f'0x{literal.value:08X}',
                         'candidate_pool_address_matches': address_matches,
                         'candidate_pool_value_matches': len(data) == 4 and
                             int.from_bytes(data, 'little') == literal.value})
    return literals


def literal_padding_matches(original_section, candidate_section, routine):
    cursor = routine.size
    for literal in sorted(routine.literals, key=lambda item: item.address):
        offset = literal.address - routine.entry
        if original_section[cursor:offset] != candidate_section[cursor:offset]:
            return False
        cursor = offset + 4
    return True


def require_symbols(text, routine=ROUTINES['setter']):
    symbols = {}
    dependencies = [(call.symbol, call.target) for call in routine.calls]
    dependencies += [(literal.symbol, literal.value) for literal in routine.literals]
    wanted = {routine.symbol, *(symbol for symbol, _ in dependencies)}
    for line in text.splitlines():
        fields = line.split()
        if fields and fields[-1] in wanted:
            symbols[fields[-1]] = fields
    target = symbols.get(routine.symbol, [])
    expected_size = routine.size if routine.symbol_size is None else routine.symbol_size
    if (len(target) != 4 or int(target[0], 16) != routine.entry
            or int(target[1], 16) != expected_size or target[2].lower() != 't'):
        raise ValueError('Linked function address or extent differs from the selected boundary')
    for symbol, address in dependencies:
        helper = symbols.get(symbol, [])
        if (len(helper) != 3 or int(helper[0], 16) != address or helper[1].lower() != 'a'):
            raise ValueError(f'The linked symbol {symbol} has an unexpected address')


def execute(command, cwd):
    env = dict(os.environ, LC_ALL='C')
    result = subprocess.run([str(value) for value in command], cwd=cwd, env=env,
                            capture_output=True, text=True)
    if result.returncode:
        raise ValueError(f'{Path(command[0]).name} failed: {result.stderr.strip()[:2000]}')
    return result.stdout


def compare(rom_path, source, compiler, tool_bin, routine=ROUTINES['setter']):
    tools = {name: (tool_bin / f'arm-none-eabi-{name}').resolve(strict=True)
             for name in ('gcc', 'as', 'ld', 'objcopy', 'nm', 'readelf')}
    source_data = source.read_bytes()
    identities = {'compiler': sha256(compiler.read_bytes()),
                  **{name: sha256(path.read_bytes()) for name, path in tools.items()}}
    rom = rom_path.read_bytes()
    if len(rom) != ROM_SIZE or sha256(rom) != ROM_SHA256:
        raise ValueError('The selected EUR ROM size or SHA-256 does not match')
    original = rom[routine.entry - 0x08000000:routine.entry - 0x08000000 + routine.size]
    require_call_free_leaf(original, routine)
    for call in routine.calls:
        if thumb_bl_target(original, call.site - routine.entry, call.site) != call.target:
            raise ValueError(f'The original call at 0x{call.site:08X} has an unexpected target')
    for literal in routine.literals:
        if (thumb_literal_target(original, literal.load_site - routine.entry, literal.load_site)
                != literal.address):
            raise ValueError(f'The original literal load at 0x{literal.load_site:08X} has an unexpected target')
        offset = literal.address - 0x08000000
        if offset < 0 or offset + 4 > len(rom) or int.from_bytes(rom[offset:offset + 4], 'little') != literal.value:
            raise ValueError(f'The original literal at 0x{literal.address:08X} has an unexpected value')

    with tempfile.TemporaryDirectory(prefix='ffta-match-', dir=Path.cwd()) as temp:
        work = Path(temp)
        (work / 'source.c').write_bytes(source_data)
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
        execute([tools['gcc'], *CPP_FLAGS, 'source.c', '-o', 'candidate.i'], work)
        execute([compiler, *COMPILER_FLAGS, '-o', 'candidate.s', 'candidate.i'], work)
        execute([tools['as'], *ASSEMBLER_FLAGS, '-o', 'candidate.o', 'candidate.s'], work)
        execute([tools['as'], *ASSEMBLER_FLAGS, '-o', 'helper.o', 'helper.s'], work)
        definitions = [f'--defsym={symbol}=0x{target:08x}' for symbol, target in data_targets.items()]
        execute([tools['ld'], f'-Ttext=0x{routine.entry:08x}', f'--entry={routine.symbol}',
                 *definitions, '-o', 'candidate.elf', 'candidate.o', 'helper.o'], work)
        require_symbols(execute([tools['nm'], '-S', '--defined-only', 'candidate.elf'], work), routine)
        relocations = execute([tools['readelf'], '-rW', 'candidate.elf'], work)
        if 'There are no relocations in this file.' not in relocations:
            raise ValueError('The linked candidate still contains relocations')
        execute([tools['objcopy'], '-O', 'binary', '--only-section=.text',
                 'candidate.elf', 'candidate.bin'], work)
        section = (work / 'candidate.bin').read_bytes()
        candidate = extract_function_text(section, routine)
        version = subprocess.run([str(compiler), '-version'], cwd=work, input='',
                                 capture_output=True, text=True, check=True)
        compiler_version = next((line for line in version.stderr.splitlines()
                                 if line.startswith('GNU C version ')), None)
        if compiler_version is None:
            raise ValueError('Could not identify the agbcc compiler version')

    if source.read_bytes() != source_data or sha256(compiler.read_bytes()) != identities['compiler']:
        raise ValueError('The source or compiler changed during comparison')
    if any(sha256(path.read_bytes()) != identities[name] for name, path in tools.items()):
        raise ValueError('An ARM build tool changed during comparison')

    difference = first_difference(original, candidate)
    require_call_free_leaf(candidate, routine)
    calls = inspect_calls(candidate, routine)
    literals = inspect_literals(candidate, section, routine)
    original_section = rom[routine.entry - 0x08000000:routine.entry - 0x08000000 + len(section)]
    padding_matches = literal_padding_matches(original_section, section, routine)
    matched = (difference is None and all(call['candidate_helper_target_matches'] for call in calls)
               and all(literal['candidate_pool_address_matches'] and literal['candidate_pool_value_matches']
                       for literal in literals) and padding_matches)
    return {
        'schema': 1,
        'status': 'PASS' if matched else 'FAIL',
        'scope': 'one EUR function; not a gameplay or full cancellation proof',
        'rom_sha256': ROM_SHA256,
        'source_sha256': sha256(source_data),
        'entry': f'0x{routine.entry:08X}',
        'size': routine.size,
        'candidate_size': len(candidate),
        'linked_text_size': len(section),
        'symbol_size': routine.size if routine.symbol_size is None else routine.symbol_size,
        'first_differing_offset': difference,
        'original_span_sha256': sha256(original),
        'candidate_sha256': sha256(candidate),
        'call_site': f'0x{routine.call_site:08X}' if routine.call_site is not None else None,
        'helper_target': f'0x{routine.helper:08X}' if routine.helper is not None else None,
        'candidate_helper_target_matches': (all(call['candidate_helper_target_matches'] for call in calls)
                                            if calls else None),
        'calls': calls,
        'literals': literals,
        'literal_padding_matches_original': padding_matches if literals else None,
        'compiler_version': compiler_version,
        'compiler_sha256': identities['compiler'],
        'tool_sha256': {name: identities[name] for name in tools},
        'preprocessor_flags': list(CPP_FLAGS),
        'compiler_flags': list(COMPILER_FLAGS),
        'assembler_flags': list(ASSEMBLER_FLAGS),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path)
    parser.add_argument('--compiler', required=True, type=Path, help='Built agbcc executable')
    parser.add_argument('--tool-bin', required=True, type=Path, help='ARM GCC/binutils bin directory')
    parser.add_argument('--routine', choices=ROUTINES, default='setter')
    parser.add_argument('--source', type=Path, help='Override the selected source for comparison')
    parser.add_argument('--output', type=Path, help='Write a JSON receipt only after an exact match')
    args = parser.parse_args()
    try:
        rom = args.rom.resolve(strict=True)
        routine = ROUTINES[args.routine]
        source = (args.source or routine.source).resolve(strict=True)
        compiler = args.compiler.resolve(strict=True)
        tool_bin = args.tool_bin.resolve(strict=True)
        if args.output is not None:
            output = args.output.resolve()
            inputs = {rom, source, compiler, Path(__file__).resolve()}
            inputs.update(spec.source.resolve() for spec in ROUTINES.values())
            inputs.update((tool_bin / f'arm-none-eabi-{name}').resolve()
                          for name in ('gcc', 'as', 'ld', 'objcopy', 'nm', 'readelf'))
            if output in inputs:
                raise ValueError('Receipt path must not overwrite an input or a tool')
        report = compare(rom, source, compiler, tool_bin, routine)
        rendered = json.dumps(report, indent=2, sort_keys=True) + '\n'
        print(rendered, end='')
        if report['status'] != 'PASS':
            return 1
        if args.output is not None:
            output.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', dir=output.parent,
                                             prefix='.match-receipt-', delete=False) as file:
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
        parser.exit(2, f'Matching comparison failed: {error}\n')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
