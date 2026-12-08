"""Generate group READMEs, COVERAGE.md, DECISIONS-NEEDED.md and the top-level README from the tree itself.

Run from the code repo root:
    python3 project-docs/tools/docs/toolcov.py      # refresh tool -> screen coverage
    python3 project-docs/tools/docs/gen_docs.py     # regenerate the generated files
    python3 project-docs/tools/docs/check_docs.py   # must print "clean"
maps.json holds the old-path -> new-path maps from the 2026-09 rebuild (COVERAGE §1-3).
"""
import os, re, json
HERE = os.path.dirname(os.path.abspath(__file__))          # tools/docs
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))      # repo root
M = json.load(open(os.path.join(HERE, "maps.json")))
TC = json.load(open(os.path.join(HERE, "toolcov.json")))

def rd(p): return open(os.path.join(ROOT, p)).read()
def wr(p, t): open(os.path.join(ROOT, p), "w").write(t)
def sections(g): return sorted(x for x in os.listdir(os.path.join(ROOT, g)) if os.path.isdir(os.path.join(ROOT, g, x)) and x != "diagrams")
def specs(g, s): return sorted(x for x in os.listdir(os.path.join(ROOT, g, s)) if os.path.isdir(os.path.join(ROOT, g, s, x)))
def is_new(g, s, sp): return "New in the rebuild" in rd(f"{g}/{s}/{sp}/product.md")
def is_upd(g, s, sp): return "Updated in the rebuild" in rd(f"{g}/{s}/{sp}/product.md")
def behaviors(p):
    t = rd(p); b = t.split("## Behavior\n")[1].split("\n## ")[0]
    return len(re.findall(r"^\d+\. ", b, re.M))
def tests(p):
    t = rd(p); b = t.split("## Testing")[1]
    return len(re.findall(r"^\| \d+ \| `", b, re.M))
def purpose(p):
    m = re.search(r"## Purpose\n(.*?)\n", rd(p)); return m.group(1).strip() if m else ""

GROUPS = {
    "01-frontend": ("Frontend — the App's screens", "The React screens of the Symbiot App (Tauri webview). They never touch the OS; every Agent capability goes through `AgentClient` and every change through `ActionUI`. Start with `DESIGN-BRIEF.md` for the visual system.", "- `DESIGN-BRIEF.md` — the full Claude Design prompt for every screen (tiers 0–8).\n"),
    "02-backend": ("Backend — the App's Rust side", "The Rust side of the Tauri App, running with the user's normal privileges: connections to Agents, the AI engine, the coding runtime and the App's own local data. The webview never holds keys or secrets.", ""),
    "03-agent": ("Agent — `symbiotd`, in build order", "The headless Rust daemon on every protected machine — the Wazuh agent and the Wazuh manager in one (see `00-foundation/AGENT-VS-WAZUH.md`). `AGENT-LIFECYCLE.md` walks from install to uninstall.", "- `AGENT-LIFECYCLE.md` — install → start → harden → self-protect → update → uninstall.\n"),
}
totals = {}
for g, (title, lede, extra) in GROUPS.items():
    rows = []; S = N = T = B = 0
    for s in sections(g):
        sp = specs(g, s); new = [x for x in sp if is_new(g, s, x)]
        te = 0
        if g == "03-agent":
            m = re.search(r"## Tools exposed\n(.*?)\n## ", rd(f"{g}/{s}/SECTION.md"), re.S)
            te = len(re.findall(r"^\| `", m.group(1), re.M)) if m else 0
        b = sum(behaviors(f"{g}/{s}/{x}/product.md") for x in sp)
        pur = purpose(f"{g}/{s}/SECTION.md"); pur = pur if len(pur) < 170 else pur[:167].rsplit(" ", 1)[0] + "…"
        rows.append(f"| `{s}` | {len(sp)} | {len(new) or '—'} | {b} |" + (f" {te} |" if g == "03-agent" else "") + f" {pur} |")
        S += len(sp); N += len(new); T += te; B += b
    hdr = "| Section | Specs | New | Behaviors |" + (" Tools |" if g == "03-agent" else "") + " Purpose |\n|---|--:|--:|--:|" + ("--:|" if g == "03-agent" else "") + "---|"
    tot = f"| **Total** | **{S}** | **{N}** | **{B}** |" + (f" **{T}** |" if g == "03-agent" else "") + " |"
    wr(f"{g}/README.md", f"""# {title}

{lede}

{hdr}
{chr(10).join(rows)}
{tot}

## In this folder
{extra}- `<nn>-<section>/SECTION.md` — the brief a build agent starts from (owned paths, contracts, mocks, build order, tools, acceptance, do-not-touch).
- `<nn>-<section>/<spec>/product.md` — what and why: numbered testable behavior, plain-language strings, tools, states.
- `<nn>-<section>/<spec>/tech.md` — greenfield plan: target files, units, one named test per behavior.

Sections depend only on `00-foundation` contracts and mocks, never on each other's code (P10).
""")
    totals[g] = (S, N, B, T)
