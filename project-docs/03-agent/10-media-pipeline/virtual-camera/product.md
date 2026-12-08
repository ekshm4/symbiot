# Product Spec: Virtual Camera

**Section:** 03-agent/10-media-pipeline · **Spec:** virtual-camera
**Contracts:** module-interface@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Create a 'Symbiot Cam' virtual camera that apps use instead of the real camera, fed by the real camera through Symbiot's local processing.

## Problem
To blur backgrounds or delay frames privately, Symbiot must sit between the physical camera and apps (prototype: "my app → video10", "v4l2loopback ✓").

## Goals
- v4l2loopback device creation (root, in symbiotd)
- Frame pump real cam → loopback (mediad)
- Frame delay 0–10 frames
- Mirror
- Start/stop on demand

## Non-goals
- Recording video
- Multiple virtual cameras in v1

## Behavior
1. `media.enable_virtual_camera {source}` loads `v4l2loopback` with `exclusive_caps=1 card_label="Symbiot Cam"` at `/dev/video10` (or the next free number) if not present; failure (module missing) returns a plain reason with the distro package name.
2. mediad opens the source camera and writes processed frames to the loopback at the source resolution and frame rate (max 1920×1080@30).
3. `frame_delay` (0–10 frames, default 3) delays output by exactly that many frames.
4. `mirror: true` flips frames horizontally.
5. When no app is reading the loopback for 10 s, mediad closes the physical camera (camera light turns off).
6. If the source camera disconnects, output switches to a static 'camera unavailable' frame and a `device/end` event is emitted.

## Plain-language layer
- "Symbiot Cam is ready. Pick 'Symbiot Cam' as your camera in your video call app."
- "frames processed locally before they reach the call — nothing is uploaded."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `media.enable_virtual_camera` | write | yes | human, remote_human, operator |
| `media.disable_virtual_camera` | write | yes | human, remote_human, operator |
| `media.camera_status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `media.set_camera_options` | write | yes | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `device/connection` | virtual camera created |
| `device/end` | source lost |

## Config
Under `[modules.media]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `camera.source` | path | `/dev/video0` | — |
| `camera.frame_delay` | int | `3` | 0–10 |
| `camera.mirror` | bool | `false` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
