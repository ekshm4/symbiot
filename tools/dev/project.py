#!/usr/bin/env python3
"""Generate the project-progress page from the repos themselves.

Every figure is read from a file that is the authority for it:

  * spike verdicts from each `spikes/S<n>` branch's own RESULT.md
  * decision statuses from `00-foundation/decisions-log.md`
  * increment status and size from each `20-increments/*/INCREMENT.md`
  * the build gate from `20-increments/README.md`
  * what is and is not verified from `BUILD-STATUS.md`
  * test and acceptance totals from the data `tools/dev/progress.py` measured

Nothing is typed in. The one thing this page must not do is make the project
look further along than its own documents say — in particular, increment 0's
status is "Not started" and code exists anyway, which is a fact about the
project, not a rounding error to smooth over.

Usage: tools/dev/project.py
"""
import json
import os
import re
import subprocess
import sys
import time

CODE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DOCS = os.path.join(os.path.dirname(CODE), "symbiot-docs")
HERE = os.path.dirname(os.path.abspath(__file__))
OUT_DIR = os.path.join(HERE, "project")


def git(args, cwd=CODE):
    try:
        p = subprocess.run(["git"] + args, cwd=cwd, capture_output=True,
                           text=True, timeout=60)
        return p.stdout if p.returncode == 0 else ""
    except Exception:
        return ""


def spikes():
    """Read each spike's verdict from its own branch."""
    out = []
    for n in range(1, 13):
        text = git(["show", f"spikes/S{n}:spikes/S{n}/RESULT.md"])
        if not text:
            out.append({"id": f"S{n}", "verdict": "no result",
                        "question": "", "passmark": "", "run": ""})
            continue
        first = text.splitlines()[0]
        question = re.sub(r"^#\s*S\d+\s*[—-]\s*", "", first).strip()

        def field(label):
            m = re.search(r"\*\*" + label + r":\*\*\s*(.+)", text)
            if not m:
                return ""
            # These lines pack several fields separated by "·".
            return m.group(1).split("·")[0].strip().rstrip(".")

        # The verdict is the first bold run of capitals under "## 1. Answer".
        answer = ""
        m = re.search(r"##\s*1\.\s*Answer(.*?)(?=\n##\s|\Z)", text, re.S)
        if m:
            v = re.search(r"\*\*([A-Z][A-Z –—-]*)", m.group(1))
            if v:
                answer = v.group(1).strip().rstrip("—–-").strip()
        out.append({
            "id": f"S{n}",
            "question": question,
            "verdict": answer or "unclear",
            "passmark": field("Pass mark"),
            "run": field("Run"),
        })
    return out


def decisions():
    path = os.path.join(DOCS, "00-foundation", "decisions-log.md")
    if not os.path.exists(path):
        return {"counts": {}, "open": []}
    text = open(path, errors="replace").read()
    counts, open_ones = {}, []
    # Each decision is "### D-0nn — title" followed by "- **Status:** X · date".
    #
    # The negative lookahead skips the file's own TEMPLATE heading, `### D-0xx
    # — <title>`: `D-\d+` happily matches the "D-0" of "D-0xx", and counting
    # the template added a phantom Proposed decision — which is exactly the
    # kind of off-by-one that makes a progress page quietly wrong (it reported
    # 9 Proposed where DECISIONS-NEEDED.md says 8).
    for m in re.finditer(r"^###\s*(D-\d+)(?![0-9A-Za-z])\s*[—-]\s*(.+?)\s*$",
                         text, re.M):
        did, title = m.group(1), m.group(2)
        rest = text[m.end():m.end() + 400]
        sm = re.search(r"\*\*Status:\*\*\s*([A-Za-z]+)", rest)
        status = sm.group(1) if sm else "unknown"
        counts[status] = counts.get(status, 0) + 1
        if status == "Proposed":
            open_ones.append({"id": did, "title": title})
    return {"counts": counts, "open": open_ones}


