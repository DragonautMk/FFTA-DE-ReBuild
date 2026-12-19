#!/usr/bin/env python3
"""Publish the EUR Thumb sample for the current public decomp commit."""

import argparse
import http.client
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from urllib.parse import urlencode
from urllib.request import urlopen

from bytematch_eur_leaves import SEEDS_SOURCE
from bytematch_report import ROOT, ROUTINES, SAMPLE_VERSION, SOURCE, executable, generate_report, reference_rom


REPO = 'DragonautMk/FFTA-DE-ReBuild'
VERSION = SAMPLE_VERSION
TIMEOUT = 20


def published_commit():
    with urlopen(f'https://api.github.com/repos/{REPO}/git/ref/heads/decomp',
                 timeout=TIMEOUT) as response:
        commit = json.load(response)['object']['sha']
    if not re.fullmatch(r'[0-9a-f]{40}', commit):
        raise ValueError('GitHub returned an invalid commit ID')
    return commit


def published_file(commit, path, limit):
    with urlopen(f'https://raw.githubusercontent.com/{REPO}/{commit}/{path}',
                 timeout=TIMEOUT) as response:
        data = response.read(limit + 1)
    if len(data) > limit:
        raise ValueError(f'Published file exceeds its size limit: {path}')
    return data


def report_for(commit, rom, compiler, objdiff, agbcc):
    source_bytes = published_file(commit, SOURCE.as_posix(), 64 * 1024)
    seed_data = published_file(commit, SEEDS_SOURCE, 1024 * 1024)
    candidate_data = {key: published_file(commit, routine.source.relative_to(ROOT).as_posix(), 64 * 1024)
                      for key, routine in ROUTINES.items()}
    with tempfile.TemporaryDirectory(prefix='ffta-bytematch-source-') as name:
        source = Path(name) / SOURCE.name
        source.write_bytes(source_bytes)
        candidate_sources = {}
        for key, data in candidate_data.items():
            path = Path(name) / ROUTINES[key].source.name
            path.write_bytes(data)
            candidate_sources[key] = path
        return generate_report(reference_rom(rom), executable(compiler), executable(objdiff),
                               source, seed_data=seed_data, candidate_sources=candidate_sources,
                               agbcc=executable(agbcc))


def upload(report, commit, credential):
    token = credential.read_text(encoding='ascii').strip()
    if not token or not token.isprintable():
        raise ValueError('The ByteMatch credential is empty or invalid')
    query = urlencode({'version': VERSION, 'commit': commit})
    connection = http.client.HTTPSConnection('bytematch.dev', timeout=TIMEOUT)
    try:
        connection.request('POST', f'/api/v1/projects/{REPO}/reports?{query}',
                           body=json.dumps(report).encode('utf-8'), headers={
                               'Authorization': f'Bearer {token}',
                               'Content-Type': 'application/json',
                           })
        with connection.getresponse() as response:
            if not 200 <= response.status < 300:
                raise ValueError(f'ByteMatch rejected the upload (HTTP {response.status})')
            if VERSION not in json.load(response).get('stored', []):
                raise ValueError(f'ByteMatch did not confirm {VERSION}')
    finally:
        connection.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rom', required=True, type=Path)
    parser.add_argument('--compiler', default='arm-none-eabi-gcc')
    parser.add_argument('--objdiff', default='objdiff-cli')
    parser.add_argument('--agbcc', default=os.environ.get('FFTA_BYTEMATCH_AGBCC'),
                        help='Built agbcc executable for the selected EUR C candidates')
    parser.add_argument('--dry-run', action='store_true', help='Build the report without uploading it')
    args = parser.parse_args()
    try:
        if not args.agbcc:
            raise ValueError('Set --agbcc or FFTA_BYTEMATCH_AGBCC')
        commit = published_commit()
        if args.dry_run:
            report = report_for(commit, args.rom, args.compiler, args.objdiff, args.agbcc)
            print(f'Generated {VERSION} for {commit}: {report["measures"]["total_functions"]} routines')
            return
        state = Path(os.environ['STATE_DIRECTORY'])
        previous = state / f'last-upload-{VERSION}'
        if previous.is_file() and previous.read_text(encoding='ascii').strip() == commit:
            return
        credential = Path(os.environ['CREDENTIALS_DIRECTORY']) / 'bytematch.token'
        report = report_for(commit, args.rom, args.compiler, args.objdiff, args.agbcc)
        upload(report, commit, credential)
        pending = previous.with_suffix('.tmp')
        pending.write_text(f'{commit}\n', encoding='ascii')
        pending.replace(previous)
        print(f'Published {VERSION} to ByteMatch for {commit}')
    except (OSError, ValueError, KeyError, http.client.HTTPException, subprocess.SubprocessError) as error:
        parser.exit(1, f'ByteMatch publication failed: {error}\n')


if __name__ == '__main__':
    main()
