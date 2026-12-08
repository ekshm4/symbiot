#!/usr/bin/env python3
"""Behavior completion, independently of the number of implementation tests.

Bindings are reviewed claims, not name matching. Receipts come from commands
this runner executes, with source and binding hashes. Old tracker clicks and
historical log files never establish a passing result.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / 'tools/dev/behavior-catalog.json'
LEVELS = {'agent': {'unit','integration'}, 'agent-ebpf': {'unit','integration'}}
BINDINGS = ROOT / 'tools/dev/behavior-bindings.json'
OUT = ROOT / 'target/behavior-coverage'
SUITES = {
    'agent': ('agent/symbiotd', ['cargo', 'test', '--offline', '--', '--test-threads=1']),
    'agent-ebpf': ('agent/symbiotd', ['cargo', 'test', '--offline', '--features', 'ebpf', '--', '--test-threads=1']),
}


def load(path, fallback=None):
    return json.loads(path.read_text()) if path.exists() else fallback


def source_hash(root=ROOT):
    digest = hashlib.sha256()
    # Include new files and fixtures too. Exclude outputs, secrets and local state.
    for directory in ['agent/symbiotd', 'agent/symbiotd-common', 'agent/symbiotd-ebpf', 'agent/ebpf-probe']:
        for base, directories, files in os.walk(root / directory):
            directories[:] = sorted(d for d in directories if d not in {'target','.git','__pycache__','.local'})
            for name in sorted(files):
                p=Path(base)/name
                if p.suffix not in {'.rs','.toml','.lock','.yaml','.json'}:
                    continue
                digest.update(str(p.relative_to(root)).encode())
                digest.update(p.read_bytes())
    digest.update((root/'tools/dev/coverage.py').read_bytes())
    digest.update((root/'tools/dev/behavior-catalog.json').read_bytes())
    return digest.hexdigest()


def binding_hash(binding):
    return hashlib.sha256(json.dumps(binding, sort_keys=True).encode()).hexdigest()


def rust_results(log):
    """Keep the integration binary in the key: equal function names can collide."""
    results = {}
    binary = None
    for line in log.splitlines():
        match = re.search(r'Running .*?([A-Za-z0-9_]+)-[a-f0-9]+(?:\)|\s|$)', line)
        if match:
            binary = match[1]
        match = re.match(r'test (\S+) \.\.\. (ok|FAILED|ignored)(?:\s|$)', line)
        if match and binary:
            key = binary + '::' + match[1]
            if key in results:
                raise ValueError('duplicate test receipt: ' + key)
            results[key] = {'ok': 'passed', 'FAILED': 'failed', 'ignored': 'blocked'}[match[2]]
    return results


def validate(catalog, bindings):
    ids = [b['id'] for b in catalog]
    if len(ids) != 945 or len(set(ids)) != 945:
        raise ValueError('catalog must contain exactly 945 unique documented behaviors')
    required={b['id']:b['level'] for b in catalog}
    for key, binding in bindings.items():
        if key not in ids:
            raise ValueError('unknown behavior: ' + key)
        if binding.get('id') != key or binding.get('level') != required[key]:
            raise ValueError('binding must retain the documented identity and verification level: '+key)
        if binding['suite'] not in SUITES or not binding.get('tests') or not binding.get('review'):
            raise ValueError('binding needs a known suite, named tests and a claim review: ' + key)
        if binding['level'] not in LEVELS[binding['suite']]:
            raise ValueError('the suite does not verify the required test level: '+key)
        for test in binding['tests']:
            if '::' not in test:
                raise ValueError('test must be qualified by its binary: ' + test)


def status(binding, receipt, fingerprint):
    if not binding:
        return 'unverified'
    if not receipt or receipt.get('source_hash') != fingerprint:
        return 'stale' if receipt else 'unverified'
    if receipt.get('bindings', {}).get(binding['id']) != binding_hash(binding):
        return 'stale'
    outcomes = [receipt.get('tests', {}).get(t, 'unverified') for t in binding['tests']]
    if 'failed' in outcomes:
        return 'failed'
    if 'blocked' in outcomes:
        return 'blocked'
    if receipt.get('exit_code') == 0 and all(x == 'passed' for x in outcomes):
        return 'passing'
    return 'unverified'


def report(root=ROOT, out=OUT):
    catalog = load(root / 'tools/dev/behavior-catalog.json')['behaviors']
    bindings = load(root / 'tools/dev/behavior-bindings.json', {})
    validate(catalog, bindings)
    fingerprint = source_hash(root)
    receipts = {suite: load(out / (suite + '.json')) for suite in SUITES}
    entries = []
    for item in catalog:
        binding = bindings.get(item['id'])
        current = status(binding, receipts.get(binding['suite']) if binding else None, fingerprint)
        entries.append({**item, 'status': current, 'evidence': binding})
    count = sum(e['status'] == 'passing' for e in entries)
    return {'generated': datetime.now(timezone.utc).isoformat(), 'total': len(entries),
            'target': 756, 'planned': sum(e['planned'] for e in entries), 'passing': count,
            'percent': round(count * 100 / len(entries), 2), 'remaining_to_target': max(0, 756-count),
            'behaviors': entries}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['report', 'run'])
    parser.add_argument('suite', nargs='?', choices=SUITES)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    if args.action == 'run':
        if not args.suite:
            parser.error('run requires a suite')
        cwd, command = SUITES[args.suite]
        before = source_hash()
        bindings = load(BINDINGS, {})
        started = datetime.now(timezone.utc).isoformat()
        result = subprocess.run(['rtk', 'proxy', *command], cwd=ROOT/cwd,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        log = result.stdout
        (OUT / (args.suite + '.log')).write_text(log)
        receipt = {'started': started, 'finished': datetime.now(timezone.utc).isoformat(),
                   'command': command, 'cwd': cwd, 'source_hash': before,
                   'exit_code': result.returncode, 'tests': rust_results(log),
                   'bindings': {k: binding_hash(v) for k, v in bindings.items() if v['suite'] == args.suite}}
        if source_hash() != before:
            receipt['exit_code'] = -1
            receipt['reason'] = 'source changed during verification; rerun before counting'
        (OUT / (args.suite + '.json')).write_text(json.dumps(receipt, indent=2)+'\n')
        print(log, end='')
    data = report()
    (OUT / 'report.json').write_text(json.dumps(data, indent=2)+'\n')
    lines = ['# Verified behavior coverage', '',
             str(data['passing']) + '/945 (' + str(data['percent']) + '%); target 756. Planned: 829.', '',
             'Unverified is not a claim that the feature is absent. It lacks current, reviewed evidence.', '',
             '| Behavior | Status |', '|---|---|']
    lines += ['| '+b['id']+' | '+b['status']+' |' for b in data['behaviors']]
    (OUT / 'report.md').write_text('\n'.join(lines)+'\n')
    print(str(data['passing']) + '/945 verified; ' + str(data['remaining_to_target']) + ' more needed for 80%.')
    if args.action == 'run':
        return 0 if receipt['exit_code'] == 0 else 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
