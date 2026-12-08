# Product Spec: Headless Confirmations

**Section:** 03-agent/13-cli-and-packaging · **Spec:** headless-confirmations
**Contracts:** tool-api@1.0.0, app-agent-protocol@1.0.0, action-schema@1.0.0
**Decisions:** —

## Summary
Review and confirm plans from the terminal, with the same plain 'what will happen / can I undo it' information as the App — and no way to blanket-approve destructive steps.

## Problem
On servers without the App, someone still has to be the human in PLAN → CONFIRM → EXECUTE.

## Goals
- List pending plans
- Interactive confirm per step
- Scriptable confirm by explicit step id
- No global --yes for destructive steps

## Non-goals
- Confirming on behalf of AI actors

## Behavior
1. `symbiot plans` lists open plans with title, requester (incl. model for AI), and the next step awaiting confirmation.
2. `symbiot confirm <plan>` walks steps awaiting confirmation, showing description, technical command, destructive flag and undo availability, and asks `Confirm step N? [y/N]` (default No).
3. Non-interactive confirmation requires `--step <id>` per step; `--all-non-destructive` confirms only non-destructive steps; there is no flag that confirms destructive steps in bulk.
4. Confirmation is sent with actor `human` and channel `cli`; running the CLI as an AI tool (e.g. from the coding agent's sandbox) is refused because the sandbox has no access to the socket.
5. `symbiot cancel <plan>` and `symbiot undo <plan> <step>` exist.

## Plain-language layer
- "Step 2 of 4: delete 6 images — frees 4.2 GB · DESTRUCTIVE · Can I undo it? No. Confirm step 2? [y/N]"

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