int_specs = specs("", "99-integration") if False else sorted(x for x in os.listdir(os.path.join(ROOT, "99-integration")) if os.path.isdir(os.path.join(ROOT, "99-integration", x)))
int_b = sum(behaviors(f"99-integration/{x}/product.md") for x in int_specs)

# ------------------------------------------------------------------ tree
def tree():
    out = ["project-docs/"]
    top = ["README.md", "AGENTS.md", "CLAUDE.md", "MASTER-PLAN.md", "SECURITY.md", "COVERAGE.md", "DECISIONS-NEEDED.md", "00-foundation", "10-discovery", "15-design", "20-increments", "prompts", "01-frontend", "02-backend", "03-agent", "99-integration", "80-go-to-market", "90-operations", "artifacts", "tools"]
    def walk(path, prefix, depth):
        full = os.path.join(ROOT, path)
        entries = sorted(os.listdir(full), key=lambda x: (os.path.isdir(os.path.join(full, x)) and x not in ("contracts", "design", "mocks", "diagrams", "archive"), x))
        files = [e for e in entries if os.path.isfile(os.path.join(full, e)) and e != ".gitkeep"]
        dirs = [e for e in entries if os.path.isdir(os.path.join(full, e))]
        # spec folders: show only name + marker
        items = files + dirs
        for i, e in enumerate(items):
            last = i == len(items) - 1
            conn = "└── " if last else "├── "
            ep = os.path.join(path, e)
            if os.path.isdir(os.path.join(ROOT, ep)):
                if ep.count("/") == 1 and ep.split("/")[0] in ("01-frontend", "02-backend", "03-agent") and os.path.exists(os.path.join(ROOT, ep, "SECTION.md")):
                    k = len([x for x in os.listdir(os.path.join(ROOT, ep)) if os.path.isdir(os.path.join(ROOT, ep, x))])
                    out.append(f"{prefix}{conn}{e}/  ({k} specs)")
                elif os.path.exists(os.path.join(ROOT, ep, "product.md")):
                    pt = rd(f"{ep}/product.md")
                    mark = "  (NEW)" if "New in the rebuild" in pt else ("  (UPDATED)" if "Updated in the rebuild" in pt else "")
                    out.append(f"{prefix}{conn}{e}/{mark}")
                else:
                    out.append(f"{prefix}{conn}{e}/")
                    walk(ep, prefix + ("    " if last else "│   "), depth + 1)
            else:
                if path.count("/") >= 1 and e in ("SECTION.md",):
                    continue
                out.append(f"{prefix}{conn}{e}")
    for i, e in enumerate(top):
        last = i == len(top) - 1
        conn = "└── " if last else "├── "
        if os.path.isdir(os.path.join(ROOT, e)):
            out.append(f"{conn}{e}/")
            walk(e, "    " if last else "│   ", 1)
        else:
            out.append(f"{conn}{e}")
    return "\n".join(out)

