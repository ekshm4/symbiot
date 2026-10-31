#!/usr/bin/env python3
"""Build an Agent-only .deb without root or desktop dependencies."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
ROOT = Path(__file__).resolve().parents[2]

def command(*args,cwd=None):
    return subprocess.check_output(['rtk', 'proxy', *map(str,args)], text=True,cwd=cwd)

def runtime_dependencies(binaries):
    # Resolve SONAMEs and symbol-version requirements through Debian's package
    # metadata. libc alone misses SQLCipher's OpenSSL and the GCC runtime.
    # Missing library/package information is a build error, never silently ignored.
    with tempfile.TemporaryDirectory(prefix='shlibdeps-',dir=ROOT/'target') as directory:
        work=Path(directory)
        (work/'debian').mkdir()
        (work/'debian/control').write_text('''Source: symbiot-gpt-agent
Section: admin
Priority: optional
Maintainer: Symbiot local development

Package: symbiot-gpt-agent
Architecture: any
Description: Standalone monitoring Agent
''')
        output=command('dpkg-shlibdeps','-O',*map(lambda p:Path(p).resolve(),binaries),cwd=work)
    lines=[line.removeprefix('shlibs:Depends=') for line in output.splitlines() if line.startswith('shlibs:Depends=')]
    if len(lines)!=1 or not lines[0] or 'libc6' not in lines[0]:
        raise ValueError('cannot determine Agent runtime dependencies')
    return lines[0]

def stage(destination, daemon, cli, version, arch, helper=None):
    def put(source, target, mode=0o644):
        path=destination/target
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source,path)
        path.chmod(mode)
    def text(target, body, mode=0o644):
        path=destination/target
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body)
        path.chmod(mode)
    if helper is None:
        helper=ROOT/'app/coding-helper/target/release/symbiot-coding-helper'
    if not Path(helper).is_file():
        raise ValueError('build the remote coding helper first: '+str(helper))
    dependencies=runtime_dependencies([daemon,cli,helper])
    put(daemon,'usr/lib/symbiot-gpt/symbiotd',0o755)
    put(cli,'usr/lib/symbiot-gpt/symbiot',0o755)
    put(helper,'usr/lib/symbiot-gpt/symbiot-coding-helper',0o755)
    text('usr/bin/symbiot-gpt','#!/bin/sh\nexec /usr/lib/symbiot-gpt/symbiot "$@" --gpt --socket /run/symbiot-gpt/symbiotd.sock\n',0o755)
    put(ROOT/'packaging/gpt/symbiot-gpt-agent.service','lib/systemd/system/symbiot-gpt-agent.service')
    put(ROOT/'packaging/gpt/symbiotd.toml','etc/symbiot-gpt/symbiotd.toml',0o640)
    put(ROOT/'agent/symbiotd/rules/default.yaml','usr/share/symbiot-gpt/rules/default.yaml')
    text('DEBIAN/conffiles','/etc/symbiot-gpt/symbiotd.toml\n')
    text('DEBIAN/control',f'''Package: symbiot-gpt-agent
Version: {version}
Architecture: {arch}
Maintainer: Symbiot local development
Section: admin
Priority: optional
Depends: {dependencies}, adduser
Recommends: openssh-server, nftables, bubblewrap
Description: Standalone Symbiot GPT monitoring Agent
 Runs without the desktop and independently of the original installation.
 SSH uses a private Unix socket. No public API port is opened.
''')
    for name in ['preinst','postinst','prerm','postrm']:
        put(ROOT/('packaging/gpt/'+name),'DEBIAN/'+name,0o755)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--debug',action='store_true',help='development-only package')
    p.add_argument('--version',default='0.1.0+gpt1')
    args=p.parse_args()
    if not re.fullmatch(r'[0-9][A-Za-z0-9.+:~-]*',args.version):
        p.error('invalid Debian version')
    kind='debug' if args.debug else 'release'
    binaries=ROOT/('agent/symbiotd/target/'+kind)
    for name in ['symbiotd','symbiot']:
        if not (binaries/name).is_file():
            p.error('build the eBPF-enabled Agent and CLI first: missing '+str(binaries/name))
    info=json.loads(command(binaries/'symbiotd','--build-info'))
    if info.get('ebpf') is not True or info.get('standalone_gpt') is not True or info.get('ssh_stdio_relay') is not True:
        p.error('Agent lacks the eBPF feature; refusing a polling-only package')
    output=ROOT/'target/gpt-packages'
    output.mkdir(parents=True,exist_ok=True)
    arch=command('dpkg','--print-architecture').strip()
    version=args.version+('.debug' if args.debug else '')
    deb=output/f'symbiot-gpt-agent_{version}_{arch}.deb'
    with tempfile.TemporaryDirectory(prefix='stage-',dir=output) as directory:
        stage(Path(directory),binaries/'symbiotd',binaries/'symbiot',version,arch)
        print(command('dpkg-deb','--root-owner-group','--build',directory,deb))
    print(deb)

if __name__=='__main__':
    main()
