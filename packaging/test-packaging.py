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
def run_with_fake_uname(script, args, fake_release):
    """Run a script with a stubbed `uname`, so an old kernel can be simulated.

    This is the only way to exercise "refuses an old kernel" on a machine that
    has a new one, and the refusal is the whole point of the check.
    """
    with tempfile.TemporaryDirectory() as d:
        stub = Path(d, "uname")
        stub.write_text(f'#!/bin/sh\n[ "$1" = "-r" ] && echo "{fake_release}" || /bin/uname "$@"\n')
        stub.chmod(0o755)
        env = dict(os.environ, PATH=f"{d}:{os.environ['PATH']}")
        return subprocess.run(["/bin/sh", str(script)] + args,
                              capture_output=True, text=True, env=env)


def run_preinst(fake_release):
    return run_with_fake_uname(ROOT / "packaging/debian/preinst", ["install"], fake_release)


def run_preflight(fake_release=None):
    """The SHIPPED script, which is what a user runs by hand before installing."""
    script = ROOT / "packaging/preflight/preflight.sh"
    if fake_release is None:
        return subprocess.run(["/bin/sh", str(script)], capture_output=True, text=True)
    return run_with_fake_uname(script, [], fake_release)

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

# ---------------------------------------------------------------- preflight.sh
#
# preinst INLINES this logic, because in preinst the package is not unpacked
# yet and /usr/share/symbiot/preflight.sh does not exist. That is correct and
# documented — and it means the same rules live in two files, which can drift.
# These checks cover the shipped script on its own AND pin the two together.
print("\npreflight.sh (install-and-service behaviour 2)")

pf = run_preflight()
check("preflight.sh reports ok on this machine", pf.returncode == 0,
      (pf.stdout + pf.stderr).strip().splitlines()[-1] if (pf.stdout + pf.stderr).strip() else "no output")
check("and says what it verified rather than only exiting 0",
      "preflight ok" in pf.stdout and "BTF" in pf.stdout,
      pf.stdout.strip())

old = run_preflight("5.4.0-200-generic")
check("preflight.sh refuses a 5.4 kernel", old.returncode != 0,
      f"exit {old.returncode}")
check("and names the requirement and that nothing was installed",
      "5.15" in old.stderr and "Nothing has been installed" in old.stderr,
      old.stderr.strip().splitlines()[0] if old.stderr.strip() else "no stderr")

junk = run_preflight("not-a-version")
check("preflight.sh refuses an unparseable release rather than guessing",
      junk.returncode != 0, f"exit {junk.returncode}")

pf_text = (ROOT / "packaging/preflight/preflight.sh").read_text()
pre_text = (ROOT / "packaging/debian/preinst").read_text()
for needle, what in [
    ("5.15", "the same minimum kernel"),
    ("/sys/kernel/btf/vmlinux", "the same BTF path"),
    ("/sys/fs/cgroup/cgroup.controllers", "the same cgroup v2 probe"),
]:
    check(f"preflight.sh and preinst name {what}",
          needle in pf_text and needle in pre_text,
          f"preflight.sh: {needle in pf_text}, preinst: {needle in pre_text}")

if DEB.exists():
    check("package ships preflight.sh so a user can run it before installing",
          "/usr/share/symbiot/preflight.sh" in contents)
    # Ubuntu 24.04 and later refuse bwrap a user namespace by default, so
    # without this profile IN THE PACKAGE the coding agent's sandbox cannot be
    # created on a current Ubuntu at all — and a sandbox people have to read a
    # README to get is one most of them will not have.
    check("package ships the bwrap AppArmor profile",
          "/etc/apparmor.d/symbiot-bwrap" in contents)

post_text = (ROOT / "packaging/debian/postinst").read_text()
rm_text = (ROOT / "packaging/debian/postrm").read_text()
check("postinst loads the AppArmor profile",
      "apparmor_parser -r" in post_text)
check("a failure to load it does not fail the install",
      "could not load the bwrap AppArmor profile" in post_text)
check("postrm unloads and removes the profile",
      "apparmor_parser -R" in rm_text and "rm -f /etc/apparmor.d/symbiot-bwrap" in rm_text)
# `case` does not fall through in sh: a shared remove|purge branch for the
# profile would have made a purge skip the data it must delete.
check("purge still deletes the store after the profile block was added",
      rm_text.index("remove|purge)") < rm_text.index("rm -rf /var/lib/symbiot")
      and "\n    purge)" in rm_text)

# The App's own .deb, when one has been built. Tauri derives its package name
# from productName, and "Symbiot" lowercases to `symbiot` — which is THIS
# package's name, so installing one would replace the other. The App is a
# separate package that depends on this one.
APP_DEB = ROOT / "app/src-tauri/target/release/bundle/deb"
app_debs = sorted(APP_DEB.glob("*.deb")) if APP_DEB.is_dir() else []
if app_debs:
    import subprocess
    fields = subprocess.run(["dpkg-deb", "-f", str(app_debs[-1]), "Package", "Depends",
                             "Description"], capture_output=True, text=True).stdout
    app_pkg = ""
    for line in fields.splitlines():
        if line.startswith("Package:"):
            app_pkg = line.split(":", 1)[1].strip()
    check("the App's package name does not collide with the Agent's",
          app_pkg and app_pkg != "symbiot", f"App is `{app_pkg}`, Agent is `symbiot`")
    check("the App depends on the Agent package",
          "symbiot" in fields.split("Depends:")[-1] if "Depends:" in fields else False,
          fields.split("Depends:")[-1].splitlines()[0].strip() if "Depends:" in fields else "no Depends")
    check("the App's package has a real description",
          "(none)" not in fields,
          "description is `(none)`" if "(none)" in fields else "")

print(f"\n{len(ok)} passed, {len(bad)} failed")
sys.exit(1 if bad else 0)
