#!/usr/bin/env python3
"""Rootless failure/recovery acceptance against a built GPT .deb, not a source test server.

Usage: python3 packaging/gpt/test_failure_matrix.py target/gpt-packages/NAME.deb
The daemon, socket, key, and store are confined to a temporary directory.
"""
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]


def command(*args):
    return subprocess.run(['rtk', 'proxy', *map(str, args)], check=True,
                          capture_output=True, text=True)


class Client:
    def __init__(self, path):
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.settimeout(5)
        self.sock.connect(path)
        self.stream = self.sock.makefile('rb')
        self.ident = 0

    def call(self, method, params=None):
        self.ident += 1
        payload = {'jsonrpc': '2.0', 'id': self.ident, 'method': method,
                   'params': params if params is not None else {}}
        self.sock.sendall((json.dumps(payload) + '\n').encode())
        while True:
            line = self.stream.readline()
            assert line, f'Agent closed before replying to {method}'
            reply = json.loads(line)
            if reply.get('id') == self.ident:
                return reply

    def hello(self, actor='human:package-fixture'):
        reply = self.call('system.hello', {'protocol': '1.0', 'actor': actor})
        assert reply.get('result', {}).get('role') == 'owner', reply
        return reply

    def close(self):
        self.stream.close()
        self.sock.close()


def error(reply, code, outcome, retry):
    detail = reply.get('error', {}).get('data', {})
    assert (detail.get('code'), detail.get('outcome'), detail.get('retry')) == (
        code, outcome, retry), reply