# ------------------------------------------------------------------ increment status
def nbeh(spec):
    t = rd(f"{spec}/product.md"); b = t.split("## Behavior\n")[1].split("\n## ")[0]
    return len(re.findall(r"^\d+\. ", b, re.M))
ROW = re.compile(r"^\| `((?:01-frontend|02-backend|03-agent|99-integration)/[a-z0-9/-]+)` \| ([^|]+) \|", re.M)
STATUS = {}  # spec -> list of (label, behaviors cell)
INC_DIR = os.path.join(ROOT, "20-increments")
for d in sorted(os.listdir(INC_DIR)):
    f = os.path.join(INC_DIR, d, "INCREMENT.md")
    if os.path.exists(f):
        lab = "inc-" + d.split("-")[1]
        for sp, cell in ROW.findall(open(f).read()):
            STATUS.setdefault(sp, []).append((lab, cell.strip()))
_rq = rd("20-increments/RETURN-QUEUE.md")
_ch = re.split(r"^## (\d+)\. ", _rq, flags=re.M)
for i in range(1, len(_ch), 2):
    for sp, cell in ROW.findall(_ch[i + 1]):
        STATUS.setdefault(sp, []).append((f"queue #{_ch[i]}", cell.strip()))

# ------------------------------------------------------------------ COVERAGE.md
inv_spec = {v: k for k, v in M["specmap"].items()}
lines = ["# Coverage", "",
         "Proof that nothing from the original spec set was lost, what was added, and that every Agent tool has a screen.", "",
         "## 1. Section aliases (old ID → new location)", "",
         "Old IDs still appear in some prose and mean the same section.", "",
         "| Old ID | New location |", "|---|---|"]
alias_rows = []
for old, new in sorted(M["secmap"].items()):
    if old in ("app/02-connection-manager", "app/05-ai-layer", "app/06-coding-agent"):
        fe = {"app/02-connection-manager": "01-frontend/02-connections-ui", "app/05-ai-layer": "01-frontend/05-ai-ui", "app/06-coding-agent": "01-frontend/06-terminal-and-coding-ui"}[old]
        alias_rows.append(f"| `{old}` (`{old[:6]}`) | split: `{fe}` (screens) + `{new}` (Rust side) |")
    else:
        alias_rows.append(f"| `{old}` (`{old[:len(old.split('/')[0])+3]}`) | `{new}` |")
lines += alias_rows + ["| `00-shared` | `00-foundation` |", "| `99-integration` | `99-integration` |", ""]
lines += ["## 2. Every original spec (122) → new path", "", "| Original | New | Status |", "|---|---|---|"]
for old in sorted(M["specmap"]):
    new = M["specmap"][old]
    g, s, sp = new.split("/") if new.count("/") == 2 else (new.split("/")[0], "", new.split("/")[-1])
    st = "updated" if os.path.exists(os.path.join(ROOT, new, "product.md")) and "Updated in the rebuild" in rd(f"{new}/product.md") else "moved"
    lines.append(f"| `{old}` | `{new}` | {st} |")
lines += ["", "## 3. Other original files", "", "| Original | New |", "|---|---|"]
for old, new in sorted(M["filemap"].items()):
    if old.endswith(("product.md", "tech.md")) and "/" in old and old.count("/") >= 2 and not old.startswith("00-shared"):
        continue
    lines.append(f"| `{old}` | `{new}` |")
lines += ["", "(Each original `SECTION.md` of a split section is kept in `00-foundation/archive/`; new `SECTION.md` files were written for both halves.)", ""]
lines += ["## 4. New in the rebuild", "", "| Spec | Behaviors | Tests | Decision |", "|---|--:|--:|---|"]
new_count = 0
for g in ["01-frontend", "02-backend", "03-agent", "99-integration"]:
    for s in (sections(g) if g != "99-integration" else []):
        for sp in specs(g, s):
            if is_new(g, s, sp):
                new_count += 1
                d = re.search(r"\*\*Decisions:\*\* ([^\n]*)", rd(f"{g}/{s}/{sp}/product.md")).group(1)
                lines.append(f"| `{g}/{s}/{sp}` | {behaviors(f'{g}/{s}/{sp}/product.md')} | {tests(f'{g}/{s}/{sp}/tech.md')} | {d} |")
