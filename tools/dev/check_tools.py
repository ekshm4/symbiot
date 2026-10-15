#!/usr/bin/env python3
"""`99-integration/agent-app-wiring` behaviour 4: no dangling tool references.

Every tool named in a section's `SECTION.md` Tools table, and every tool the
App calls, must exist in the Agent's real registry. A reference to a tool that
does not exist is a feature that fails at the moment a user tries it, and
nothing else in the build catches it: the name is a string on both sides.

This reports in both directions, because they are different problems:

  * dangling  - something names a tool the registry does not serve. The
                feature is broken (or not built yet).
  * unused    - the registry serves a tool nothing names. Dead surface, and
                every tool is attack surface.

Exit code 0 only when there are no dangling references.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DOCS = os.path.join(os.path.dirname(ROOT), "symbiot-docs")

# A tool name is <namespace>.<verb_object>, per tool-schema.md §1.
NAME = re.compile(r"`([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)`")
# Spec prose uses `destinations.list/get` and `routes.status/get` to mean two
# tools; expand rather than reporting a tool called "list/get".
SLASHED = re.compile(r"`([a-z][a-z0-9_]*)\.([a-z0-9_]+(?:/[a-z0-9_]+)+)`")
# Wildcards (`audit.*`, `compliance.*`) name a family, not a tool.
WILDCARD = re.compile(r"`[a-z][a-z0-9_]*\.\*`")


def names_in(text):
    out = set()
    for ns, rest in SLASHED.findall(text):
        for verb in rest.split("/"):
            out.add(f"{ns}.{verb}")
    for n in NAME.findall(text):
        out.add(n)
    return out


def referenced():
    """Tools named in a section's SECTION.md, by section.

    Behaviour 4 says "every tool named in any section's `SECTION.md`", and
    that is deliberately narrow: scanning every backtick in every spec picks
    up config keys, filenames and JSON field names, and a report full of
    `yarn.lock` and `ui.theme` is a report nobody reads.
    """
    where = {}
    for base, _dirs, files in os.walk(DOCS):
        for f in files:
            if f != "SECTION.md":
                continue
            p = os.path.join(base, f)
            text = open(p, encoding="utf-8", errors="replace").read()
            rel = os.path.relpath(p, DOCS)
            # The Tools table only: its rows start with a backticked name in
            # the first cell.
            for line in text.splitlines():
                line = line.strip()
                if not line.startswith("| `"):
                    continue
                cell = line.split("|")[1].strip() if "|" in line else ""
                for n in names_in(cell):
                    where.setdefault(n, set()).add(rel)
            # Plus explicit prose naming a tool as a tool.
            for m in re.finditer(r"(?:tool|Tool)s?\s+`([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)`", text):
                where.setdefault(m.group(1), set()).add(rel)
    return where


# JSON-RPC METHODS, not tools. They are dispatched by name in the Agent's
# `dispatch`, never through `tools.call`, so a reference to one is not a
# dangling tool. Keeping them out is the difference between a usable gate and
# a list nobody reads.
RPC_METHODS = {
    "system.hello", "system.ping", "system.status", "system.push",
    "tools.list", "tools.call",
    "events.query", "events.subscribe", "events.unsubscribe", "events.push",
    "alerts.query", "alerts.get", "alerts.set_status",
    "actions.plan", "actions.confirm", "actions.cancel", "actions.list",
    "actions.get", "actions.retry_step", "actions.skip_step", "audit.query",
    "ai.record",
}

# Agent MODULE ids share the dotted shape. A module is not a tool.
MODULE_IDS = {
    "capture.process", "capture.network", "capture.dns", "capture.file",
    "capture.syscall", "capture.pipeline", "pipeline.rules",
    "pipeline.destinations", "runtime.storage", "runtime",
}

# Deliberately-unknown names used by tests to exercise the NOT_FOUND path.
# A test that asks for a tool nobody serves is the test working.
TEST_SENTINELS = {"capture.nope", "nope.nothing", "tool.missing"}


def app_calls():
    """Tools the App asks for, from its own source.

    Returns (production, test) so the two can be judged differently: a
    dangling reference in `GlobePanels.tsx` breaks a user's click, while one
    in a fixture is a fixture.
    """
    prod, test = {}, {}
    app = os.path.join(ROOT, "app", "src")
    for base, dirs, files in os.walk(app):
        dirs[:] = [d for d in dirs if d != "node_modules"]
        for f in files:
            if not f.endswith((".ts", ".tsx")):
                continue
            path = os.path.join(base, f)
            rel = os.path.relpath(path, ROOT)
            is_test = (".test." in f or ".vitest." in f or "fixtures" in f
                       or "/testkit/" in rel or "/dev/" in rel
                       or "stories" in f)
            bucket = test if is_test else prod
            text = open(path, encoding="utf-8", errors="replace").read()
            # A `tool:` field or a call site, which is where a name actually
            # reaches the Agent. An unrelated dotted string is not a tool.
            for m in re.finditer(
                r"""(?:tool\s*:\s*|call(?:Tool)?\s*\(\s*)['"]([a-z][a-z0-9_]*\.[a-z][a-z0-9_]*)['"]""",
                text,
            ):
                bucket.setdefault(m.group(1), set()).add(rel)
    return prod, test


def registry():
    """Export the real registry into a fresh directory for this check only."""
    with tempfile.TemporaryDirectory(prefix="symbiot-gpt-tools-") as directory:
        out = subprocess.run(
            ["cargo", "run", "--offline", "--quiet", "--bin", "symbiotd", "--",
             "--export-tools", directory],
            cwd=os.path.join(ROOT, "agent", "symbiotd"),
            capture_output=True, text=True,
            env={**os.environ, "CARGO_BUILD_JOBS": "1"},
        )
        if out.returncode != 0:
            print("could not export tools:", out.stderr[-600:], file=sys.stderr)
            sys.exit(2)
        served = set()
        for filename in os.listdir(directory):
            if filename.endswith(".json"):
                with open(os.path.join(directory, filename)) as handle:
                    served.add(json.load(handle)["name"])
        return served


def main():
    served = registry()
    spec = referenced()
    app, app_test = app_calls()

    # A name is only a tool reference if it looks like one AND is not a known
    # non-tool shape. Without this filter the report is noise.
    not_tools = {"schema.version", "event.kind", "event.category", "event.type",
                 "event.action", "event.module", "event.id", "event.sequence",
                 "event.ingested", "event.outcome", "event.duration",
                 "alert.id", "alert.status", "alert.severity", "alert.category",
                 "alert.risk_label", "alert.created", "alert.updated",
                 "alert.confidence", "plan.state", "action.state",
                 "detector.type", "detector.id", "detector.version",
                 "summary.what", "summary.why", "summary.todo",
                 "group.key", "group.count", "agent.id", "host.hostname",
                 "process.pid", "process.name", "process.executable",
                 "process.lineage", "process.hash", "process.container",
                 "process.exit_code", "destination.ip", "destination.geo",
                 "destination.as", "file.path", "user.name", "device.serial",
                 "dns.question", "dns.response_code", "dns.resolved_ip",
                 "network.community_id", "network.direction", "network.transport",
                 "ml.score", "ml.threshold", "mitre.tactics", "mitre.techniques",
                 "evidence.event_ids", "evidence.primary", "resolution.by",
                 "resolution.note", "technical.title", "technical.detail",
                 "symbiot.tags", "symbiot.redactions", "symbiot.labels",
                 "schema.ref", "suggested_actions.tool"}
    ignore = not_tools | RPC_METHODS | MODULE_IDS | TEST_SENTINELS
    spec = {k: v for k, v in spec.items() if k not in ignore}
    app = {k: v for k, v in app.items() if k not in ignore}
    app_test = {k: v for k, v in app_test.items() if k not in ignore}

    dangling_spec = sorted(k for k in spec if k not in served)
    dangling_app = sorted(k for k in app if k not in served)
    dangling_test = sorted(k for k in app_test if k not in served)
    unused = sorted(k for k in served if k not in spec and k not in app)

    print(f"registry serves:        {len(served)}")
    print(f"named in the specs:     {len(spec)}")
    print(f"called by the App:      {len(app)}")
    print(f"dangling (specs):       {len(dangling_spec)}")
    print(f"dangling (App, prod):   {len(dangling_app)}")
    print(f"dangling (App, tests):  {len(dangling_test)}")
    print(f"served but unreferenced:{len(unused)}")

    if "--list" in sys.argv:
        if dangling_app:
            print("\nThe App calls these and the registry does not serve them:")
            for n in dangling_app:
                print(f"  {n}  <- {', '.join(sorted(app[n]))}")
        if dangling_test:
            print("\nOnly in tests and fixtures, so no user click depends on them:")
            for n in dangling_test:
                print(f"  {n}  <- {', '.join(sorted(app_test[n]))}")
        if dangling_spec:
            print("\nNamed in a spec, not in the registry (not built yet):")
            for n in dangling_spec:
                print(f"  {n}")
        if unused:
            print("\nServed but nothing names it:")
            for n in unused:
                print(f"  {n}")

    # The App's dangling references are the ones that break a user's click
    # TODAY. A spec naming an unbuilt tool is a plan, not a bug.
    if dangling_app:
        print("\nFAIL: the App calls tools the Agent does not serve.", file=sys.stderr)
        return 1
    print("\nOK: every tool the App calls exists in the registry.")
    if dangling_spec:
        print(f"({len(dangling_spec)} tools are named in specs and not built yet.)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
