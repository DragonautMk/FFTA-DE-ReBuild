#!/usr/bin/env python3
"""Check the ROM-data CLI lifecycle of a Windows recomp build under Wine.

Run as the direct command of ``validation_unit.py --wine-host`` so every Wine
child uses the runner's leased prefix. The driver extracts a dataset, verifies
it, prepares a managed dataset twice (create, then reuse) and, when a reference
dataset or reference executable is given, requires every file of the new
dataset to be byte-identical to the reference extraction.
It writes ``result.json`` with ``status`` PASS or FAIL under the unit's work.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def run(exe, *args, log):
    command = ['wine', str(exe), 'rom-data', *map(str, args)]
    proc = subprocess.run(command, capture_output=True, text=True, errors='replace')
    log.append({'command': ['rom-data', *map(str, args)], 'exit': proc.returncode,
                'stdout_tail': proc.stdout[-2000:], 'stderr_tail': proc.stderr[-2000:]})
    if proc.returncode != 0:
        raise RuntimeError(f'rom-data {args[0]} failed with exit {proc.returncode}')
    return proc


def digests(root):
    return {p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob('*')) if p.is_file()}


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
        if args.reference_exe:
            args.reference = work / 'reference'
            run(args.reference_exe, 'extract', args.rom, args.reference, log=log)
        if args.reference:
            old = digests(args.reference)
            result['reference_files'] = len(old)
            differing = sorted(k for k in set(old) | set(new) if old.get(k) != new.get(k))
            result['differing'] = differing
            if differing:
                raise RuntimeError(f'{len(differing)} files differ from the reference dataset')
        managed = work / 'managed'
        first = run(args.exe, 'prepare', args.rom, managed, log=log)
        before = digests(managed)
        second = run(args.exe, 'prepare', args.rom, managed, log=log)
        if digests(managed) != before:
            raise RuntimeError('second prepare rewrote the managed dataset')
        result['prepare_outputs'] = [first.stdout[-500:], second.stdout[-500:]]
        result['status'] = 'PASS'
    except Exception as exc:  # recorded in the result, then reported by exit code
        result['error'] = str(exc)
    result['log'] = log
    (work / 'result.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps({k: v for k, v in result.items() if k != 'log'}, indent=2))
    return 0 if result['status'] == 'PASS' else 1


if __name__ == '__main__':
    sys.exit(main())
