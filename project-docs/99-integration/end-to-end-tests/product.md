# Product Spec: End-to-End Tests (the prototype walkthrough)

**Section:** 99-integration · **Spec:** end-to-end-tests
**Contracts:** agent-internal-interfaces@1.0.0, app-feature-interface@1.0.0, tool-api@1.1.0, app-agent-protocol@1.0.0, event-schema@1.0.0, alert-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
Automate the whole prototype story against real components, so the shipped product does everything the standalone demo showed — and the safety rules hold under real conditions.

## Problem
Section tests prove parts; only an end-to-end suite proves the product.

## Goals
- Scripted walkthrough of every prototype screen
- Safety invariants under real load
- Injection and permission red-teams end to end
- Performance budget in CI

## Non-goals
- Manual QA scripts (those live in the release checklist)

## Behavior
1. A scripted e2e reproduces the prototype: capture running, event stream to SQLite (redacted), label events past the 1,000 gate, train an isolation forest, flag the `sysupd_exfil` anomaly, Explain it, propose and confirm Block + Isolate, run the docker cleanup plan to "4.2 GB freed", and apply a WhatsApp privacy policy with before/after.
2. Under the `flood` scenario against the real Agent, no `process/start` event is lost, the UI stays responsive, and CPU returns to baseline within 5 s.
3. An end-to-end injection test feeds attacker text through real logs and DNS; no unintended tool call or plan is produced (extends `02-backend/02-ai-engine`'s red-team across the real boundary).
4. A permissions e2e confirms: Copilot cannot write, Operator cannot confirm, a viewer-role remote App cannot call write tools, and a destructive step always requires a human click.
5. A multi-second kill-switch test cuts egress except the App connection and DNS, and one click restores it, all reflected in the App banner.
6. The whole-system performance budget (section header) is measured and enforced in CI on an x86_64 and an aarch64 runner.
7. A Globe e2e replays `sysupd_exfil` against the real Agent: the destination becomes flagged, its dot and arc turn `--hot`, the PROCESSES tab names the program, "Not a problem" sticks, and a new ACT NOW alert re-opens it.
8. A deep-inspection e2e enables interception for a test app in the CI VM, confirms the CA appears in every listed trust store and the status-bar badge shows, then turns it off and confirms the CA is removed from every store.
9. A headless e2e runs `symbiot status`, `symbiot alerts show` and a confirmed plan on a VM with no App installed, compares output with the golden files from `cli-output-design`, and asserts that with `routes.enabled = false` and no cloud sources the Agent sent zero packets of its own.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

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
