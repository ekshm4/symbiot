# Product Spec: Media Controls (Video and Audio Editors)

**Section:** 01-frontend/08-feature-views · **Spec:** media-controls-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0, ml-dataset-and-model@1.0.0, rule-format@1.0.0, event-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
EDIT VIDEO and EDIT AUDIO editors: background none/blur/replace, blur strength, frame delay, mirror, capture-opens logging; input device, gain, noise suppression, routing and monitor; plus the camera/mic access log.

## Problem
Prototype media modals.

## Goals
- Video editor
- Audio editor
- Access log view
- Local-only notice

## Non-goals
- Video preview recording

## Behavior
1. EDIT VIDEO shows feed info (e.g. "4 participants · 1280×720 → virtual cam /dev/video10"), BACKGROUND NONE/BLUR/REPLACE, BLUR STRENGTH slider, FRAME DELAY, MIRROR, CAPTURE OPENS toggle, APPLY/CLOSE.
2. EDIT AUDIO shows INPUT DEVICE, GAIN, NOISE SUPPRESSION, ROUTING (MONITOR, SINK 1, SINK 2), and "mic access by <apps> is logged to capture".
3. APPLY submits the changed media tools via ActionUI.
4. The notice "frames processed locally by MY APP before they reach the call — nothing is uploaded." is always visible in the video editor.
5. The access log lists app, device, start, duration from `media.access_log`.
6. Turning the Symbiot virtual camera or virtual microphone off (`media.disable_virtual_camera`, `media.disable_virtual_mic`) goes through ActionUI and returns apps to the real device.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `media.camera_status / list_audio_devices / access_log` | read |
| `media.set_video_effect / set_camera_options / set_audio_options / set_audio_routing / enable_*` | via ActionUI |
| `media.disable_virtual_camera / disable_virtual_mic` | via ActionUI (added in the rebuild) |

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Modal`, `Segmented`, `Slider`, `Toggle`, `DataTable`
- States to design: virtual camera off, on, degraded, mediad not running
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
