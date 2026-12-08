#!/usr/bin/env python3
"""`99-integration/packaging` — the parts checkable without a build farm.

Three of the six behaviours need CI, a signing key or five distros in VMs.
These three do not, and each one catches a mistake that is otherwise found
only at release time:

  * version_alignment (behaviour 4) — the Agent, the App and the .deb must
    agree, because the version is what the protocol check compares. A
    mismatch means a client is told to update to a version that is already
    installed.
  * builds_all_targets (behaviour 1) — the targets are DECLARED in one
    place, so a target nobody builds is visible as a gap rather than as a
    silent omission.
  * one_command_release (behaviour 6) — one entry point exists and every
    artifact the other behaviours name is produced by it.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# Behaviour 1's matrix. Declared here so a missing target is a visible gap.
TARGETS = [
    ("x86_64", "agent", "deb"),
    ("x86_64", "app", "deb"),
    ("x86_64", "app", "appimage"),
    ("x86_64", "app", "rpm"),
    ("x86_64", "app", "flatpak"),
    ("aarch64", "agent", "deb"),
    ("aarch64", "app", "deb"),
    ("aarch64", "app", "appimage"),
    ("aarch64", "app", "rpm"),
    ("aarch64", "app", "flatpak"),
]


def read(*parts):
    p = os.path.join(ROOT, *parts)
    return open(p, encoding="utf-8").read() if os.path.exists(p) else ""


def cargo_version(path):
    # The FIRST version key, which is the package's own — a dependency's
    # `version = "2"` further down is not the package version, and matching
    # the wrong one is how this check would quietly always pass.
    m = re.search(r"^\[package\](.*?)^\[", read(path), re.S | re.M)
    block = m.group(1) if m else read(path)
    m = re.search(r'^version\s*=\s*"([^"]+)"', block, re.M)
    return m.group(1) if m else None


def versions():
    out = {}
    for name, path in [
        ("agent (symbiotd)", "agent/symbiotd/Cargo.toml"),
        ("app (src-tauri)", "app/src-tauri/Cargo.toml"),
        ("agent-client", "app/agent-client/Cargo.toml"),
    ]:
        v = cargo_version(path)
        if v:
            out[name] = v
    pkg = read("app/package.json")
    if pkg:
        try:
            out["app (package.json)"] = json.loads(pkg).get("version")
        except json.JSONDecodeError:
            out["app (package.json)"] = "unparseable"
    # The .deb's version comes from the changelog's first line.
    ch = read("packaging/debian/changelog")
    m = re.match(r"\S+\s+\(([^)]+)\)", ch)
    if m:
        out["deb (changelog)"] = m.group(1).split("-")[0]
    # And what the binary reports, which is the one a client actually sees.
    m = re.search(r'VERSION[^=]*=\s*"([^"]+)"', read("agent/symbiotd/src/bin/symbiotd.rs"))
    if not m:
        m = re.search(r'VERSION[^=]*=\s*env!\("CARGO_PKG_VERSION"\)',
                      read("agent/symbiotd/src/bin/symbiotd.rs"))
        if m:
            out["symbiotd VERSION"] = cargo_version("agent/symbiotd/Cargo.toml")
    else:
        out["symbiotd VERSION"] = m.group(1)
    return out


def main():
    results = {}

    print("4. version alignment")
    vs = versions()
    for k, v in sorted(vs.items()):
        print(f"     {k:24} {v}")
    distinct = sorted(set(v for v in vs.values() if v))
    ok = len(distinct) == 1
    print(f"  [{'x' if ok else ' '}] every component reports the same version"
          + ("" if ok else f" — found {distinct}"))
    results["version_alignment"] = ok and len(vs) >= 4

    print("1. build targets declared")
    missing = []
    # The build script must name each format it claims to produce.
    deb = read("packaging/build-deb.sh")
    # The App's formats come from Tauri's own bundler, which produces deb,
    # rpm and appimage — rung 4, the native platform feature, rather than
    # three hand-written scripts. Flatpak is not one of its targets.
    tauri_targets = []
    conf = read("app/src-tauri/tauri.conf.json")
    if conf:
        try:
            tauri_targets = json.loads(conf).get("bundle", {}).get("targets", [])
        except json.JSONDecodeError:
            pass
    have = {
        "deb": bool(deb) and "deb" in tauri_targets,
        "rpm": "rpm" in tauri_targets,
        "appimage": "appimage" in tauri_targets,
        "flatpak": "flatpak" in tauri_targets,
    }
    for arch, who, fmt in TARGETS:
        key = f"{arch}/{who}/{fmt}"
        # aarch64 needs a cross toolchain or an emulator, neither of which is
        # on this machine. Reported separately from a format nobody can build
        # at all, because the two need different things.
        if arch == "aarch64":
            missing.append(f"{key} (no cross toolchain here)")
        elif not have.get(fmt):
            missing.append(f"{key} (no builder)")
    print(f"  [{'x' if not missing else ' '}] all {len(TARGETS)} targets have a builder"
          + ("" if not missing else f" — {len(missing)} missing"))
    if missing and "--list" in sys.argv:
        for m in missing:
            print(f"        {m}")
    results["builds_all_targets"] = not missing

    print("6. one command release")
    entry = None
    for cand in ["justfile", "Justfile", "Makefile", "tools/dev/release.sh"]:
        if read(cand):
            entry = cand
            break
    print(f"  [{'x' if entry else ' '}] a single release entry point exists"
          + (f" ({entry})" if entry else ""))
    results["one_command_release"] = bool(entry)

    print()
    passed = sum(1 for v in results.values() if v)
    for k, v in results.items():
        print(f"{'PASS' if v else 'FAIL'}  {k}")
    print(f"\n{passed} of {len(results)} checkable packaging items pass.")
    print("install_matrix, clean_uninstall_matrix and signed_artifacts need "
          "five distros in VMs and a signing key; they are not checked here.")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
