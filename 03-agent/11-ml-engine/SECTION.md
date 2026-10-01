# Section: 03-agent/11-ml-engine

**Formerly:** `agent/11-ml-engine` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Symbiot learns what is normal for *this* machine from the user's own labels: stores labels and suggestions, enforces the 1,000-label training gate, exports datasets, trains isolation-forest models locally, keeps versioned models that never auto-activate, and scores live events for anomalies.

## Owns
- `crates/modules/ml/ (module id `ml`, tools `ml.*`)`
- `crates/symbiot-iforest/ (isolation forest implementation)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |
| `00-foundation/contracts/ml-dataset-and-model.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/alert-schema.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-029 (Proposed), D-037 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md` with FakeEventStore seeded from `labeling_gate` fixture
- Fixture `sysupd_exfil` for scoring

## Specs in this section (build order)
1. `label-store/` — Store human training labels on events and keep label suggestions (from rules and Copilot) separate, so only a human click commits a label.
2. `dataset-gate-and-export/` — Show dataset health, unlock training at 1,000 training-ready labels, and export the labeled dataset as JSONL for the user.
3. `model-training/` — Train an isolation-forest model locally on the user's labels, with progress, at low priority, producing a new inactive model version.
4. `model-versions/` — List models, activate one (confirmed), retire or delete old ones — and never activate anything automatically.
5. `anomaly-scoring/` — Score live process-network events with the active model and emit `ml` events; the shipped rule turns scores below threshold into alerts.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `ml.set_label` | write | label-store |
| `ml.suggest_labels` | write (suggestions only) | label-store |
| `ml.list_suggestions` | read | label-store |
| `ml.accept_suggestions` | write | label-store |
| `ml.label_stats` | read | label-store |
| `ml.dataset_health` | read | dataset-gate-and-export |
| `ml.export_dataset` | read | dataset-gate-and-export |
| `ml.train` | write | model-training |
| `ml.cancel_training` | write | model-training |
| `ml.training_status` | read | model-training |
| `ml.list_models` | read | model-versions |
| `ml.activate_model` | write | model-versions |
| `ml.retire_model` | write | model-versions |
| `ml.delete_model` | destructive | model-versions |
| `ml.score_event` | read | anomaly-scoring |

## Section budget
Scoring < 50 µs per eligible event; training 200 trees on 10k events < 60 s on a laptop, < 4 min on a Pi 4, at low priority; RSS < 100 MB during training.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Training on the `labeling_gate` fixture produces a model whose anomaly rate on the training data is within ±1% of the configured contamination
- [ ] Scoring the `sysupd_exfil` event with the fixture model gives a score below −0.50
- [ ] No model is ever activated without a confirmed plan

## Do not touch
- Rules engine (anomaly alerts come from the shipped rule SYM-ML-0001)
- Event storage internals (use EventStore)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
