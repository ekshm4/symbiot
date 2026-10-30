# Changes in Wave 1: discovery, trust and operations (2026-10-01)

The plan was checked against Marty Cagan's *Inspired*. The main finding:
the set described **how** to build Symbiot in detail, but had no way to
find out **whether** to build it, **for whom**, and **how small** v1 can
be. Wave 1 adds that, plus the trust documents and the Ops Agent.

**No spec was changed.** Still 152 specs, 925 behaviors and tests, and 170
tools.

## New folders

- **`10-discovery/`**
  - `OPPORTUNITY-ASSESSMENT.md`
  - `PERSONAS.md`
  - `CHARTER-USERS.md`
  - `INTERVIEW-AND-TEST-GUIDE.md`
  - `DEMO-BUILD.md`
  - [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md)
  - `VALIDATION-PLAN.md`
  - `templates/`, `results/`
- **`80-go-to-market/`**
  - `trust/WHAT-LEAVES-YOUR-MACHINE.md`
  - `trust/SECURITY-OVERVIEW.md`
  - a README listing the Wave 2 documents and what each one waits for
- **`90-operations/`**
  - `OPS-AGENT.md`
  - ten task prompts, T1 to T10 (moved to the root `prompts/ops/` folder in Pass A)
- **`tools/docs/check_docs.py`**
  - one script that checks paths, behaviors vs tests, decision IDs, section
    lists and fixture names
  - `planned-paths.txt` lists paths that are referenced on purpose before
    they exist
- **`.github/workflows/docs-check.yml`**: runs the checker on every PR and
  push.
- **`SECURITY.md`** at the repo root: vulnerability reporting policy.

## Changed foundation files

- `principles.md` gains "When principles conflict": hard lines plus a
  ranked order (D-059).
- `vision.md` notes that v1 has one primary persona (D-062).
- `decisions-log.md`:
  - D-057 to D-062 added, all Proposed
  - D-053 to D-056 reserved for the Part B items in Wave 2

## Practices from *Inspired* now covered

| Practice (chapter) | Where |
|--------------------|-------|
| Opportunity assessment (11) | `10-discovery/OPPORTUNITY-ASSESSMENT.md` |
| Discovery before execution (12, 28) | D-061, `VALIDATION-PLAN.md` |
| Ranked product principles (13) | `principles.md`, D-059 |
| Charter user program (15) | `CHARTER-USERS.md` |
| Personas, including who it's not for (17) | `PERSONAS.md`, D-062 |
| Prototype as the spec; minimal product (18, 20) | `DEMO-BUILD.md` L0, D-061 |
| Feasibility, usability and value checks (21) | [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md), `VALIDATION-PLAN.md` |
| Prototype testing technique (22) | `INTERVIEW-AND-TEST-GUIDE.md` |
| Beware of specials (32, 38) | D-060 |
| Emotion; Lovers vs Irrationals (34, 35) | `PERSONAS.md`, `CHARTER-USERS.md` §3 |
| Worry list (41) | Ops Agent T10 |
| Gentle deployment, rapid response (24, 25) | planned: `RELEASE-AND-UPDATE.md`, `LAUNCH-KIT.md` (Wave 2) |

## Findings worth a look

- **Per-program blocking.** `response.block_ip` blocks addresses, but users
  of tools like Little Snitch expect to block **a program**. This is tested
  in spike S4 and in prototype task T4.
- **Kernel floor.** Little Snitch for Linux reports eBPF verifier limits
  below kernel 6.12, while D-015 promises 5.15+. Spike S1 checks this
  first.
- **Demo home location.** The `globe_session` fixture uses Paris as home,
  but `route_hops` starts in Rwanda. `DEMO-BUILD.md` §2.2 asks for one
  choice.
- **No auto-update in v1.** `install-and-service` lists auto-update as
  "later", so the release and update process is a Wave 2 document.
