#!/usr/bin/env python3
"""Maintain evidence-based project change records using only the standard library."""
import argparse
import datetime
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import tempfile

KINDS = ('added', 'changed', 'fixed', 'performance', 'docs')
PREFIXES = ('crates/', 'AndroidPort/', 'scripts/', 'TinyCC/', 'android/', 'assets/', 'Installer/', 'tools/', '.github/workflows/', '.cursor/skills/')
ROOT_FILES = {'AGENTS.md', 'Cargo.toml', 'Cargo.lock', 'build.rs', 'build.sh', 'build.ps1', 'build-all.ps1'}


def safe_path(value):
    if not isinstance(value, str) or not value or '\\' in value:
        raise ValueError(f'Invalid repository path: {value!r}')
    p = PurePosixPath(value)
    if p.is_absolute() or '..' in p.parts or str(p) != value:
        raise ValueError(f'Invalid repository path: {value!r}')
    if p.parts[0] in ('target', 'dist', '.git') or p.suffix.lower() in ('.gba', '.sav', '.input', '.ffstate'):
        raise ValueError(f'Private/generated data cannot be recorded: {value}')
    return value


def validate(record, filename=None):
    required = {'schema', 'date', 'slug', 'title', 'kind', 'platforms', 'changes', 'validation', 'limitations', 'files', 'references'}
    if not isinstance(record, dict) or set(record) != required:
        raise ValueError('Record fields must be: ' + ', '.join(sorted(required)))
    if record['schema'] != 1 or record['kind'] not in KINDS:
        raise ValueError('Unsupported schema or kind')
    if datetime.date.fromisoformat(record['date']).isoformat() != record['date']:
        raise ValueError('Date must use YYYY-MM-DD')
    if not re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*', record['slug']):
        raise ValueError('Slug must use lowercase words separated by hyphens')
    if not isinstance(record['title'], str) or not record['title'].strip() or '\n' in record['title']:
        raise ValueError('Title is required')
    for field in ('platforms', 'changes', 'validation', 'limitations', 'files', 'references'):
        values = record[field]
        if not isinstance(values, list) or any(not isinstance(v, str) or not v.strip() or '\n' in v for v in values):
            raise ValueError(f'{field} must contain nonempty single-line strings')
        if len(values) != len(set(values)):
            raise ValueError(f'Duplicate values in {field}')
    if not record['changes'] or not record['files']:
        raise ValueError('Changes and files are required')
    for value in record['files'] + record['references']:
        safe_path(value)
    expected = f"{record['date']}-{record['slug']}.json"
    if filename and filename != expected:
        raise ValueError(f'Record filename must be {expected}')
    return expected


def read_records(root):
    records = []
    for path in sorted((root / 'docs/changes').glob('*.json'), reverse=True):
        record = json.loads(path.read_text(encoding='utf-8'))
        validate(record, path.name)
        for ref in record['references']:
            if not (root / ref).is_file():
                raise ValueError(f'Missing reference: {ref}')
        records.append((path.relative_to(root).as_posix(), record))
    return records


def latest_release(root):
    """Return (version, date) of the last published release, or None before the first one."""
    path = root / 'docs/releases/latest.json'
    if not path.exists():
        return None
    data = json.loads(path.read_text(encoding='utf-8'))
    if set(data) != {'version', 'date'} or datetime.date.fromisoformat(data['date']).isoformat() != data['date']:
        raise ValueError('docs/releases/latest.json must contain only version and YYYY-MM-DD date')
    return data['version'], data['date']


def render_records(records, base='.'):
    """Render records with links relative to the directory ``base`` (repository-relative)."""
    def link(path):
        return os.path.relpath(path, base).replace(os.sep, '/')
    lines = []
    for path, r in records:
        lines += [f"## {r['date']} — {r['title']}", '', f"Type: {r['kind']}. Platforms: {', '.join(r['platforms']) or 'project-wide'}.", '']
        for field, label in (('changes', 'Changes'), ('validation', 'Validation'), ('limitations', 'Limitations')):
            if r[field]:
                lines += [f'**{label}**', ''] + [f'- {v}' for v in r[field]] + ['']
        if r['references']:
            lines += ['Documentation: ' + ', '.join(f'[{Path(p).name}]({link(p)})' for p in r['references']) + '.', '']
        lines += [f'[Change record]({link(path)})', '']
    return lines


def render_index(records):
    """One line per record: CHANGELOG.md lists unreleased work, the monthly
    history keeps the full text, so each record's text exists once."""
    return [f"- {r['date']} — {r['title']} ([record]({path}), [details](docs/changelog/{r['date'][:7]}.md))"
            for path, r in records] + ['']


