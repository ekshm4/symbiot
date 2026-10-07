#!/usr/bin/env python3
"""Generate the build-progress page from MEASURED results only.

Everything on the page comes from a command that ran: `cargo test` output for
unit and integration tests, and the guest serial logs for acceptance checks.
Nothing is hand-entered, because a progress page whose numbers are typed in by
hand tells you what someone believed rather than what the code does.

What this is NOT: the 925-test tracker in symbiot-docs/artifacts/test-tracker.
That one lists every named test in the specs, including the ones nothing has
been written for yet, and its status is clicked by hand. Mapping these results
onto those names needs a spec-test-to-real-test mapping that does not exist, so
this page reports only what it can observe and says how much that is.

Usage: tools/dev/progress.py [--no-tests]   (--no-tests reuses the last run)
"""
import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT_DIR = os.path.join(ROOT, "tools", "dev", "progress")
CACHE = os.path.join(OUT_DIR, "data.json")

# (crate dir, cargo features) — the Agent is built both ways on purpose: eBPF is
# off by default so a stable toolchain can build it, and the fallback tests only
# mean something when they run in a build that has the feature too.
SUITES = [
    ("agent/symbiotd", []),
    ("agent/symbiotd", ["ebpf"]),
    ("agent/ebpf-probe", []),
]

# Suites that are not cargo. Each is (label, argv, line pattern); the pattern's
# `status` and `name` groups say what passed. These were invisible on the page
# while only `cargo test` was read, which made the page undercount what is
# actually verified.
SCRIPT_SUITES = [
    (
        "packaging (test-packaging.py)",
        ["python3", "packaging/test-packaging.py"],
        ".",
        re.compile(r"^\s{2}(?P<status>ok|FAIL)\s+(?P<name>.+?)(?: — .*)?$"),
    ),
    (
        # The App's suite. It was missing entirely, so the page reported the
        # Agent's tests as if they were the whole project — 424 of them were
        # invisible.
        "app (vitest)",
        # Run it the way a developer runs it, FROM app/. An earlier version
        # invoked it from the repo root with --prefix and --root, and reported
        # one failure that does not reproduce: the suite is green run normally,
        # three times in isolation and three times in full. Reaching for odd
        # flags to avoid a `cd` produced a result about the flags.
        ["npx", "vitest", "run", "--reporter=verbose"],
        "app",
        re.compile(r"^\s*(?P<status>✓|×)\s+(?P<name>\S+ > .+?)(?:\s+\d+ms)?$"),
    ),
]

TEST_LINE = re.compile(r"^test (?P<name>[\w:@<>\- ]+?) \.\.\. (?P<status>ok|FAILED|ignored)")
SUITE_LINE = re.compile(r"^\s*Running (?:unittests )?(?P<path>\S+)")
CHECK_LINE = re.compile(
    r"^(?P<prefix>[A-Z][A-Z_]*)_CHECK\s+(?P<status>ok|no|note)\s+(?P<what>.+?)(?: — (?P<detail>.*))?$"
)
SUMMARY_LINE = re.compile(r"^[A-Z][A-Z_]*_SUMMARY\s+(?P<json>\{.*\})\s*$")
DONE_LINE = re.compile(r"^[A-Z][A-Z_]*_DONE\s*$")


def run_tests():
    """Run each suite and collect every individual test name and result."""
    out = []
    for crate, features in SUITES:
        label = crate.split("/")[-1] + (" +ebpf" if features else " (default)")
        cmd = ["cargo", "test", "--offline"]
        if features:
            cmd += ["--features", ",".join(features)]
        print(f"  {label}: {' '.join(cmd)}", file=sys.stderr)
        # stderr MERGED into stdout, not concatenated after it. cargo prints
        # "Running <binary>" on stderr and the test results on stdout, so
        # concatenating put every test line before every Running line and the
        # file each test belongs to was always "?".
        p = subprocess.run(
            cmd, cwd=os.path.join(ROOT, crate),
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, timeout=1800,
        )
        binary = "?"
        for line in p.stdout.splitlines():
            m = SUITE_LINE.match(line)
            if m:
                binary = os.path.basename(m.group("path")).split("-")[0] or "lib"
                continue
            m = TEST_LINE.match(line)
            if m:
                out.append({
                    "build": label,
                    "file": binary,
                    "name": m.group("name").strip(),
                    "status": {"ok": "pass", "FAILED": "fail", "ignored": "skip"}[
                        m.group("status")
                    ],
                })
        if p.returncode != 0 and not any(t["status"] == "fail" for t in out):
            # A non-zero exit with no failed test means the suite did not build.
            out.append({"build": label, "file": "(build)", "status": "fail",
                        "name": "the suite compiles and runs"})

    for label, argv, cwd, pattern in SCRIPT_SUITES:
        print(f"  {label}: {' '.join(argv)} (in {cwd})", file=sys.stderr)
        p = subprocess.run(argv, cwd=os.path.join(ROOT, cwd), stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True, timeout=1800)
        found = 0
        for line in p.stdout.splitlines():
            m = pattern.match(line)
            if not m:
                continue
            found += 1
            out.append({
                "build": label,
                "file": argv[-1].split("/")[-1],
                "name": m.group("name").strip(),
                "status": "pass" if m.group("status") in ("ok", "✓") else "fail",
            })
        if found == 0:
            # A suite that printed nothing matchable has not been verified, and
            # silently contributing zero tests is how a page overstates health.
            out.append({"build": label, "file": argv[-1].split("/")[-1],
                        "status": "fail",
                        "name": "the suite ran and reported checks"})
    return out


