# Product Spec: Video Effects (blur / replace)

**Section:** 03-agent/10-media-pipeline · **Spec:** video-effects
**Contracts:** module-interface@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Blur or replace the background of the camera image locally, with adjustable blur strength.

## Problem
Background privacy on calls normally depends on each call app's cloud features; Symbiot does it locally for every app (prototype: BACKGROUND NONE/BLUR/REPLACE, BLUR STRENGTH 62%).

## Goals
- Person segmentation model run locally
- Blur with strength 0–100%
- Replace with a user image
- No network access

## Non-goals
- Face beautification/filters
- Cloud models

## Behavior
1. Background mode is one of `none`, `blur`, `replace`; switching takes effect within 2 frames.
2. Segmentation uses a bundled open-license person-segmentation ONNX model run with `tract` (CPU) or ONNX Runtime GPU when available; the model file hash is verified at load.
3. Blur strength maps 0–100% to Gaussian sigma 0–25 px at 720p.
4. `replace` uses an image from `~/.local/share/symbiot/backgrounds/` scaled to cover.
5. If processing falls behind by > 3 frames, the pipeline lowers segmentation resolution before dropping frames, and reports `degraded` in camera status.
6. mediad makes no network connections (enforced by systemd unit `IPAddressDeny=any` and verified in tests).

## Plain-language layer
- "BACKGROUND: None · Blur · Replace"
- "Blur strength 62%"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `media.set_video_effect` | write | yes | human, remote_human, operator |

## Events and alerts produced
None.

## Config
Under `[modules.media]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `camera.background` | enum none|blur|replace | `none` | — |
| `camera.blur_strength` | int | `62` | 0–100 |
| `camera.replace_image` | path | `(unset)` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
