#!/usr/bin/env python3
"""Check the ROM-data CLI lifecycle of a Windows recomp build under Wine.

Run as the direct command of ``validation_unit.py --wine-host`` so every Wine
child uses the runner's leased prefix. The driver extracts a dataset, verifies
it, prepares a managed dataset twice (create, then no-write reuse) and checks
that the offline extraction and the managed generation hold the same files.
With ``--reference DIR`` (an existing dataset or managed generation of the same
revision) or ``--reference-exe EXE`` (an earlier build to extract with), every
file must also be byte-identical to the reference.
It writes ``result.json`` with ``status`` PASS or FAIL under the unit's work.
On a slow ``target/`` disk, give the runner ``--root stage/<task>`` so the
unit, its datasets and the leased prefix live on a faster disk.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

# Same override as the established E6xx drivers: skip the menu builder and the
# Wine 10 Bluetooth service whose D-Bus NULL guard is defective (see
# docs/development/ROM_DATA_VALIDATION.md#wine-bluetooth-d-bus-diagnostic).
WINE_OVERRIDES = 'winemenubuilder.exe=d;winebth.sys=d'
COMMAND_TIMEOUT = 1800


def run(exe, *args, log):
    env = dict(os.environ)
    env.setdefault('WINEDLLOVERRIDES', WINE_OVERRIDES)
    command = ['wine', str(exe), 'rom-data', *map(str, args)]
    proc = subprocess.run(command, capture_output=True, text=True, errors='replace',
                          env=env, timeout=COMMAND_TIMEOUT)
    # The status line names the action (for example created or reused); the
    # resource list after it can be very long, so keep only its start.
    actions = [line[:200] for line in proc.stdout.splitlines() if line.startswith('ROM_DATA action=')]
    log.append({'command': ['rom-data', *map(str, args)], 'exit': proc.returncode, 'actions': actions,
                'stdout_tail': proc.stdout[-2000:], 'stderr_tail': proc.stderr[-2000:]})
    if proc.returncode != 0:
        raise RuntimeError(f'rom-data {args[0]} failed with exit {proc.returncode}')
    return actions


def expect_action(actions, expected):
    if not any(line.startswith(f'ROM_DATA action={expected} ') for line in actions):
        raise RuntimeError(f'expected ROM_DATA action={expected}, got {actions}')
    return expected


def digests(root):
    return {p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob('*')) if p.is_file()}


def differing(expected, actual):
    return sorted(k for k in set(expected) | set(actual) if expected.get(k) != actual.get(k))


def generation(managed):
    """The single published generation directory below a managed root."""
    currents = list(managed.glob('*/v*/*/current'))
    if len(currents) != 1:
        raise RuntimeError(f'expected one managed revision, found {len(currents)}')
    return currents[0].parent / currents[0].read_text().strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, required=True)
    parser.add_argument('--rom', type=Path, required=True)
    reference = parser.add_mutually_exclusive_group()
    reference.add_argument('--reference', type=Path, help='dataset directory expected to be byte-identical')
    reference.add_argument('--reference-exe', type=Path, help='earlier recomp.exe whose extraction must match')
    args = parser.parse_args()
    # Wine resolves relative executable paths against its own drive mapping, not
    # the caller's directory, so hand it absolute host paths.
    for name in ('exe', 'rom', 'reference', 'reference_exe'):
        if getattr(args, name):
            setattr(args, name, getattr(args, name).resolve())
    work = Path(os.environ['FFTA_VALIDATION_WORK'])
    log, result = [], {'schema': 1, 'status': 'FAIL'}
    try:
        dataset = work / 'dataset'
        run(args.exe, 'extract', args.rom, dataset, log=log)
        run(args.exe, 'verify', args.rom, dataset, log=log)
        new = digests(dataset)
        result['files'] = len(new)
        managed = work / 'managed'
        first = expect_action(run(args.exe, 'prepare', args.rom, managed, log=log), 'created')
        published = generation(managed)
        result['generation'] = published.relative_to(managed).as_posix()
        if differing(new, digests(published)):
            raise RuntimeError('managed generation differs from the offline extraction')
        before = digests(managed)
        second = expect_action(run(args.exe, 'prepare', args.rom, managed, log=log), 'reused')
        if digests(managed) != before:
            raise RuntimeError('second prepare rewrote the managed dataset')
        result['prepare_actions'] = [first, second]
        if args.reference_exe:
            args.reference = work / 'reference'
            run(args.reference_exe, 'extract', args.rom, args.reference, log=log)
        if args.reference:
            old = digests(args.reference)
            result['reference'] = str(args.reference)
            result['reference_files'] = len(old)
            result['differing'] = differing(old, new)
            if result['differing']:
                raise RuntimeError(f'{len(result["differing"])} files differ from the reference dataset')
        result['status'] = 'PASS'
    except Exception as exc:  # recorded in the result, then reported by exit code
        result['error'] = str(exc)
    result['log'] = log
    (work / 'result.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps({k: v for k, v in result.items() if k != 'log'}, indent=2))
    return 0 if result['status'] == 'PASS' else 1


if __name__ == '__main__':
    sys.exit(main())
