# Product Spec: Anomaly Scoring

**Section:** 03-agent/11-ml-engine · **Spec:** anomaly-scoring
**Contracts:** operator-permissions@1.2.0, ml-dataset-and-model@1.0.0, module-interface@1.1.0, agent-internal-interfaces@1.0.0, alert-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Score live process-network events with the active model and emit `ml` events; the shipped rule turns scores below threshold into alerts.

## Problem
The prototype's "ANOMALY FLAGGED — SHELL · score −0.62 · threshold −0.50 · detected locally by isolation forest v3 — the LLM only explains".

## Goals
- Online feature extraction
- Score eligible events
- Emit `ml/info`
- Ship rule SYM-ML-0001

## Non-goals
- Explaining scores in language (App AI 'Explain')
- Scoring every event category (v1: network/connection + process/start only)

## Behavior
1. With an active model, each `network/connection` and `process/start` event is scored in < 50 µs and an `ml/info` event with `ml.score`, `ml.threshold`, `ml.is_anomaly`, `ml.model.version` and `ml.features_ref` is emitted only when `is_anomaly` is true or the score is within 0.05 of the threshold.
2. Rule SYM-ML-0001 (shipped by this module) turns `ml.is_anomaly == true` into an alert with category `anomaly` (or `exfiltration` when outbound to a first-seen country), severity 3 (4 if also first-seen destination for the process).
3. The alert's technical title includes score and threshold; its plain summary names the program and destination ("from a program you rarely run at this hour" when the hour feature dominates).
4. Feature extraction state (rarity counters) is bounded to 50k processes (LRU).
5. Scoring is skipped (counted) under capture pause or when no model is active.

## Plain-language layer
- "ANOMALY FLAGGED — outbound 4242 → 91.207.4.18 from a program you rarely run at this hour · [EXPLAIN (LLM)] [MARK FALSE POSITIVE]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `ml.score_event` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `ml/info` | anomaly or near-threshold score |

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