def read_acceptance():
    """Parse the guest serial logs. Each log is one guest run of one script."""
    logs = os.path.join(ROOT, "packaging", "logs")
    runs = []
    if not os.path.isdir(logs):
        return runs
    for fn in sorted(os.listdir(logs)):
        if not fn.startswith("guest-") or not fn.endswith(".log"):
            continue
        path = os.path.join(logs, fn)
        checks, kernel, summary, done = [], "", None, False
        with open(path, errors="replace") as f:
            for raw in f:
                # Serial lines carry a cloud-init prefix and a trailing CR.
                line = re.sub(r"\x1b\[[0-9;]*m", "", raw.rstrip("\r\n"))
                line = re.sub(r"^.*?cloud-init\[\d+\]: ", "", line)
                line = line.strip()
                m = CHECK_LINE.match(line)
                if m:
                    checks.append({
                        "status": {"ok": "pass", "no": "fail", "note": "note"}[
                            m.group("status")
                        ],
                        "what": m.group("what").strip(),
                        "detail": (m.group("detail") or "").strip(),
                    })
                elif SUMMARY_LINE.match(line):
                    try:
                        summary = json.loads(SUMMARY_LINE.match(line).group("json"))
                    except Exception:
                        summary = None
                elif DONE_LINE.match(line):
                    done = True
                elif not kernel and re.match(r"^[A-Z][A-Z_]*_LOG \d+\.\d+", line):
                    kernel = line.split(" ", 1)[1]
        if not checks:
            continue
        stem = fn[len("guest-"):-len(".log")]
        # Is this log a COMPLETE run? A log is truncated at the start of every
        # run, so one read mid-run looks exactly like a short clean pass. The
        # script's own summary is the witness: if it is absent, or disagrees
        # with the checks actually in the log, the run is partial and the page
        # must say so rather than report a tidy green total.
        counted = {"pass": 0, "fail": 0, "note": 0}
        for c in checks:
            counted[c["status"]] += 1
        claimed = None
        if summary:
            claimed = {
                "pass": summary.get("pass", 0),
                "fail": summary.get("fail", 0),
                "note": summary.get("noted", summary.get("note", 0)),
            }
        # A script may finish correctly having deliberately skipped most of its
        # work (inc0 does this when the guest's glibc is too old for the
        # package). That run is complete, but "1 pass, 0 fail" on its own reads
        # as a full green run, so the reason travels with it.
        skipped = (summary or {}).get("skipped") or ""
        if not done or claimed is None:
            partial = "the run did not finish (no summary line in the log)"
        elif claimed != counted:
            partial = (f"the script reported {claimed} but the log holds {counted} "
                       f"— the log is truncated or the tally drifted")
        else:
            partial = ""
        runs.append({
            "run": stem,
            "kernel": kernel,
            "mtime": time.strftime("%Y-%m-%d %H:%M", time.localtime(os.path.getmtime(path))),
            "checks": checks,
            "partial": partial,
            "skipped": skipped if isinstance(skipped, str) else json.dumps(skipped),
        })
    return runs


def git_head():
    try:
        return subprocess.run(
            ["git", "log", "-1", "--format=%h %s"], cwd=ROOT,
            capture_output=True, text=True, timeout=30,
        ).stdout.strip()
    except Exception:
        return ""


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    if "--no-tests" in sys.argv and os.path.exists(CACHE):
        tests = json.load(open(CACHE))["tests"]
        print("reusing cached test results", file=sys.stderr)
    else:
        print("running test suites", file=sys.stderr)
        tests = run_tests()
    data = {
        "generated": time.strftime("%Y-%m-%d %H:%M"),
        "commit": git_head(),
        "tests": tests,
        "acceptance": read_acceptance(),
    }
    json.dump(data, open(CACHE, "w"), indent=1)
    html = open(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                             "progress-template.html")).read()
    html = html.replace("/*DATA*/null/*DATA*/", json.dumps(data))
    open(os.path.join(OUT_DIR, "index.html"), "w").write(html)
    n_fail = sum(1 for t in tests if t["status"] == "fail")
    print(f"{len(tests)} tests ({n_fail} failing), "
          f"{len(data['acceptance'])} guest runs -> {OUT_DIR}/index.html",
          file=sys.stderr)


if __name__ == "__main__":
    main()
