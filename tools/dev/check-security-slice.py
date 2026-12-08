#!/usr/bin/env python3
"""Verify the standalone/SSH/TCP delivery slice. Does not claim the 80% gate."""
from pathlib import Path
import os
import subprocess
ROOT=Path(__file__).resolve().parents[2]
STEPS=[
 ('coverage integrity','.', ['python3','-m','unittest','discover','-s','tools/dev','-p','test_coverage.py','-v']),
 ('reviewed Agent baseline','.', ['python3','tools/dev/coverage.py','run','agent']),
 ('kernel layout tests','agent/ebpf-probe',['cargo','test','--offline','--lib']),
 ('eBPF-enabled Agent regressions','agent/symbiotd',['cargo','test','--offline','--features','ebpf','--','--test-threads=1']),
 ('standalone executable','agent/symbiotd',['cargo','build','--offline','--features','ebpf']),
 ('Agent package isolation','.', ['python3','packaging/gpt/test_package.py','-v']),
 ('Agent package','.', ['python3','packaging/gpt/build.py','--debug']),
 ('native connection regressions','app/src-tauri',['cargo','test','--offline','--lib']),
 ('real SSH Agent relay','.', ['python3','tools/dev/check-ssh.py']),
]
def main():
 for name,cwd,args in STEPS:
  print('VERIFY '+name,flush=True)
  subprocess.run(['rtk','proxy',*args],cwd=ROOT/cwd,env={**os.environ,'CARGO_BUILD_JOBS':'1'},check=True)
 print('SECURITY_SLICE_CHECKS passed; inspect behavior coverage separately. Privileged installation/capture remains a separate gate.',flush=True)
if __name__=='__main__':main()
