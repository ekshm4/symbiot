# Product Spec: Release Checklist and Docs

**Section:** 99-integration · **Spec:** release-checklist
**Contracts:** agent-internal-interfaces@1.0.0, app-feature-interface@1.0.0, tool-api@1.1.0, app-agent-protocol@1.0.0, event-schema@1.0.0, alert-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

## Summary
The human gate before a release: decisions accepted, safety verified, docs and licenses in order, and a short manual pass for the things automation can't judge (visual polish, plain-language quality).

## Problem
A security tool that acts on people's machines must not ship on green CI alone.

## Goals
- Release checklist
- Decision-status gate
- Safety sign-off
- License/attribution completeness
- Plain-language and a11y review
- User docs

## Non-goals
- Marketing

## Behavior
1. `RELEASE.md` contains a checklist that blocks release unless: no Proposed decision remains that a shipped section depends on; the safety e2e suite (permissions, injection, kill switch, redaction) passes; the performance budget passes.
2. A license report lists every dependency and confirms none imposes AGPL/GPL on Symbiot's own code, and that no Wazuh or Warp code or content was copied (clean-room attestation from the reference map).
3. Attribution for bundled data (MITRE ATT&CK, Natural Earth, GeoIP, public-suffix list, segmentation model) is present and shown in `symbiot --version --licenses` and App About.
4. A short manual review pass checks: each prototype screen matches the design, plain-language strings read at a non-expert level, keyboard-only navigation works, and dark/light both look right; results recorded.
5. User-facing docs exist: install guide, 'what Symbiot does', 'answering an alert', 'adding a machine', 'adding an AI model', and a privacy statement describing exactly what stays local and what an enabled cloud model or remote connection sends.
6. A first-release known-limitations list is published (e.g. QUIC not inspected, Fedora vuln coverage, kernels < 5.15 unsupported).

## Plain-language layer
- Privacy statement opening: "Symbiot keeps everything on your machine by default. Nothing is sent anywhere unless you turn on a cloud AI model or connect to another machine — and Symbiot shows you when either is on."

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
