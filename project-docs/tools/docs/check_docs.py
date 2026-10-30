#!/usr/bin/env python3
"""Repo checks for the Symbiot documentation set.

Run from the repository root: python3 project-docs/tools/docs/check_docs.py
Exit code 0 = clean, 1 = problems found. No network, no dependencies.

Checks:
  1. dangling doc paths (a path written in any .md that does not exist)
  2. every spec has as many named tests as behaviors (DoR)
  3. no spec has more than 10 behaviors (DoR)
  4. every D-xxx mentioned anywhere exists in decisions-log.md
  5. every SECTION.md spec list matches its folders
  6. every fixture scenario named in a SECTION.md exists in fixtures.md
  7. every behavior of every spec is placed exactly once: in one increment
     (20-increments/*/INCREMENT.md) or one return-queue group (RETURN-QUEUE.md)
  8. every prompt in prompts/ starts with Serves / Inputs / Outputs / Gate
It also reports (not a failure) how many NEEDS EK markers are open.
Used by the Ops Agent tasks T2 and T3 (90-operations/OPS-AGENT.md).
"""
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
GROUPS = ("00-foundation", "01-frontend", "02-backend", "03-agent", "10-discovery", "15-design",
          "20-increments", "80-go-to-market", "90-operations", "99-integration", "prompts")
SPEC_GROUPS = ("01-frontend", "02-backend", "03-agent", "99-integration")
SKIP_DIRS = ("archive", ".git", "node_modules")