def increments():
    base = os.path.join(DOCS, "20-increments")
    out = []
    if not os.path.isdir(base):
        return out
    for name in sorted(os.listdir(base)):
        path = os.path.join(base, name, "INCREMENT.md")
        if not os.path.exists(path):
            continue
        text = open(path, errors="replace").read()
        title = text.splitlines()[0].lstrip("# ").strip()

        def grab(label):
            m = re.search(r"\*\*" + label + r":\*\*\s*(.+)", text)
            return m.group(1).strip() if m else ""

        goal = ""
        g = re.search(r"##\s*Goal\s*\n+(.+?)(?=\n\n|\n##)", text, re.S)
        if g:
            goal = " ".join(g.group(1).split())
        out.append({
            "dir": name,
            "title": title,
            "status": grab("Status"),
            "size": grab("Size"),
            "goal": goal,
        })
    return out


def gate():
    """The project's own statement about whether building has started."""
    path = os.path.join(DOCS, "20-increments", "README.md")
    if not os.path.exists(path):
        return ""
    text = open(path, errors="replace").read()
    m = re.search(r"\*\*None yet\.\*\*(.+?)(?=\n\n)", text, re.S)
    if m:
        return "None yet. " + " ".join(m.group(1).split())
    m = re.search(r"^.*active.*$", text, re.M)
    return m.group(0).strip() if m else ""


def spec_counts():
    out = []
    for name in sorted(os.listdir(DOCS)):
        d = os.path.join(DOCS, name)
        if not os.path.isdir(d) or name.startswith(".") or name in {
            "artifacts", "prompts", "tools",
        }:
            continue
        n = sum(len([f for f in files if f.endswith(".md")])
                for _, _, files in os.walk(d))
        if n:
            out.append({"section": name, "docs": n})
    return out


def build_status():
    """Parse BUILD-STATUS.md's own tables rather than restating them."""
    path = os.path.join(CODE, "BUILD-STATUS.md")
    if not os.path.exists(path):
        return {"unverified": [], "suites": []}
    text = open(path, errors="replace").read()
    unverified, suites = [], []
    sec = None
    for line in text.splitlines():
        if line.startswith("## "):
            sec = line[3:].strip()
            continue
        if not line.startswith("|") or set(line) <= set("|- "):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if sec and sec.startswith("Not verified") and len(cells) >= 2 and cells[0]:
            unverified.append({
                "what": re.sub(r"[*`]", "", cells[0]),
                "why": re.sub(r"[*`]", "", cells[1])[:400],
            })
        elif len(cells) >= 3 and re.fullmatch(r"\*\*\d+\*\*|\d+", cells[1] or ""):
            suites.append({
                "suite": re.sub(r"[*`]", "", cells[0]),
                "n": int(cells[1].strip("*")),
                "what": re.sub(r"[*`]", "", cells[2]),
            })
    return {"unverified": unverified, "suites": suites}


def measured():
    """Totals from the measured-results data, if progress.py has run."""
    path = os.path.join(HERE, "progress", "data.json")
    if not os.path.exists(path):
        return None
    d = json.load(open(path))
    complete = [r for r in d["acceptance"] if not r["partial"] and not r["skipped"]]
    checks = [c for r in complete for c in r["checks"]]
    return {
        "generated": d["generated"],
        "tests": len(d["tests"]),
        "tests_failing": sum(1 for t in d["tests"] if t["status"] == "fail"),
        "builds": len({t["build"] for t in d["tests"]}),
        "checks": len(checks),
        "checks_failing": sum(1 for c in checks if c["status"] == "fail"),
        "runs": len(complete),
        "runs_total": len(d["acceptance"]),
    }


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    data = {
        "generated": time.strftime("%Y-%m-%d %H:%M"),
        "commit": git(["log", "-1", "--format=%h %s"]).strip(),
        "branch": git(["branch", "--show-current"]).strip(),
        "spikes": spikes(),
        "decisions": decisions(),
        "increments": increments(),
        "gate": gate(),
        "specs": spec_counts(),
        "build": build_status(),
        "measured": measured(),
    }
    json.dump(data, open(os.path.join(OUT_DIR, "data.json"), "w"), indent=1)
    html = open(os.path.join(HERE, "project-template.html")).read()
    html = html.replace("/*DATA*/null/*DATA*/", json.dumps(data))
    open(os.path.join(OUT_DIR, "index.html"), "w").write(html)
    sp = data["spikes"]
    print(f"{len(sp)} spikes, {len(data['increments'])} increments, "
          f"{sum(data['decisions']['counts'].values())} decisions, "
          f"{len(data['build']['unverified'])} unverified items "
          f"-> {OUT_DIR}/index.html", file=sys.stderr)


if __name__ == "__main__":
    main()
