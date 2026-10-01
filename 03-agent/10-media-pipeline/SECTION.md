# Section: 03-agent/10-media-pipeline

**Formerly:** `agent/10-media-pipeline` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Private camera and microphone control from the prototype: a Symbiot virtual camera with local background blur/replace, frame delay and mirror; microphone gain, noise suppression and routing; and a log of every app that opens the camera or microphone. Frames and audio never leave the machine.

## Owns
- `crates/modules/media/ (module `media` inside symbiotd)`
- `crates/symbiot-mediad/ (per-user helper service)`
- `packaging/systemd/user/symbiot-mediad.service (unit content only)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-038 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md`
- Fake mediad (in-process stub speaking the helper protocol)
- Test video clip + WAV fixtures; `v4l2loopback` in CI VM for `integration` tests
- Fixture `camera_mic`

## Specs in this section (build order)
1. `virtual-camera/` — Create a 'Symbiot Cam' virtual camera that apps use instead of the real camera, fed by the real camera through Symbiot's local processing.
2. `video-effects/` — Blur or replace the background of the camera image locally, with adjustable blur strength.
3. `audio-routing/` — Offer a 'Symbiot Mic' with gain and noise suppression, and route audio to chosen outputs, using PipeWire in the user session.
4. `device-access-log/` — Record which apps open the camera or start using the microphone, when, and for how long — whether or not Symbiot's virtual devices are in use.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `media.enable_virtual_camera` | write | virtual-camera |
| `media.disable_virtual_camera` | write | virtual-camera |
| `media.camera_status` | read | virtual-camera |
| `media.set_camera_options` | write | virtual-camera |
| `media.set_video_effect` | write | video-effects |
| `media.enable_virtual_mic` | write | audio-routing |
| `media.disable_virtual_mic` | write | audio-routing |
| `media.set_audio_options` | write | audio-routing |
| `media.set_audio_routing` | write | audio-routing |
| `media.list_audio_devices` | read | audio-routing |
| `media.access_log` | read | device-access-log |

## Section budget
Virtual camera at 1280×720@30 fps with blur: < 25% of one laptop core (CPU inference) or GPU if available; added latency = frame_delay frames + < 10 ms; mediad idle < 15 MB RSS; zero when no media feature is on.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] With features off, no loopback device is created and mediad is idle
- [ ] A video call app sees "Symbiot Cam" and receives blurred frames (manual check + automated frame comparison)
- [ ] No frame or audio sample is written to disk or network (verified by syscall trace in CI)

## Do not touch
- Capture's device-open events (03-agent/02 owns them; this section consumes and enriches)
- Desktop audio settings beyond the PipeWire nodes it creates

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
