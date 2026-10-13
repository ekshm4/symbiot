#!/usr/bin/env python3
"""`99-integration/release-checklist` — the gate, behaviours 1 to 6.

This is meant to FAIL until the artefacts exist. A release checklist that
passes on an empty repo is not a checklist, so each item reports what is
missing by name rather than a count.

Behaviour 4 (the manual review pass) cannot be automated and is reported as
a human item that must be recorded; everything else is checked.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DOCS = os.path.join(os.path.dirname(ROOT), "symbiot-docs")

# Behaviour 5's list, verbatim from the spec.
USER_DOCS = {
    "install": "install guide",
    "what-symbiot-does": "what Symbiot does",
    "answering-an-alert": "answering an alert",
    "adding-a-machine": "adding a machine",
    "adding-an-ai-model": "adding an AI model",
    "privacy": "privacy statement: what stays local, what a cloud model sends",
}

# Behaviour 3's bundled data. Matched on a normalised form, so the document
# can spell each one the way its owner does ("Public Suffix List") rather
# than however this list happens to be punctuated.
ATTRIBUTION = ["MITRE ATT&CK", "Natural Earth", "GeoIP", "public suffix", "segmentation"]


def _norm(text):
    return re.sub(r"[^a-z0-9]+", " ", text.lower())


def check(name, ok, detail=""):
    print(f"  [{'x' if ok else ' '}] {name}" + (f" — {detail}" if detail else ""))
    return ok


def main():
    results = {}

    print("1. release gate")
    rel = os.path.join(ROOT, "RELEASE.md")
    has_rel = os.path.exists(rel)
    text = open(rel, encoding="utf-8").read() if has_rel else ""
    results["release_gate_checklist"] = all([
        check("RELEASE.md exists", has_rel),
        check("names the Proposed-decision block", "Proposed" in text),
        check("names the safety e2e suite", "safety" in text.lower()),
        check("names the performance budget", "budget" in text.lower()),
    ])

    print("2. license and clean-room report")
    lic = os.path.join(ROOT, "packaging", "LICENSES.md")
    has_lic = os.path.exists(lic)
    ltext = open(lic, encoding="utf-8").read() if has_lic else ""
    gen = subprocess.run([sys.executable, os.path.join(ROOT, "tools", "dev", "licenses.py")],
                         capture_output=True, text=True)
    copyleft_clean = "copyleft flagged:    0" in gen.stdout
    results["license_and_cleanroom_report"] = all([
        check("packaging/LICENSES.md exists", has_lic),
        check("no copyleft reaches Symbiot's own code", copyleft_clean,
              gen.stdout.strip().splitlines()[1] if gen.stdout else "generator failed"),
        check("clean-room attestation present",
              "Wazuh" in ltext and "Warp" in ltext and "clean-room" in ltext.lower()),
        check("no dependency has an undetermined license",
              "license not determined: 0" in ltext),
    ])

    print("3. attribution for bundled data")
    found = {a: any(_norm(a) in _norm(open(os.path.join(dp, f), encoding="utf-8",
                                           errors="replace").read())
                    for dp, _dn, fs in os.walk(os.path.join(ROOT, "packaging"))
                    for f in fs if f.endswith(".md"))
             for a in ATTRIBUTION}
    missing = [a for a, ok in found.items() if not ok]
    results["attribution_present"] = check(
        "every bundled data source is attributed", not missing,
        f"missing: {', '.join(missing)}" if missing else "")

    print("4. manual review pass (cannot be automated)")
    rev = os.path.join(ROOT, "packaging", "MANUAL-REVIEW.md")
    results["manual_review_recorded"] = check(
        "packaging/MANUAL-REVIEW.md records a review", os.path.exists(rev),
        "a human must do this pass and record it")

    print("5. user-facing docs")
    docdir = os.path.join(ROOT, "docs")
    present = set()
    if os.path.isdir(docdir):
        for f in os.listdir(docdir):
            for slug in USER_DOCS:
                if slug in f:
                    present.add(slug)
    missing = [USER_DOCS[s] for s in USER_DOCS if s not in present]
    results["user_docs_present"] = check(
        "all six user docs exist", not missing,
        f"missing: {'; '.join(missing)}" if missing else "")

    print("6. known limitations")
    kl = os.path.join(ROOT, "packaging", "KNOWN-LIMITATIONS.md")
    ktext = open(kl, encoding="utf-8").read() if os.path.exists(kl) else ""
    results["known_limitations"] = all([
        check("packaging/KNOWN-LIMITATIONS.md exists", bool(ktext)),
        # A limitations list nobody filled in is worse than none: it reads as
        # "we checked and there are none".
        check("it is not a stub", ktext.count("\n- ") >= 10,
              f"{ktext.count(chr(10) + '- ')} items"),
        check("it names the kernel floor", "5.15" in ktext),
        check("it names what is not built", "not built" in ktext.lower()),
    ])

    print()
    passed = sum(1 for v in results.values() if v)
    for k, v in results.items():
        print(f"{'PASS' if v else 'FAIL'}  {k}")
    print(f"\n{passed} of {len(results)} release-checklist items pass.")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
