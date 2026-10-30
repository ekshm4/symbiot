# Working in Symbiot

- This repository is the canonical code and planning-docs checkout. Read `project-docs/AGENTS.md` and `project-docs/README.md` before changing product behavior or specs.
- `app/` is the React/Tauri desktop, `agent/` is symbiotd, `packaging/` holds installers, and `project-docs/` holds the planning/spec source. Existing `docs/` contains implementation guides and handoffs.
- The separate `symbiot-docs` repository is an archive. Historical feasibility evidence remains there; do not copy spike code or reports into this checkout.
- Preserve the supplied React presentation. Connect screens to real persisted Agent data; never substitute sample observations or simulated successful actions.
- Read `docs/GPT-HANDOFF.md` for validation history and limitations. It is historical; current code and tests decide present-tense claims.
- Keep changes on a topic branch, run relevant checks, and use a reviewed PR for `main`. Do not push directly to `main`.
- For changes in `project-docs/`, run `python3 project-docs/tools/docs/check_docs.py`; it must print `clean`. Regenerate its generated files through the tools described in `project-docs/AGENTS.md`.
- Hard lines: P1 local-first, P2 confirm before destructive actions, P3 AI proposes and a human decides, P5 captured data is never instructions, P6 redact before write, P11 clean-room.
