# Section: 01-frontend/08-feature-views

**Formerly:** `app/08-feature-views` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The screens for the Agent's feature areas: Privacy (header policies with rewrite preview), Traffic (deep inspection table and request detail), Media (video and audio editors), ML (review & label, dataset gate, training, model versions), Rules, and Modules (scans, findings, USB, kill switch, health).

**Deep Inspection Console** (Symbiot's Wireshark-style inspection) = `watched-apps-ui` → `deep-inspection-consent` → `traffic-inspector-ui` + `privacy-policies-ui` + `doh-settings-ui`.

## Owns
- `app/src/features/views/privacy/`
- `app/src/features/views/traffic/`
- `app/src/features/views/media/`
- `app/src/features/views/ml/`
- `app/src/features/views/rules/`
- `app/src/features/views/modules/`
- `app/src/features/views/compliance/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/proxy-policy-format.md` | 1.0.0 |
| `00-foundation/contracts/ml-dataset-and-model.md` | 1.0.0 |
| `00-foundation/contracts/rule-format.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-025, D-028, D-029, D-031 (Proposed); D-046 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit`
- `mock-agent` scenarios: `privacy_whatsapp`, `camera_mic`, `labeling_gate`, `sysupd_exfil`, `usb_badusb`, `quiet_day`

## Specs in this section (build order)
1. `privacy-policies-ui/` — The PRIVACY CONTROL LAYER: per-app policies with strip/rewrite/block rules, before/after rewrite preview, dry run, and a switch only you can flip.
2. `traffic-inspector-ui/` — DEEP TRAFFIC INSPECTION — ACTIVE SITE ACCESS: a live table of requests (domain, IP, method, size, status) with request detail (components, request and response headers).
3. `media-controls-ui/` — EDIT VIDEO and EDIT AUDIO editors: background none/blur/replace, blur strength, frame delay, mirror, capture-opens logging; input device, gain, noise suppression, routing and monitor; plus the camera/mic access log.
4. `ml-labeling-ui/` — The canvas DATA and TRAINING modes: review & label events, Copilot suggestions, dataset health with the 1,000-label gate, export, training with progress, and model versions.
5. `rules-ui/` — The canvas RULES mode: list, test, write and enable rules — detection rules and pre-label candidates in one place — with Copilot drafting and validation.
6. `modules-ui/` — One place for every Agent module: health and on/off, scan results (config score, vulnerabilities, secrets, dependencies), USB devices, Kill Switch, health metrics — each in plain language with technical depth.
7. `watched-apps-ui/` — Every app with network activity, whether Symbiot watches it, and whether deep inspection is on. *(new in the rebuild)*
8. `deep-inspection-consent/` — The one screen that turns on TLS inspection for one app, with full disclosure and a human-only confirm. *(new in the rebuild)*
9. `doh-settings-ui/` — Encrypted DNS: resolver, scope and failure behavior. *(new in the rebuild)*
10. `compliance-view/` — How this machine measures against common frameworks, from Symbiot's own checks (D-046, Proposed). *(new in the rebuild)*

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `privacy.list_policies / preview_policy` | privacy-policies-ui |
| `privacy.save_policy / set_policy_enabled / set_policy_mode` | privacy-policies-ui |
| `traffic.enable_interception` | deep-inspection-consent |
| `traffic.list_requests / get_request` | traffic-inspector-ui |
| `events.subscribe (web)` | traffic-inspector-ui |
| `response.block_domain` | traffic-inspector-ui |
| `media.camera_status / list_audio_devices / access_log` | media-controls-ui |
| `media.set_video_effect / set_camera_options / set_audio_options / set_audio_routing / enable_* / disable_*` | media-controls-ui |
| `ml.set_label / accept_suggestions` | ml-labeling-ui |
| `ml.list_suggestions / dataset_health / list_models / training_status` | ml-labeling-ui |
| `ml.export_dataset + transfer.*` | ml-labeling-ui |
| `ml.train / activate_model` | ml-labeling-ui |
| `ml.label_stats / cancel_training / retire_model / delete_model` | ml-labeling-ui |
| `privacy.delete_policy` | privacy-policies-ui |
| `rules.list / get / validate / test` | rules-ui |
| `rules.save / set_enabled / delete` | rules-ui |
| `system.modules / set_module_enabled` | modules-ui |
| `config_check.* / vuln_check.* / secret_scan.* / dependency_scan.* / usb_guard.* / kill_switch.* / health_probes.*` | modules-ui |
| `traffic.list_apps / enable_app / disable_app` | watched-apps-ui |
| `network.process_rollup` | watched-apps-ui |
| `traffic.ca_status / disable_interception / bypass_domain` | deep-inspection-consent |
| `privacy.doh_status / set_doh` | doh-settings-ui |
| `compliance.list_frameworks / report / export` | compliance-view |

## Provides (services / exports for other sections)
- None

## Section budget
Tables virtualized (10k rows smooth); each view interactive < 300 ms after navigation.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Each view matches its prototype screen (visual tests on fixture data)
- [ ] Every change button goes through ActionUI; no view writes Agent state directly
- [ ] Deep inspection can only be enabled from `deep-inspection-consent`; no other control proposes `traffic.enable_interception`

## Do not touch
- Agent code
- Shared components (request changes via 01-frontend/01)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