lines += ["", "New documents: `README.md`, `COVERAGE.md`, `DECISIONS-NEEDED.md`, `00-foundation/AGENT-VS-WAZUH.md`, `00-foundation/CHANGES-rebuild.md`, `00-foundation/diagrams/*`, `01-frontend/DESIGN-BRIEF.md`, `01-frontend/README.md`, `02-backend/README.md`, `03-agent/README.md`, `03-agent/AGENT-LIFECYCLE.md`, and `SECTION.md` for the new and split sections.", ""]
# tool coverage
lines += ["## 5. Tool coverage (D-051)", "",
          f"All {len(TC['tools'])} Agent tools, with the App specs that call them. Before the rebuild, 90 of 155 tools had no screen.", "",
          "| Tool | Effect | Defined in | Called from |", "|---|---|---|---|"]
palette_only = {"ml.score_event": "Debug tool: the anomaly score is already carried on every event and shown in the details view; scoring one event by hand is available from the command palette's generated form."}
for t in sorted(TC["tools"]):
    info = TC["tools"][t]; callers = TC["cov"][t]
    where = ", ".join(f"`{c}`" for c in sorted(set(x.split("/SECTION")[0] for x in callers))[:4]) + (" …" if len(set(callers)) > 4 else "")
    if not callers: where = f"**palette-only** — {palette_only.get(t, 'reason missing')}"
    lines.append(f"| `{t}` | {info['effect']} | `{info['spec']}` | {where} |")
lines += ["", "## 6. Build status by increment (D-063 to D-065)", "",
          "Where every spec's behaviors are built: `inc-0`, `inc-1` and `inc-2` make up v1; `queue #n` is a group in `20-increments/RETURN-QUEUE.md`. Behavior numbers are in brackets when a spec is split. Source of truth: `20-increments/`.", "",
          "| Spec | Behaviors | Built in |", "|---|--:|---|"]
_specs_all = []
for g in ["01-frontend", "02-backend", "03-agent"]:
    for sec in sections(g):
        for sp in specs(g, sec): _specs_all.append(f"{g}/{sec}/{sp}")
_specs_all += [f"99-integration/{x}" for x in int_specs]
for sp in _specs_all:
    st = STATUS.get(sp, [])
    cell = " · ".join(lab if c == "all" else f"{lab} [{c}]" for lab, c in st) or "**not placed**"
    lines.append(f"| `{sp}` | {nbeh(sp)} | {cell} |")
wr("COVERAGE.md", "\n".join(lines) + "\n")

# ------------------------------------------------------------------ DECISIONS-NEEDED.md
dl = rd("00-foundation/decisions-log.md")
entries = re.findall(r"### (D-\d+) — ([^\n]+)\n- \*\*Status:\*\* ([^\n]+)", dl)
proposed = [(i, n, s) for i, n, s in entries if s.startswith("Proposed")]
dep = {}
for root, _, files in os.walk(ROOT):
    for f in files:
        if f not in ("product.md", "SECTION.md"): continue
        p = os.path.relpath(os.path.join(root, f), ROOT)
        if p.startswith("00-foundation"): continue
        t = open(os.path.join(root, f)).read()
        m = re.search(r"\*\*Decisions:\*\* ([^\n]*)", t) or re.search(r"## Decisions relied on\n([^\n]*)", t)
        if not m: continue
        for d in re.findall(r"D-\d+", m.group(1)):
            dep.setdefault(d, set()).add(os.path.dirname(p) if f == "product.md" else os.path.dirname(p) + " (section)")
