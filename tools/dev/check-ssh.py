#!/usr/bin/env python3
"""Real SSH + independent real Agent acceptance, confined to this PC.

No host keys, authorized_keys, SSH settings or system services are changed.
Creates private disposable keys and a loopback-only unprivileged sshd.
"""
import argparse
import json
import os
from pathlib import Path
import pwd
import shlex
import signal
import shutil
import socket
import subprocess
import tempfile
import time
ROOT=Path(__file__).resolve().parents[2]

def command(*args,**kwargs):
    return subprocess.run(['rtk','proxy',*map(str,args)],check=True,**kwargs)

def stop(process):
    if process.poll() is None:
        try:os.killpg(process.pid,signal.SIGTERM)
        except ProcessLookupError:
            if process.poll() is None:process.terminate()
        try:process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            try:os.killpg(process.pid,signal.SIGKILL)
            except ProcessLookupError:process.kill()
            process.wait()

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--package',type=Path,help='Run the live desktop relay against an extracted GPT .deb')
    args=parser.parse_args()
    sshd=shutil.which('sshd') or '/usr/sbin/sshd'
    if not Path(sshd).is_file():raise SystemExit('sshd is required for this explicit acceptance check')
    daemon=ROOT/'agent/symbiotd/target/debug/symbiotd'
    if args.package and not args.package.is_file():raise SystemExit('GPT package not found')
    if not args.package and not daemon.exists():raise SystemExit('Build the GPT Agent first')
    (ROOT/'target').mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='ssh-',dir=ROOT/'target') as directory:
        fixture=Path(directory);fixture.chmod(0o700)
        if args.package:
            extracted=fixture/'extracted';extracted.mkdir()
            command('dpkg-deb','-x',args.package.resolve(),extracted)
            daemon=extracted/'usr/lib/symbiot-gpt/symbiotd'
            info=json.loads(command(daemon,'--build-info',capture_output=True,text=True).stdout)
            assert all(info.get(flag) is True for flag in ('ebpf','standalone_gpt','ssh_stdio_relay')),info
        for name in ['host','client','different-host']:
            command('ssh-keygen','-q','-t','ed25519','-N','','-f',fixture/name)
        with socket.socket() as probe:
            probe.bind(('127.0.0.1',0));port=probe.getsockname()[1]
        user=pwd.getpwuid(os.getuid()).pw_name
        config=fixture/'sshd_config'
        config.write_text(f'''Port {port}
ListenAddress 127.0.0.1
AddressFamily inet
HostKey {fixture}/host
AuthorizedKeysFile {fixture}/client.pub
PidFile {fixture}/sshd.pid
UsePAM no
StrictModes yes
PasswordAuthentication no
KbdInteractiveAuthentication no
PubkeyAuthentication yes
AllowUsers {user}
AllowTcpForwarding no
AllowStreamLocalForwarding no
AllowAgentForwarding no
X11Forwarding no
PermitTTY no
LogLevel ERROR
''')
        for kind,key in [('good','host'),('bad','different-host')]:
            known=fixture/('known-'+kind)
            known.write_text(f'[127.0.0.1]:{port} '+(fixture/(key+'.pub')).read_text())
            wrapper=fixture/('ssh-'+kind)
            wrapper.write_text('#!/bin/sh\nexec '+shlex.join(['/usr/bin/ssh','-i',str(fixture/'client'),'-o','UserKnownHostsFile='+str(known),'-o','GlobalKnownHostsFile=/dev/null'])+' "$@"\n')
            wrapper.chmod(0o700)
        (fixture/'fixture.json').write_text(json.dumps({'user':user,'port':port,'daemon':str(daemon)}))
        (fixture/'config.toml').write_text('')
        processes=[]
        try:
            with (fixture/'sshd.log').open('w') as log:
                server=subprocess.Popen(['rtk','proxy',sshd,'-D','-e','-f',str(config)],stdout=log,stderr=log,start_new_session=True)
            processes.append(server)
            env={**os.environ,'SYMBIOT_DEV_DIR':str(fixture/'state'),'SYMBIOT_WORKSPACE':str(fixture)}
            with (fixture/'agent.log').open('w') as log:
                agent=subprocess.Popen(['rtk','proxy',str(daemon),'--gpt','--dev','--config',str(fixture/'config.toml')],cwd=ROOT/'agent/symbiotd',env=env,stdout=log,stderr=log,start_new_session=True)
            processes.append(agent)
            deadline=time.monotonic()+120
            while True:
                if agent.poll() is not None:raise RuntimeError('Agent failed: '+(fixture/'agent.log').read_text()[-3000:])
                try:
                    with socket.socket(socket.AF_UNIX,socket.SOCK_STREAM)as client:
                        client.settimeout(1);client.connect(str(fixture/'state/symbiotd.sock'))
                        client.sendall(b'{"id":1,"method":"system.hello","params":{"protocol":"1.0","actor":"copilot:ssh-readiness"}}\n')
                        reply=client.recv(8192)
                        if b'"result"' in reply:break
                except (OSError,TimeoutError):pass
                if time.monotonic()>deadline:raise RuntimeError('Agent readiness handshake timed out')
                time.sleep(.1)
            if server.poll() is not None:raise RuntimeError('Test sshd failed: '+(fixture/'sshd.log').read_text()[-3000:])
            preflight=command(fixture/'ssh-good','-F','/dev/null','-T','-o','BatchMode=yes','-o','StrictHostKeyChecking=yes','-p',str(port),'-l',user,'--','127.0.0.1',str(daemon)+' --build-info',capture_output=True,text=True,timeout=30)
            metadata=json.loads(preflight.stdout)
            assert metadata.get('ssh_stdio_relay') and metadata.get('standalone_gpt'),metadata
            print('SSH authenticated executable preflight passed',flush=True)
            command('cargo','test','--offline','--lib','ssh::live_tests','--','--include-ignored','--nocapture',cwd=ROOT/'app/src-tauri',env={**os.environ,'SYMBIOT_TEST_SSH_FIXTURE':str(fixture),'CARGO_BUILD_JOBS':'1'})
            command('cargo','test','--offline','--lib','terminal::tests::real_pty_editing_monitoring_input_resize_and_shell_state','--','--include-ignored','--nocapture',cwd=ROOT/'app/src-tauri',env={**os.environ,'SYMBIOT_SOCKET':str(fixture/'state/symbiotd.sock'),'CARGO_BUILD_JOBS':'1'})
            print('SSH_ACCEPTANCE passed: real Agent over encrypted stdio relay, cleanup and changed-host-key refusal'+(' (package-extracted Agent)' if args.package else ''))
        except Exception:
            for name in ['sshd.log','agent.log']:
                print(name+': '+(fixture/name).read_text()[-6000:],flush=True)
            raise
        finally:
            for process in reversed(processes):stop(process)

if __name__=='__main__':main()
