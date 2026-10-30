# Contract: ML Dataset and Model

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/11 ml-engine, 01-frontend/08 ml-labeling-ui, 03-agent/03 (receives anomaly scores)

## 1. Labels (human only)

```json
{ "event_id": "01J…", "label": "normal|suspicious|anomaly|exclude",
  "by": {"type": "human", "id": "app:ek-laptop"}, "at": "…",
  "source": "manual|accepted_suggestion|false_positive_mark" }
```

- Copilot and label-candidate rules produce **suggestions**, never labels.
- `training_ready` = labeled and not `exclude`.

## 2. Gate

Training unlocks when `training_ready` labeled events ≥ **1,000**
(prototype). UI text: *"Gate met — N labeled events (≥ 1,000)"* /
*"Gate not met — N / 1,000 to unlock training"*.

## 3. Export

Path: `~/.symbiot/exports/ds_<YYYYMMDD>.jsonl` (written by the App from a
streamed `ml.export_dataset` tool result). One line per event:

```json
{ "event": { …event-schema v1, redacted… }, "label": "suspicious", "features": { … } }
```

Only labeled + training_ready events. Export never includes redacted values.

## 4. Features (v1)

Numeric vector per process-network event: hour-of-day (sin/cos), dest port
bucket, dest is-new-for-process, process rarity (runs/7 days), parent
rarity, signed flag, bytes out (log), connection count/5 min, geo
is-new-country, dns name entropy. Exact list and order fixed in 03-agent/11
tech spec and versioned as `features.version`.

## 5. Model

```json
{ "tag": "v4", "algorithm": "isolation_forest", "trees": 200,
  "sample_size": 256, "features_version": "1",
  "trained_at": "…", "trained_on": { "events": 1240, "dataset": "ds_20260709" },
  "threshold": -0.50,
  "metrics": { "anomaly_rate": 0.031, "train_seconds": 41 },
  "status": "inactive|active|retired", "size_bytes": 0 }
```

- Stored under `/var/lib/symbiot/models/<tag>/`.
- A new model is **never auto-activated** (prototype); activation is a
  `model_change` action requiring confirmation.
- Weights never leave the machine (no export tool for weights in v1).

## 6. Scoring output

The active model scores eligible events and emits `ml` events; scores below
threshold produce an alert with `detector.type = ml` (alert-schema).
