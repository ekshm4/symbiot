# 90-operations

How the project runs itself between Ek's working sessions.

| Path | What |
|------|------|
| `OPS-AGENT.md` | the Ops Agent: tasks T1–T10, where each runs, hard limits (D-058), failure handling, rollout |
| `../prompts/ops/` | one standalone prompt per task, safe to run in a fresh session (moved to the root `prompts/` folder, D-066) |
| `reports/` | weekly and monthly reports (created by T4, T6, T8, T10) |
| `feedback/` | weekly feedback triage (created by T5) |
| `runs/` | one short log per run |

The checks behind T2 and T3 are in `tools/docs/check_docs.py` and run in CI
(`.github/workflows/docs-check.yml`).
