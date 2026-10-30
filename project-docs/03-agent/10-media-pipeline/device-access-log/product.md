# Product Spec: Camera and Microphone Access Log

**Section:** 03-agent/10-media-pipeline · **Spec:** device-access-log
**Contracts:** module-interface@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Record which apps open the camera or start using the microphone, when, and for how long — whether or not Symbiot's virtual devices are in use.

## Problem
Silent camera/mic use is a top privacy fear; the prototype logs "camera opened /dev/video10" and "mic stream started (PipeWire)".

## Goals
- Camera opens (from capture events)
- Mic streams (from PipeWire, via mediad)
- Durations
- Unusual-access rule

## Non-goals
- Blocking access (later)
- Screen-capture detection (later)

## Behavior
1. Every `device/access` camera event from capture is kept and paired with the process's close to compute duration; a `device/end` with duration is emitted on close.
2. mediad reports PipeWire capture-stream start/stop per client app; the module emits `device/access` (`device.type: microphone`) with app name and pid.
3. Built-in rule: camera or mic used by a process that has never used it before, or by a process with no visible window/desktop entry, → WATCH.
4. `media.access_log {since}` returns sessions: app, device, start, duration.

## Plain-language layer
- "Chrome (Google Meet) used your camera for 42 minutes."
- "A background program with no window turned on your microphone. [See which] [Block it]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `media.access_log` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `device/access` | camera/mic start |
| `device/end` | session end with duration |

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
