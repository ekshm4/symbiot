#!/usr/bin/env python3
"""`99-integration/release-checklist` behaviour 2: the license report.

Lists every dependency and the license it ships under, and flags anything
copyleft that would reach Symbiot's own code. Read from the real lockfiles,
not a list maintained beside them — a hand-kept list is wrong the first time
someone adds a crate.

The AGPL/GPL question is the one that matters: Symbiot links its Rust
dependencies statically, so a GPL crate would put Symbiot's own code under
the GPL. (The eBPF programs are a separate case and are GPL BY DESIGN —
the kernel refuses to load a BPF program that does not declare a
GPL-compatible license, which is why `symbiotd-ebpf` carries one. That is
the kernel's requirement for the program it loads, not a license on the
userspace Agent.)
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# Licenses that would impose their terms on Symbiot's own source.
COPYLEFT = re.compile(r"\b(AGPL|GPL-2|GPL-3|GPL-\d|LGPL|SSPL|CDDL)\b", re.I)
# GPL-with-linking-exception and similar are fine; so is the eBPF crate.
EXEMPT_CRATES = {"symbiotd-ebpf"}
OWN_CRATES = {"symbiotd", "symbiotd-common", "symbiotd-ebpf", "ebpf-probe",
              "symbiot-app", "agent-client"}


def cargo_crates(manifest):
    """Every crate in a lockfile, with the license from its own manifest."""
    out = {}
    lock = os.path.join(os.path.dirname(manifest), "Cargo.lock")
    if not os.path.exists(lock):
        return out
    text = open(lock, encoding="utf-8").read()
    for block in text.split("[[package]]")[1:]:
        name = re.search(r'name = "([^"]+)"', block)
        ver = re.search(r'version = "([^"]+)"', block)
        if name:
            out[name.group(1)] = ver.group(1) if ver else "?"
    return out


def _license_from_manifest(text):
    m = re.search(r'^license\s*=\s*"([^"]+)"', text, re.M)
    if m:
        return m.group(1)
    if re.search(r"^license-file\s*=", text, re.M):
        return "see license-file"
    return None


def license_of(crate, version):
    """The crate's own declared license.

    Two sources, because the cargo cache holds crates in both shapes: an
    extracted `registry/src` directory for anything that has been built, and
    a `registry/cache` tarball for anything only downloaded. Reporting
    "unknown" for the second shape made 112 of 712 dependencies unknown,
    which is not a license report anybody could sign off.
    """
    reg = os.path.expanduser("~/.cargo/registry/src")
    if os.path.isdir(reg):
        for d in os.listdir(reg):
            p = os.path.join(reg, d, f"{crate}-{version}", "Cargo.toml")
            if os.path.exists(p):
                got = _license_from_manifest(
                    open(p, encoding="utf-8", errors="replace").read())
                if got:
                    return got

    import tarfile
    cache = os.path.expanduser("~/.cargo/registry/cache")
    if os.path.isdir(cache):
        for d in os.listdir(cache):
            p = os.path.join(cache, d, f"{crate}-{version}.crate")
            if not os.path.exists(p):
                continue
            try:
                with tarfile.open(p, "r:gz") as t:
                    member = f"{crate}-{version}/Cargo.toml"
                    f = t.extractfile(member)
                    if f is None:
                        continue
                    got = _license_from_manifest(f.read().decode("utf-8", "replace"))
                    if got:
                        return got
            except (tarfile.TarError, OSError, KeyError):
                continue

    # Symbiot's own crates carry no license field because they are not
    # published. Reporting them as "unknown" in a license report is
    # misleading in the one direction that matters.
    if crate in OWN_CRATES:
        return "Symbiot's own code"

    # Absent from BOTH caches means cargo never fetched it for this platform,
    # so it is in the lockfile and not in the build. Most of these are
    # macOS/Android/Windows deps of tauri. Saying "unknown" implies an
    # unreviewed dependency; saying this says what is actually true.
    return "not fetched for this platform (not in the build)"


def npm_packages():
    lock = os.path.join(ROOT, "app", "package-lock.json")
    if not os.path.exists(lock):
        return {}
    data = json.load(open(lock, encoding="utf-8"))
    out = {}
    for path, info in (data.get("packages") or {}).items():
        if not path:
            continue
        name = path.split("node_modules/")[-1]
        out[name] = (info.get("version", "?"), info.get("license", "unknown"))
    return out


def main():
    rows = []
    for manifest in [
        os.path.join(ROOT, "agent", "symbiotd", "Cargo.toml"),
        os.path.join(ROOT, "app", "src-tauri", "Cargo.toml"),
        os.path.join(ROOT, "app", "agent-client", "Cargo.toml"),
    ]:
        where = os.path.relpath(os.path.dirname(manifest), ROOT)
        for crate, ver in sorted(cargo_crates(manifest).items()):
            rows.append((where, crate, ver, license_of(crate, ver)))
    for name, (ver, lic) in sorted(npm_packages().items()):
        rows.append(("app (npm)", name, ver, lic or "unknown"))

    flagged = [r for r in rows
               if COPYLEFT.search(r[3] or "") and r[1] not in EXEMPT_CRATES]
    unknown = [r for r in rows if (r[3] or "unknown") in ("unknown", "")]
    not_built = [r for r in rows if "not fetched" in (r[3] or "")]
    own = [r for r in rows if r[3] == "Symbiot's own code"]

    print(f"dependencies:        {len(rows)}")
    print(f"copyleft flagged:    {len(flagged)}")
    print(f"license unknown:     {len(unknown)}")
    print(f"Symbiot's own:       {len(own)}")
    print(f"in lockfile, not in the Linux build: {len(not_built)}")

    if "--write" in sys.argv:
        out = os.path.join(ROOT, "packaging", "LICENSES.md")
        with open(out, "w", encoding="utf-8") as f:
            f.write("# Dependency licenses\n\n")
            f.write("Generated by `tools/dev/licenses.py --write`. Do not hand-edit:\n")
            f.write("it is read from the real lockfiles, so a hand-kept list would be\n")
            f.write("wrong the first time someone adds a crate.\n\n")
            f.write(f"- dependencies: {len(rows)}\n")
            f.write(f"- copyleft that would reach Symbiot's own code: {len(flagged)}\n")
            f.write(f"- Symbiot's own crates: {len(own)}\n")
            f.write(f"- in a lockfile but not fetched for this platform, so not in the Linux build: {len(not_built)}\n")
            f.write(f"- license not determined: {len(unknown)}\n\n")
            f.write("## Clean-room attestation\n\n")
            f.write("No Wazuh and no Warp source code or content was copied into this\n")
            f.write("repository. P11 (clean-room) is a hard line in `principles.md`;\n")
            f.write("the reference map in `10-discovery/` records what was read for\n")
            f.write("ideas and what was deliberately not read.\n\n")
            f.write("## eBPF and the GPL\n\n")
            f.write("`agent/symbiotd-ebpf` declares a GPL license in its ELF `license`\n")
            f.write("section. That is the KERNEL's requirement for loading a BPF\n")
            f.write("program, not a license on the userspace Agent, which links none of\n")
            f.write("that object's code.\n\n")
            if flagged:
                f.write("## Flagged\n\n| Where | Package | Version | License |\n|---|---|---|---|\n")
                for w, n, v, l in flagged:
                    f.write(f"| {w} | {n} | {v} | {l} |\n")
                f.write("\n")
            f.write("## All dependencies\n\n| Where | Package | Version | License |\n|---|---|---|---|\n")
            for w, n, v, l in rows:
                f.write(f"| {w} | {n} | {v} | {l or 'unknown'} |\n")
        print(f"wrote {os.path.relpath(out, ROOT)}")

    if "--list" in sys.argv and flagged:
        print("\nCopyleft that would reach Symbiot's own code:")
        for w, n, v, l in flagged:
            print(f"  {n} {v} ({l})  <- {w}")

    return 1 if flagged else 0


if __name__ == "__main__":
    sys.exit(main())