def read(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        return f.read()


def md_files():
    for root, dirs, files in os.walk(ROOT):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        for f in files:
            if f.endswith(".md"):
                yield os.path.relpath(os.path.join(root, f), ROOT)


problems = []
PLANNED = set()
_pp = os.path.join(ROOT, "tools", "docs", "planned-paths.txt")
if os.path.exists(_pp):
    PLANNED = {l.strip() for l in open(_pp, encoding="utf-8") if l.strip() and not l.startswith("#")}
path_re = re.compile(r"(?<![\w/.-])((?:%s)(?:/[A-Za-z0-9_.*-]+)*)" % "|".join(GROUPS))

# 1. dangling paths
for rel in md_files():
    if "templates/" in rel:
        continue
    for m in path_re.finditer(read(rel)):
        ref = m.group(1).rstrip(".,")
        if "*" in ref or ref in PLANNED or any(ref.startswith(x + "/") for x in PLANNED):
            continue
        parts = ref.split("/")
        if len(parts) >= 2 and re.fullmatch(r"\d\d", parts[1]):  # short alias like 03-agent/02
            group = os.path.join(ROOT, parts[0])
            if not any(x.startswith(parts[1] + "-") for x in os.listdir(group)):
                problems.append(f"dangling alias {ref} in {rel}")
            continue
        if not (os.path.exists(os.path.join(ROOT, ref)) or os.path.exists(os.path.join(ROOT, ref + ".md"))):
            problems.append(f"dangling path {ref} in {rel}")

# 2-3. behaviors vs tests
spec_count = 0
for g in SPEC_GROUPS:
    for root, _, files in os.walk(os.path.join(ROOT, g)):
        if "product.md" not in files:
            continue
        rel = os.path.relpath(root, ROOT)
        spec_count += 1
        p, t = read(rel + "/product.md"), read(rel + "/tech.md")
        beh = p.split("## Behavior\n")[1].split("\n## ")[0] if "## Behavior\n" in p else ""
        b = len(re.findall(r"^\d+\. ", beh, re.M))
        tests = t.split("## Testing")[1] if "## Testing" in t else ""
        n = len(re.findall(r"^\| \d+ \| `", tests, re.M))
        if b != n:
            problems.append(f"{rel}: {b} behaviors but {n} named tests")
        if b > 10 and ("New in the rebuild" in p or "New in wave" in p):
            problems.append(f"{rel}: {b} behaviors (limit 10)")

# 4. decision ids
known = set(re.findall(r"### (D-\d+)", read("00-foundation/decisions-log.md")))
reserved = {f"D-0{n}" for n in range(53, 57)}  # Part B, written in Wave 2
for rel in md_files():
    if "archive" in rel:
        continue
    for d in set(re.findall(r"\bD-\d{3}\b", read(rel))):
        if d not in known and d not in reserved:
            problems.append(f"unknown decision {d} in {rel}")

# 5. SECTION lists
for g in ("01-frontend", "02-backend", "03-agent"):
    for s in sorted(os.listdir(os.path.join(ROOT, g))):
        d = os.path.join(ROOT, g, s)
        if not os.path.isdir(d) or not os.path.exists(os.path.join(d, "SECTION.md")):
            continue
        listed = re.findall(r"^\d+\. `([a-z0-9-]+)/`", read(f"{g}/{s}/SECTION.md"), re.M)
        folders = sorted(x for x in os.listdir(d) if os.path.isdir(os.path.join(d, x)))
        if sorted(listed) != folders:
            problems.append(f"{g}/{s}/SECTION.md list differs from folders: {set(listed) ^ set(folders)}")

# 6. fixture scenarios
scen = set(re.findall(r"^\| `([a-z_]+)` \|", read("00-foundation/mocks/fixtures.md"), re.M))
for rel in md_files():
    if rel.endswith("SECTION.md"):
        m = re.search(r"scenarios?:? (.*)", read(rel))
        if m:
            for x in re.findall(r"`([a-z_]+)`", m.group(1)):
                if x not in scen:
                    problems.append(f"scenario {x} named in {rel} is not in fixtures.md")

# 7. increments + return queue place every behavior exactly once
def behavior_count(spec):
    p = read(spec + "/product.md")
    beh = p.split("## Behavior\n")[1].split("\n## ")[0] if "## Behavior\n" in p else ""
    return len(re.findall(r"^\d+\. ", beh, re.M))

def parse_behaviors(cell, n):
    cell = cell.strip()
    if cell == "all":
        return list(range(1, n + 1))
    out = []
    for part in cell.split(","):
        part = part.strip().replace("–", "-")
        if "-" in part:
            a, b = part.split("-")
            out += list(range(int(a), int(b) + 1))
        elif part:
            out.append(int(part))
    return out

row_re = re.compile(r"^\| `((?:01-frontend|02-backend|03-agent|99-integration)/[a-z0-9/-]+)` \| ([^|]+) \|", re.M)
inc_dir = os.path.join(ROOT, "20-increments")
placed = {}
if os.path.isdir(inc_dir):
    sources = [os.path.join("20-increments", d, "INCREMENT.md") for d in sorted(os.listdir(inc_dir))
               if os.path.exists(os.path.join(inc_dir, d, "INCREMENT.md"))]
    if os.path.exists(os.path.join(inc_dir, "RETURN-QUEUE.md")):
        sources.append("20-increments/RETURN-QUEUE.md")
    for src in sources:
        text = read(src)
        if src.endswith("RETURN-QUEUE.md"):  # group sections: "## <rank>. <name>"
            chunks = re.split(r"^## (\d+)\. ", text, flags=re.M)
            parts = [(f"{src}#group-{chunks[i]}", chunks[i + 1]) for i in range(1, len(chunks), 2)]
        else:
            parts = [(src, text)]
        for where, body in parts:
            for spec, cell in row_re.findall(body):
                if not os.path.exists(os.path.join(ROOT, spec, "product.md")):
                    problems.append(f"{where}: {spec} is not a spec")
                    continue
                n = behavior_count(spec)
                try:
                    nums = parse_behaviors(cell, n)
                except ValueError:
                    problems.append(f"{where}: cannot read behaviors '{cell.strip()}' for {spec}")
                    continue
                for i in nums:
                    if i < 1 or i > n:
                        problems.append(f"{where}: {spec} has no behavior {i} (it has {n})")
                    placed.setdefault(spec, {}).setdefault(i, []).append(where)
    for g in SPEC_GROUPS:
        for root, _, files in os.walk(os.path.join(ROOT, g)):
            if "product.md" not in files:
                continue
            spec = os.path.relpath(root, ROOT)
            n = behavior_count(spec)
            for i in range(1, n + 1):
                w = placed.get(spec, {}).get(i, [])
                if len(w) == 0:
                    problems.append(f"{spec} behavior {i} is in no increment or queue group")
                elif len(w) > 1:
                    problems.append(f"{spec} behavior {i} is placed twice: {w}")

# 8. prompt headers
pdir = os.path.join(ROOT, "prompts")
if os.path.isdir(pdir):
    for root, _, files in os.walk(pdir):
        for f in files:
            if f.endswith(".md") and f != "README.md":
                rel = os.path.relpath(os.path.join(root, f), ROOT)
                head = read(rel)[:1500]
                for label in ("**Serves:**", "**Inputs:**", "**Outputs:**", "**Gate:**"):
                    if label not in head:
                        problems.append(f"{rel}: missing {label} in its header")

needs = sum(read(rel).count("NEEDS EK") for rel in md_files())
placed_n = sum(len(v) for v in placed.values())
print(f"specs: {spec_count} | behaviors placed: {placed_n} | decisions: {len(known)} | open NEEDS EK markers: {needs}")
if problems:
    print(f"{len(problems)} problem(s):")
    for p in sorted(set(problems)):
        print("  -", p)
    sys.exit(1)
print("clean")