out = ["# Decisions needed from Ek", "",
       "A section cannot be handed to a build agent while it relies on a Proposed decision (`00-foundation/definition-of-ready.md`). Accept, amend or reject each one below in `00-foundation/decisions-log.md`.", "",
       f"**{len(proposed)} Proposed decisions.** New ones from the rebuild are marked.", "",
       "| Decision | Title | Blocks (sections and specs that rely on it) |", "|---|---|---|"]
newids = {"D-045", "D-046", "D-047", "D-050", "D-051"}
for i, n, s in proposed:
    users = sorted(dep.get(i, []))
    shown = ", ".join(f"`{u}`" for u in users[:6]) + (f" and {len(users)-6} more" if len(users) > 6 else "")
    out.append(f"| {i}{' (new)' if i in newids else ''} | {n} | {shown or '—'} |")
out += ["", "## Settled in the rebuild", "", "| Decision | Status |", "|---|---|"]
for i, n, s in entries:
    if i in ("D-044", "D-048", "D-049", "D-052", "D-071"):
        out.append(f"| {i} — {n} | {s} |")
out += ["", "## Suggested order", "",
        "1. Platform and safety basics that most sections rely on: D-015 (platforms), D-017 (no unattended auto-response), D-030, D-032, D-042.",
        "2. The App shape: D-021, D-022, D-025, D-026, D-041, D-043.",
        "3. Network and privacy: D-028 (TLS interception) before the Deep Inspection Console; D-045 (route probing) after a privacy review.",
        "4. Scope additions from the rebuild: D-046 (compliance), D-047 (cloud sources), D-050 (local saved commands), D-051 (tool coverage rule).",
        "",
        "**Accept first:** the planning decisions from Wave 1 and Pass A shape everything else. They are D-059 (principle order), D-061 (scope frozen after testing), D-062 (persona), D-063 (increments; frontend → backend → agent), D-064 (phased scope; amends D-014), D-065 (spec library + increments) and D-066 (prompts folder).", ""]
wr("DECISIONS-NEEDED.md", "\n".join(out))

