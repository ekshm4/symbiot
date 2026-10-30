# Product Spec: Audio Routing

**Section:** 03-agent/10-media-pipeline · **Spec:** audio-routing
**Contracts:** module-interface@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Offer a 'Symbiot Mic' with gain and noise suppression, and route audio to chosen outputs, using PipeWire in the user session.

## Problem
The prototype's audio editor controls input device, gain, noise suppression and routing to sinks with monitoring.

## Goals
- Virtual source 'Symbiot Mic'
- Gain 0–200%
- Noise suppression (RNNoise-style, local)
- Output routing and monitor

## Non-goals
- Recording audio
- System-wide EQ

## Behavior
1. `media.enable_virtual_mic {input}` creates a PipeWire virtual source named "Symbiot Mic" fed from the chosen input through gain and optional noise suppression.
2. Gain applies in 1% steps from 0–200%; the default is 100%.
3. Noise suppression uses `nnnoiseless` (pure Rust RNNoise port) at 48 kHz; toggling takes effect within 100 ms.
4. `media.set_audio_routing {sink, monitor}` links the chosen output sink; `monitor: true` also plays the processed mic to the monitor sink.
5. Added latency from processing is < 20 ms.

## Plain-language layer
- "INPUT DEVICE: USB Audio CODEC · GAIN 72% · NOISE SUPPRESSION on · ROUTING: Sink 2 · MONITOR"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `media.enable_virtual_mic` | write | yes | human, remote_human, operator |
| `media.disable_virtual_mic` | write | yes | human, remote_human, operator |
| `media.set_audio_options` | write | yes | human, remote_human, operator |
| `media.set_audio_routing` | write | yes | human, remote_human, operator |
| `media.list_audio_devices` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
None.

## Config
Under `[modules.media]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `audio.input` | string | `(default source)` | — |
| `audio.gain_pct` | int | `100` | 0–200 |
| `audio.noise_suppression` | bool | `true` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