def main(deb):
    assert deb.is_file(), deb
    with tempfile.TemporaryDirectory(prefix='gpt-failure-', dir=ROOT / 'target') as directory:
        fixture = Path(directory)
        extraction = fixture / 'extracted'
        extraction.mkdir()
        command('dpkg-deb', '-x', deb, extraction)
        daemon = extraction / 'usr/lib/symbiot-gpt/symbiotd'
        info = json.loads(command(daemon, '--build-info').stdout)
        assert all(info.get(flag) is True for flag in ('ebpf', 'standalone_gpt', 'ssh_stdio_relay')), info
        config = fixture / 'config.toml'
        config.write_text('')
        state = fixture / 'state'
        log = (fixture / 'daemon.log').open('w')
        agent = subprocess.Popen(['rtk', 'proxy', str(daemon), '--gpt', '--dev',
                                  '--config', str(config)],
                                 cwd=ROOT / 'agent/symbiotd',
                                 env={**os.environ, 'SYMBIOT_DEV_DIR': str(state),
                                      'SYMBIOT_WORKSPACE': str(fixture)},
                                 stdout=log, stderr=log, start_new_session=True)
        try:
            path = str(state / 'symbiotd.sock')
            deadline = time.monotonic() + 60
            while True:
                if agent.poll() is not None:
                    raise AssertionError('Packaged Agent exited: ' + (fixture / 'daemon.log').read_text()[-3000:])
                try:
                    probe = Client(path)
                    break
                except OSError:
                    if time.monotonic() > deadline:
                        raise AssertionError('Packaged Agent socket did not become ready')
                    time.sleep(0.1)
            try:
                error(probe.call('tools.call', {'tool': 'config_check.preview', 'args': {}}),
                      'NOT_AUTHENTICATED', 'not_admitted', 'never')
                error(probe.call('tools.call', {'tool': 'lookups.list', 'args': {}}),
                      'NOT_AUTHENTICATED', 'not_admitted', 'never')
                probe.hello()
                preview = probe.call('tools.call', {'tool': 'config_check.preview', 'args': {}})
                assert len(preview['result']['checks']) == 50 and preview['result']['counts_as_pass'] is False, preview
                print('packaged pre-handshake refusal and bounded preview: passed', flush=True)
            finally:
                probe.close()

            operator = Client(path)
            try:
                operator.hello('operator:package-fixture')
                error(operator.call('tools.call', {'tool': 'config_check.runs.start', 'args': {}}),
                      'DENIED_BY_ACTOR', 'not_admitted', 'never')
                error(operator.call('tools.call', {'tool': 'lookups.update', 'args':
                      {'name': 'trusted_ips', 'kind': 'ip', 'values': ['203.0.113.9']}}),
                      'DENIED_BY_ACTOR', 'not_admitted', 'never')
            finally:
                operator.close()
            human = Client(path)
            try:
                human.hello()
                error(human.call('tools.call', {'tool': 'config_check.runs.start',
                                                'args': {'unexpected': True}}),
                      'INVALID_ARGS', 'not_admitted', 'never')
                error(human.call('tools.call', {'tool': 'lookups.update', 'args':
                      {'name': 'trusted_ips', 'kind': 'ip', 'values': ['203.0.113.9'],
                       'unexpected': True}}), 'INVALID_ARGS', 'not_admitted', 'never')
                runs = human.call('tools.call', {'tool': 'config_check.runs.list', 'args': {}})
                assert runs['result']['runs'] == [], runs
                lookups = human.call('tools.call', {'tool': 'lookups.list', 'args': {}})
                assert lookups['result']['revision'] == 0, lookups
            finally:
                human.close()
            print('packaged actor and malformed-write refusals: passed', flush=True)

            held = []
            for index in range(20):
                client = Client(path)
                client.hello(f'human:held-{index}')
                held.append(client)
            try:
                overloaded = Client(path)
                try:
                    response = json.loads(overloaded.stream.readline())
                    error(response, 'RATE_LIMITED', 'not_admitted', 'after_backoff')
                finally:
                    overloaded.close()
            finally:
                for client in held:
                    client.close()
            time.sleep(0.3)
            recovered = Client(path)
            try:
                recovered.hello()
                result = recovered.call('tools.call', {'tool': 'config_check.runs.list', 'args': {}})
                assert result['result']['runs'] == [], result
            finally:
                recovered.close()
            print('packaged 20-client admission and recovery: passed', flush=True)

            truncated = Client(path)
            try:
                truncated.hello()
                truncated.ident += 1
                payload = {'jsonrpc': '2.0', 'id': truncated.ident, 'method': 'tools.call',
                           'params': {'tool': 'config_check.runs.start', 'args': {}}}
                truncated.sock.sendall((json.dumps(payload) + '\n').encode())
                assert truncated.sock.recv(1), 'Agent did not begin the write reply'
            finally:
                truncated.close()
            fresh = Client(path)
            try:
                fresh.hello()
                runs = fresh.call('tools.call', {'tool': 'config_check.runs.list', 'args': {}})
                rows = runs['result']['runs']
                assert len(rows) == 1 and rows[0]['counts_as_pass'] is False, runs
                audit = fresh.call('audit.query', {'limit': 100})
                items = audit.get('result', {}).get('items', [])
                assert any(item.get('kind') == 'config_check.runs.start'
                           and item.get('subject') == rows[0]['id'] for item in items), audit
            finally:
                fresh.close()
            print('packaged truncated-reply write is durable and non-passing: passed', flush=True)

            truncated_lookup = Client(path)
            try:
                truncated_lookup.hello()
                truncated_lookup.ident += 1
                payload = {'jsonrpc': '2.0', 'id': truncated_lookup.ident, 'method': 'tools.call',
                           'params': {'tool': 'lookups.update', 'args':
                                      {'name': 'trusted_ips', 'kind': 'ip',
                                       'values': ['203.0.113.9']}}}
                truncated_lookup.sock.sendall((json.dumps(payload) + '\n').encode())
                assert truncated_lookup.sock.recv(1), 'Agent did not begin the lookup write reply'
            finally:
                truncated_lookup.close()
            fresh = Client(path)
            try:
                fresh.hello()
                lookups = fresh.call('tools.call', {'tool': 'lookups.list', 'args': {}})
                assert lookups['result']['revision'] == 1, lookups
                assert lookups['result']['lists'] == [{'name': 'trusted_ips', 'kind': 'ip', 'count': 1}], lookups
                audit = fresh.call('audit.query', {'limit': 100})
                items = audit.get('result', {}).get('items', [])
                assert any(item.get('kind') == 'lookups.update'
                           and item.get('subject') == 'trusted_ips' for item in items), audit
            finally:
                fresh.close()
            print('packaged lookup write survives truncated reply: passed', flush=True)

        finally:
            if agent.poll() is None:
                os.killpg(agent.pid, signal.SIGTERM)
                try:
                    agent.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(agent.pid, signal.SIGKILL)
                    agent.wait()
            log.close()
            assert agent.returncode in (0, -signal.SIGTERM), agent.returncode


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(Path(sys.argv[1]).resolve())