# ------------------------------------------------------------------ top README
fe, be, ag = totals["01-frontend"], totals["02-backend"], totals["03-agent"]
total_specs = fe[0] + be[0] + ag[0] + len(int_specs)
total_b = fe[2] + be[2] + ag[2] + int_b
V1 = {sp for sp, st in STATUS.items() if any(l.startswith("inc-") for l, _ in st)}
V1_SPECS = len(V1)
V1_B = sum((nbeh(sp) if c == "all" else sum((int(b) - int(a) + 1) if "–" in x else 1 for x in c.split(",") for a, b in [((x.strip().split("–") + [x.strip()])[:2])] )) for sp, st in STATUS.items() for l, c in st if l.startswith("inc-"))
readme = f"""# Symbiot — Documentation, Plans and Prompts

**See everything. Share nothing.** A local-first security and observability
cockpit for Linux: a light Agent (`symbiotd`) on every machine, and a
desktop App that shows what every program is doing, explains anything
unusual in one plain sentence, and lets you act safely.

## Where things stand (2026-10-30)

| | |
|---|---|
| **Stage** | Pre-release implementation and validation. See the root README and `../docs/GPT-HANDOFF.md` for working code and verification limits. |
| **Next gate** | Validation gate (`10-discovery/VALIDATION-PLAN.md` §4, D-061) |
| **Active planning increment** | none; the owner has separately authorized implementation in the code repository. |
| **v1** | increments 0 → 1 → 2: {V1_SPECS} specs, {V1_B} of {total_b} behaviors. The rest waits in a ranked return queue. Nothing is deleted. |
| **Build order** | inside every increment: frontend → backend → agent → integration (D-063) |
| **Waiting on Ek** | `DECISIONS-NEEDED.md` and the `NEEDS EK` markers (Ops Agent T4 lists them) |

## Read in this order

Agents (Claude Code and others) start with **`AGENTS.md`**; `CLAUDE.md` points to it.

1. **`MASTER-PLAN.md`**: why the project is shaped this way, and what
   comes next.
2. **`10-discovery/README.md`**: how we find out whether it's worth
   building, and for whom.
3. **`15-design/README.md`**: the design versions, and how a new one
   flows into the specs.
4. **`20-increments/README.md`**: what gets built, in which order, and the
   return queue.
5. **`00-foundation/BUILD-PLAN.md`**: the rules for building. Then
   `vision.md`, `principles.md`, `decisions-log.md`.
6. **`prompts/README.md`**: every prompt an agent runs, and when to use it.
7. The spec library (`01-frontend`, `02-backend`, `03-agent`,
   `99-integration`): only the specs the active increment pulls.

## Layout

| Folder | What | Specs | Behaviors |
|--------|------|------:|----------:|
| `00-foundation/` | vision, principles, decisions, build plan, **contracts**, design tokens, mocks, diagrams | — | — |
| `10-discovery/` | opportunity, personas, interview and test scripts, demo build, validation gate; historical spike evidence is archived outside this checkout | — | — |
| `15-design/` | Claude Design versions (v1, v2), screen → spec map, design log, and the adoption loop | — | — |
| `20-increments/` | increments 0–2 (v1) and the ranked return queue; every behavior placed exactly once | — | — |
| `prompts/` | design, build, discovery, planning and ops prompts, each with inputs, outputs and gate | — | — |
| `01-frontend/` | spec library: the App's screens (React); full design brief in `DESIGN-BRIEF.md` | {fe[0]} | {fe[2]} |
| `02-backend/` | spec library: the App's Rust side | {be[0]} | {be[2]} |
| `03-agent/` | spec library: `symbiotd` + CLI, a Wazuh-style agent and manager in one daemon | {ag[0]} | {ag[2]} |
| `99-integration/` | spec library: wiring, end-to-end tests, packaging, release | {len(int_specs)} | {int_b} |
| `80-go-to-market/` | trust documents now; positioning, scope, pricing and launch after the gate | — | — |
| `90-operations/` | the Ops Agent (project automation with approval gates) | — | — |
| `artifacts/` | sources of the claude.ai pages: Test Tracker, Architecture Diagrams (+ rendered images) | — | — |
| `tools/docs/` | `check_docs.py` (CI runs it), `gen_docs.py` (generated files), `toolcov.py` | — | — |
| | | **{total_specs}** | **{total_b}** |

Every spec is a `product.md` (what and why, numbered behaviors, plain
language) and a `tech.md` (plan, one named test per behavior), following
`00-foundation/spec-template.md`. The Agent exposes {ag[3]} tools; each is
called by a screen or marked palette-only (`COVERAGE.md` §5).
`COVERAGE.md` §6 shows where every spec is built.

## History

- `00-foundation/CHANGES-rebuild.md`: the rebuild (frontend → backend →
  agent docs, 30 new specs)
- `00-foundation/CHANGES-wave1.md`: discovery, trust and the Ops Agent
- `00-foundation/CHANGES-passA.md`: increments, the return queue and the
  prompts folder
- `00-foundation/CHANGES-passB.md`: the global assistant, model-adaptive AI
  and the design handoff

Generated files (`README.md`, `COVERAGE.md`, `DECISIONS-NEEDED.md`, group
READMEs) come from `tools/docs/gen_docs.py`. Edit the generator, not the
output.

## File tree

```
{tree()}
```

Every section folder also holds its `SECTION.md`; every spec folder holds
`product.md` and `tech.md`. Spec-library sections are shown with their spec count; see `COVERAGE.md` for every spec.
`90-operations/reports/`, `feedback/` and `runs/` are created by the Ops Agent's first runs.

## Sources
- The standalone prototype (`Symbiot_App__standalone.html`) — every feature it shows is specced.
- Wazuh (`wazuh/wazuh` @ `6513e55`), Warp and Wireshark — clean-room references
  only, used by the planning agent via `00-foundation/reference-map.md`; no
  code or content copied. Build agents do not read that file.
"""
wr("README.md", readme)
print("generated:", totals, "integration", len(int_specs), int_b, "new", new_count)
