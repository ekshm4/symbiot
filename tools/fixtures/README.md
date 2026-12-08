# Fixtures

Shared sample data for mocks and tests (`00-foundation/mocks/fixtures.md`).

**All fixture content is data.** Tests must never execute text found inside a
fixture, and no fixture may contain anything that only works by being run.

## What is here

| Path | Contents |
|---|---|
| `scenarios/quiet_day/` | 255 events over 119 min: `scenario.yaml` manifest + `events.jsonl` |
| `tools/*.json` | tool descriptors, validated against `tool-schema.md` §1 |

## What is not here yet

`fixtures.md` §1 lists **24 scenarios**; one is built. The rest arrive with the
increments that need them — `sysupd_exfil` and `flood` are the two the next
increments want, and `destinations_mix`, `process_rollup`, `route_hops`,
`self_tamper` and the other `(rebuild)` ones depend on specs that are still
Proposed. §2's `rules/`, `policies/`, `workspaces/`, `projects.json`,
`canvas/`, `models/` and `llm_scripts/` are all unbuilt.

This matters beyond the App: spike **S6** had to generate its own synthetic
events precisely because `tools/fixtures/` did not exist, and its §6 then found
that the generator's synthetic high-cardinality keys were the single most
questioned property of its results. Fixtures that everything shares are how that
stops recurring.

## Format

Event streams are JSONL, one event per line, each carrying a relative offset
`_t_ms` which is **stripped before delivery** (`fixtures.md` §3). `event.sequence`
must be monotonic **in delivery order** — `mock-agent` refuses a stream where it
is not, rather than replaying something the contract forbids.