def render(records, release=None):
    """Return {repository path: content}: CHANGELOG.md, an index of unreleased work, plus the full monthly history."""
    unreleased = [(p, r) for p, r in records if release is None or r['date'] > release[1]]
    months = {}
    for path, r in records:
        months.setdefault(r['date'][:7], []).append((path, r))
    since = f' since {release[0]} ({release[1]})' if release else ''
    lines = ['# Changelog', '', f'Unreleased development changes{since}, newest first. Generated from',
             '`docs/changes/*.json`: edit the structured records, then run `python3 scripts/project_memory.py render`.',
             'Each line links its record and the full text in the monthly history',
             '([docs/changelog](docs/changelog/)); release notes are in [docs/releases](docs/releases/).', '']
    if not unreleased:
        lines += ['No unreleased changes.', '']
    else:
        lines += render_index(unreleased)
    outputs = {'CHANGELOG.md': '\n'.join(lines)}
    for month, items in months.items():
        head = [f'# Changelog — {month}', '', 'Generated from `docs/changes/*.json`; do not edit.', '']
        outputs[f'docs/changelog/{month}.md'] = '\n'.join(head + render_records(items, 'docs/changelog'))
    return outputs


def atomic_write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temp = tempfile.mkstemp(dir=path.parent, prefix='.' + path.name)
    try:
        with os.fdopen(fd, 'w', encoding='utf-8', newline='\n') as out:
            out.write(content)
        os.replace(temp, path)
    finally:
        if os.path.exists(temp):
            os.unlink(temp)


def git_paths(root, base):
    def run(*args):
        return subprocess.check_output(['git', '-C', str(root), *args]).decode().split('\0')
    return set(filter(None, run('diff', '--name-only', '--no-renames', '-z', base, '--') +
                      run('ls-files', '--others', '--exclude-standard', '-z')))


def check_coverage(root, records, base):
    changed = git_paths(root, base)
    covered = {p for name, r in records if name in changed for p in r['files']}
    missing = sorted(p for p in changed if (p.startswith(PREFIXES) or p in ROOT_FILES) and p not in covered and '__pycache__/' not in p)
    if missing:
        raise ValueError('Changed implementation files need a new or updated docs/changes record:\n' + '\n'.join(missing))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    sub = parser.add_subparsers(dest='command', required=True)
    rec = sub.add_parser('record', help='Add a factual record and regenerate the changelog; never overwrites')
    for field in ('date', 'slug', 'title'):
        rec.add_argument('--' + field, required=True)
    rec.add_argument('--kind', choices=KINDS, required=True)
    for flag in ('platform', 'change', 'validation', 'limitation', 'file', 'reference'):
        rec.add_argument('--' + flag, action='append', default=[])
    ren = sub.add_parser('render')
    ren.add_argument('--check', action='store_true')
    check = sub.add_parser('check')
    check.add_argument('--base', default='HEAD')
    check.add_argument('--metadata-only', action='store_true', help='Validate records and generated output without Git coverage')
    args = parser.parse_args(argv)
    root = args.root.resolve()
    try:
        records = read_records(root)
        if args.command == 'record':
            r = dict(schema=1, date=args.date, slug=args.slug, title=args.title, kind=args.kind,
                     platforms=args.platform, changes=args.change, validation=args.validation,
                     limitations=args.limitation, files=args.file, references=args.reference)
            name = validate(r)
            path = root / 'docs/changes' / name
            if path.exists():
                raise ValueError(f'Record already exists: {path}; edit it explicitly')
            for ref in r['references']:
                if not (root / ref).is_file():
                    raise ValueError(f'Missing reference: {ref}')
            atomic_write(path, json.dumps(r, indent=2, ensure_ascii=False) + '\n')
            records = read_records(root)
        outputs = render(records, latest_release(root))
        history = root / 'docs/changelog'
        extra = {p.relative_to(root).as_posix() for p in history.glob('*.md')} - set(outputs) if history.is_dir() else set()
        if args.command == 'check' or (args.command == 'render' and args.check):
            stale = sorted(name for name, content in outputs.items()
                           if not (root / name).exists() or (root / name).read_text(encoding='utf-8') != content)
            if stale or extra:
                raise ValueError('Generated changelog is stale (' + ', '.join(stale + sorted(extra)) +
                                 '); run python3 scripts/project_memory.py render')
            if args.command == 'check' and not args.metadata_only:
                check_coverage(root, records, args.base)
        else:
            for name, content in outputs.items():
                path = root / name
                if not path.exists() or path.read_text(encoding='utf-8') != content:
                    atomic_write(path, content)
            for name in extra:
                (root / name).unlink()
        print('Project memory: OK')
        return 0
    except (ValueError, TypeError, KeyError, OSError, subprocess.CalledProcessError) as exc:
        parser.exit(1, f'Project memory: {exc}\n')


if __name__ == '__main__':
    raise SystemExit(main())
