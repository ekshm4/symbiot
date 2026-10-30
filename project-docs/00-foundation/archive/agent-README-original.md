# Symbiot Agent (`symbiotd`) — Documentation, Batch 2

Headless Rust daemon: capture, analysis, detection, response, storage, Tool API and CLI.
Every section is independent: it depends only on `00-foundation` contracts and is
tested against `symbiot-testkit` fakes and the shared mocks.

| Section | Specs | Tools | Purpose |
|---------|------:|------:|---------|
| `01-runtime` | 6 | 8 | The body of `symbiotd` |
| `02-capture-core` | 8 | 0 | See what the machine does as it happens |
| `03-event-pipeline` | 5 | 12 | Turn the raw flood of observations into trustworthy, enriched, stored events and alerts |
| `04-action-executor` | 5 | 8 | The only place where anything changes on a machine |
| `05-detection-modules` | 5 | 21 | Five modules that spot threats as they happen |
| `06-assessment-modules` | 5 | 25 | Five modules that check how safe the machine is set up, not just what it does |
| `07-collection-modules` | 4 | 11 | Four modules that collect what capture can't see directly |
| `08-response-modules` | 4 | 25 | Four modules that act when something is wrong — always through PLAN → CONFIRM → EXECUTE |
| `09-traffic-and-privacy` | 5 | 17 | See and control what apps send over the web |
| `10-media-pipeline` | 4 | 11 | Private camera and microphone control from the prototype |
| `11-ml-engine` | 5 | 15 | Symbiot learns what is normal for *this* machine from the user's own labels |
| `12-tool-api` | 6 | 2 | The one door into the Agent |
| `13-cli` | 3 | 0 | The `symbiot` command |
| **Total** | **65** | **155** | |

## How each folder is organised
- `SECTION.md` — the brief a build agent starts from (owned paths, contracts, mocks, build order, tools, acceptance, do-not-touch)
- `<spec>/product.md` — what and why (numbered, testable behavior; plain-language strings; tools; events; config)
- `<spec>/tech.md` — greenfield plan: target files, implementation units, one named test per behavior item

## Suggested build order (all can run in parallel after 00-foundation)
1. Start first (highest risk / most depended on): `02-capture-core`, `12-tool-api`, `01-runtime`
2. Then: `03-event-pipeline`, `04-action-executor`
3. Modules in any order: `05` → `11`
4. `13-cli` (needs only mock-agent)

## Before handoff
- Sections list the Proposed decisions they rely on; those must be Accepted first (definition-of-ready.md).
- Changes made to `00-foundation` during Batch 2 are listed in `00-foundation/CHANGES-batch2.md`.
