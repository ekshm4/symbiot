#!/usr/bin/env python3
"""Checks for install-and-service behaviours 1, 2, 3 and the D-057 rule.

    ./packaging/build-deb.sh && python3 packaging/test-packaging.py

Needs no root. Behaviour 2's abort is tested by putting a fake `uname` earlier
on PATH, which is the only way to exercise "refuses an old kernel" on a machine
that has a new one.
"""
import os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
UNIT = ROOT / "packaging/systemd/symbiotd.service"
DEB = ROOT / "dist/symbiot_0.1.0_amd64.deb"
ok, bad = [], []

def check(name, cond, detail=""):
    (ok if cond else bad).append(name)
    print(("  ok   " if cond else "  FAIL ") + name + (f" — {detail}" if detail else ""))

def directives(text):
    """Only the settings, with comments stripped.

    Matching raw file text cannot tell a DIRECTIVE from a COMMENT ABOUT one,
    and this unit deliberately documents the traps it avoids — so a naive
    `"CAP_NET_RAW" not in unit` failed on the comment saying S11 proved
    CAP_NET_RAW is unnecessary. Three assertions here failed that way.
    """
    return "\n".join(
        l for l in text.splitlines()
        if l.strip() and not l.strip().startswith("#")
    )

unit_raw = UNIT.read_text()
unit = directives(unit_raw)

# --- behaviour 3: the unit ------------------------------------------------
KEEP_SET = ["CAP_BPF", "CAP_PERFMON", "CAP_SYS_ADMIN", "CAP_NET_ADMIN",
            "CAP_SYS_PTRACE", "CAP_DAC_READ_SEARCH", "CAP_KILL",
            "CAP_SYS_RESOURCE", "CAP_CHOWN", "CAP_FOWNER"]
m = re.search(r"^CapabilityBoundingSet=(.*)$", unit, re.M)
caps = set(m.group(1).split()) if m else set()
check("CapabilityBoundingSet is exactly the keep-set",
      caps == set(KEEP_SET), f"{len(caps)} caps, diff={caps ^ set(KEEP_SET) or 'none'}")
check("CAP_NET_RAW is absent (S11 showed it is not needed)",
      "CAP_NET_RAW" not in unit)

for directive in ["NoNewPrivileges=yes", "ProtectHome=read-only",
                  "ProtectSystem=full", "Restart=on-failure", "WatchdogSec=30s",
                  "Type=notify"]:
    check(f"unit sets {directive}", directive in unit)
check("writable paths are the three the spec names",
      re.search(r"^ReadWritePaths=/var/lib/symbiot /run/symbiot /etc/symbiot$",
                unit, re.M) is not None)

# The two hardening directives that MUST NOT be on, with the reason each.
check("MemoryDenyWriteExecute is not yes (it would stop eBPF loading)",
      not re.search(r"^MemoryDenyWriteExecute=yes", unit, re.M))
check("ProtectControlGroups is not set (D-075 needs cgroup writes)",
      not re.search(r"^ProtectControlGroups=", unit, re.M))

# The bug systemd-analyze verify found.
check("SystemCallFilter does not use the non-existent @bpf group",
      "@bpf" not in unit)
scf = re.search(r"^SystemCallFilter=(.*)$", unit, re.M)
scf_v = scf.group(1) if scf else ""
check("SystemCallFilter names bpf and perf_event_open explicitly",
      "bpf" in scf_v.split() and "perf_event_open" in scf_v.split(), scf_v)

# --- the unit is valid to systemd ----------------------------------------
if shutil.which("systemd-analyze"):
    p = subprocess.run(["systemd-analyze", "verify", str(UNIT)],
                       capture_output=True, text=True)
    noise = [l for l in (p.stderr + p.stdout).splitlines()
             if l.strip() and "is not executable" not in l]
    check("systemd-analyze verify reports nothing else", not noise,
          "; ".join(noise[:2]))
else:
    print("  skip systemd-analyze not available")

# --- behaviour 2: the preflight actually aborts ---------------------------
def run_preinst(fake_release):
    """Run preinst with a stubbed `uname`, so an old kernel can be simulated."""
    with tempfile.TemporaryDirectory() as d:
        stub = Path(d, "uname")
        stub.write_text(f'#!/bin/sh\n[ "$1" = "-r" ] && echo "{fake_release}" || /bin/uname "$@"\n')
        stub.chmod(0o755)
        env = dict(os.environ, PATH=f"{d}:{os.environ['PATH']}")
        return subprocess.run(["/bin/sh", str(ROOT / "packaging/debian/preinst"), "install"],
                              capture_output=True, text=True, env=env)

p = run_preinst("5.4.0-200-generic")
check("preinst refuses a 5.4 kernel", p.returncode == 1, f"rc={p.returncode}")
check("and names the requirement, not an errno",
      "5.15" in p.stderr and "Nothing has been installed" in p.stderr,
      p.stderr.strip().splitlines()[0] if p.stderr else "")

p = run_preinst("7.0.0-31-generic")
check("preinst accepts a 7.0 kernel on this machine", p.returncode == 0,
      f"rc={p.returncode} {p.stderr.strip()[:60]}")

p = run_preinst("not-a-version")
check("preinst refuses an unparseable kernel release rather than guessing",
      p.returncode == 1, f"rc={p.returncode}")

# The preflight must be SHELL, not the binary — S10 found the package is not
# unpacked when preinst runs.
pre = (ROOT / "packaging/debian/preinst").read_text()
pre_code = directives(pre)
check("preinst does not call the not-yet-unpacked binary",
      "/usr/bin/symbiotd" not in pre_code
      and "/usr/share/symbiot/preflight.sh" not in pre_code)

# --- behaviour 1: postinst ------------------------------------------------
post = directives((ROOT / "packaging/debian/postinst").read_text())
check("postinst creates group symbiot", "addgroup --system symbiot" in post)
check("postinst adds the installing user to it (D-071's failure mode)",
      "SUDO_USER" in post and "adduser" in post)
check("postinst tells them to log out for the group to take effect",
      "log out" in post)
check("postinst creates /var/lib/symbiot 0700", "-m 0700" in post and
      "/var/lib/symbiot" in post)
check("postinst enables and starts the service",
      "systemctl enable symbiotd.service" in post and
      "systemctl start symbiotd.service" in post)

postrm = directives((ROOT / "packaging/debian/postrm").read_text())
check("purge removes the store and config",
      "rm -rf /var/lib/symbiot" in postrm and "rm -rf /etc/symbiot" in postrm)

# --- D-057: nothing demo in the package -----------------------------------
if DEB.exists():
    contents = subprocess.run(["dpkg-deb", "--contents", str(DEB)],
                              capture_output=True, text=True).stdout
    check("package carries no scenarios or .jsonl fixtures",
          "scenarios" not in contents and ".jsonl" not in contents)
    check("package carries no tools/dev", "tools/dev" not in contents)
    check("package ships the tool descriptors the registry needs",
          contents.count("/usr/share/symbiot/tools/") >= 4)
    check("package ships both binaries",
          "/usr/bin/symbiotd" in contents and "/usr/bin/symbiot" in contents)
    check("package ships the unit", "symbiotd.service" in contents)
else:
    print(f"  skip {DEB} not built")

print(f"\n{len(ok)} passed, {len(bad)} failed")
sys.exit(1 if bad else 0)
