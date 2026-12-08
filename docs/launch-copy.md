# Launch copy — LinkedIn

Written 2026-10-16. Positioning language comes from `../project-docs/`
(the product's own words); capability claims come from this repo (where the
build actually is). Every claim names the file that proves it, so this page can
be re-checked when the code changes. If a row in the claim→proof table stops
being true, the post stops being postable.

Two decisions behind the wording:

- **Teaser, not launch.** `project-docs/README.md` puts the project in
  Discovery with the validation gate unpassed, and
  `project-docs/80-go-to-market/README.md` defers `POSITIONING.md` and
  `LAUNCH-KIT.md` until after it, because "writing them earlier would mean
  writing guesses". This repo has no installer and nothing merged. So: no
  dates, no CTA, no "available now".
- **First person.** `I` → `we` is a find/replace.

The lead is not the README headline. It is
`project-docs/00-foundation/plain-language-guide.md`'s rule for the AI layer —
*"Never claim to have done something the audit log does not show"* — and the
code that keeps it at the cost of a working feature:
`agent/symbiotd/src/writeapi.rs` returns `applied: false` from the "Block it"
button, with a reason. The docs wrote the rule; the build honoured it when
honouring it meant shipping a visible failure.

---

## Flagship post

2,930 characters including hashtags; LinkedIn's limit is 3,000.

```
My spec repo has a one-line rule for the AI layer:

"Never claim to have done something the audit log does not
show."

Here's what honouring it cost me.

I've been building Symbiot: a local-first security cockpit for
Linux. Its own tagline — see everything, share nothing.

It has a button that says "Block it". That button currently
returns applied: false.

Changing the firewall needs root and this build doesn't have it.
So the button computes the exact nftables rule, records it, and
says on screen that it was not applied, and why.

The alternative was a green checkmark for a block that never
happened — the one claim a user can't check themselves.

WHAT IT REFUSES TO DO

The module that changes the machine is mostly refusals, each
naming a specific foreseeable mistake:

> Block your DNS resolver — refused: "that would take the
  machine off the network."
> Block the default gateway — refused: "that would cut off all
  network access."
> Block the paired Symbiot app — refused: "that would lock you
  out of the thing you'd use to undo this."
> Kill PID 1, or lock out the last admin — refused.

WHAT IT DOESN'T PROTECT AGAINST

From the trust docs, written before launch rather than after an
incident:

> An attacker who already has root can stop, blind or fool any
  agent on that machine, Symbiot included. We make tampering
  visible, not impossible.
> eBPF can be overwhelmed or evaded by software built to do it.
> It isn't a SOC. No 24/7 monitoring, no fleet management.
> Prompt injection is reduced, not solved — which is why the AI
  can never act without a person confirming.

HOW IT TALKS

Every alert answers three questions in order: what happened, why
it matters, what to do. The raw evidence sits one click below,
never removed.

A rule that actually ships: "python3 ran from /tmp, a folder
anything can write to. Installed software does not live in /tmp.
Malware often does."

WHAT HOLDS IT UP

> Every write goes plan → confirm → execute, gated in the agent,
  not the app, so a compromised UI can't widen it.
> One control path: the UI, the CLI and the AI all call the same
  tool API. No hidden side door.
> The audit log is append-only and hash-chained, and inputs are
  redacted before the hash, so the chain covers what's stored.
> Secrets are removed before the write, twice. The second pass
  exists because the first could be wrong.
> No demo mode. No fake agent, no sample threat cards. Screens
  with no backing service name the service that's missing.

WHERE IT ACTUALLY IS

Pre-release. No installer, nothing merged. The firewall isn't
applied, network capture is still /proc polling rather than
kernel probes, and arm64 has never been run.

v1 is 421 of 945 specified behaviours. The rest sits in a ranked
queue; nothing was deleted to make that number look better.

A security tool is worth exactly what its claims are worth.
```

Hashtags: `#Rust #LinuxSecurity #eBPF #BuildInPublic`

## Short variant

1,212 characters including hashtags.

```
My spec repo has a one-line rule for the AI layer:

"Never claim to have done something the audit log does not
show."

Honouring it cost me a working feature.

Symbiot is a local-first security cockpit for Linux. It has a
button that says "Block it", and that button currently returns
applied: false — because changing the firewall needs root and
this build doesn't have it. It computes the exact nftables rule,
records it, and says on screen that it wasn't applied, and why.

The alternative was a green checkmark for a block that never
happened: the one claim a user can't check themselves.

The same rule runs through the rest of it. The module that
changes the machine is mostly refusals — it won't block your
DNS resolver, your gateway, or the app you'd use to undo it.
The audit log is hash-chained. There's no demo mode, so screens
with no backing service name the service that's missing. And the
trust docs have a section on what Symbiot does NOT protect
against, written before launch rather than after an incident.

Pre-release: no installer, the firewall isn't applied, and arm64
has never been run.

A security tool is worth exactly what its claims are worth.
```

Hashtags: `#Rust #LinuxSecurity #BuildInPublic`

---

## Claim → proof

Paths without a prefix are in this repo; `project-docs/` paths are in this repository
reference repo.

| Claim | Proof |
|---|---|
| "Never claim to have done something the audit log does not show" | `project-docs/00-foundation/plain-language-guide.md` (AI system-prompt rules) |
| "See everything. Share nothing." | `project-docs/00-foundation/vision.md` |
| "local-first security cockpit for Linux" | `project-docs/00-foundation/vision.md` "What Symbiot is" |
| "Block it" is the spec's own button label | `project-docs/00-foundation/plain-language-guide.md` ("Buttons are verbs") |
| `applied: false` with a stated reason | `agent/symbiotd/src/writeapi.rs`, `response.block_ip` arm |
| The response module is mostly refusals, by design | `agent/symbiotd/src/response.rs` module comment |
| Resolver / gateway / paired-app refusal wording, verbatim | `agent/symbiotd/src/response.rs` `block_guard` |
| Kill PID 1, last-admin refusals | `agent/symbiotd/src/response.rs` module comment |
| Root attacker, eBPF evasion, not a SOC, injection reduced not solved | `project-docs/80-go-to-market/trust/SECURITY-OVERVIEW.md` §6 |
| Three questions; technical truth one click below | `project-docs/00-foundation/plain-language-guide.md`, `principles.md` P7 |
| The /tmp rule text, verbatim | `agent/symbiotd/rules/default.yaml`, `program-ran-from-tmp` |
| plan → confirm → execute, no unattended response | `project-docs/00-foundation/principles.md` P2 (D-017); `agent/symbiotd/src/plan.rs` |
| The gate is checked in the Agent, not the App | `agent/symbiotd/src/profiles.rs` module comment |
| One control path, no hidden side door | `project-docs/00-foundation/principles.md` P4; `agent/symbiotd/src/toolapi.rs` |
| Audit log append-only, hash-chained, redact before hash | `agent/symbiotd/src/audit.rs` module comment |
| Secrets removed twice; class recorded, not value | `agent/symbiotd/src/redact.rs` `PREFIXES`; `docs/privacy.md` |
| No demo mode, no fake agent, no sample cards | `docs/GPT-HANDOFF.md` "What changed"; `README.md` |
| Network capture is `/proc` polling | `agent/symbiotd/src/netsource.rs` module comment |
| The firewall is not applied | `agent/symbiotd/src/writeapi.rs` `not_applied_because` |
| arm64 has never been run | `BUILD-STATUS.md` "Not verified, and why" |
| 421 of 945 behaviours; nothing deleted | `project-docs/README.md` "Where things stand"; `project-docs/AGENTS.md` §3 |
| Pre-release, nothing merged | `docs/GPT-HANDOFF.md`; `project-docs/README.md` (gate unpassed) |

## Built, in progress, placeholder

Only the first list may appear as a capability.

**Built.** Process capture through eBPF probes with a visible `/proc` fallback;
`/proc` network capture; USB and block device capture over netlink; the
encrypted SQLCipher store; redaction at capture and before storage; the
hash-chained audit log with `audit.verify`; plan → confirm → execute with
execution profiles and actor types; 45 served tools with zero dangling
production calls; three shipped rules firing on real activity; persisted
alerts; local GeoIP lookup from a user-supplied database; Home, Globe, Services
tree, River, Event stream, Core, Modules, Plans, Audit log, Review & label and
Settings on real data; AI endpoints (Ollama, OpenAI-compatible, Anthropic) off
by default with session-only credentials; terminal Command / Ask AI with audited
execution; the explicit local HTTP proxy; checkpoints; `response.*` computing
change sets and their undo.

**In progress** — named in the copy only as a limitation: firewall application
(no privileged helper); kernel network probes; DNS capture (`dnsevent.rs` is
declared in `lib.rs` and nothing feeds it); byte counters (`netsource.rs` nulls
them); the ML scoring pipeline (`desktop-observed-1` schema; the model saves
inactive); interactive PTY; `.deb` acceptance (glibc 2.38 floor); rule editing,
module switches, plan pause/resume; the local/cloud privacy badge (see below).

**Placeholder** — excluded entirely: remote pairing and multi-machine; camera
and microphone access; file activity (fanotify); general syscall capture; TLS
interception and per-app redirect; the 02-ai-engine (~850 lines, never executed,
none of its 40 tests written, deliberately unmerged); the MCP bridge; route
probing; cloud audit sources; compliance mapping; arm64.

## Softened on purpose

- **No test counts.** `docs/GPT-HANDOFF.md` records 873 frontend / 330 Agent /
  48 native / 9 browser from runs on 2026-10-15/16. They were not re-run when
  this copy was written, so they are not quoted.
- **No completion percentage.** "421 of 945 specified behaviours" is used
  instead: it is the docs' own scope number and it reads as scope, not progress.
- **eBPF is never claimed to be attached on a particular machine.** Attachment
  is still denied in the dev environment and host kernel 7.0 is unverified.
- **The kernel-offset work is cut for length.** The loader reads every field
  offset from `/sys/kernel/tracing` at startup instead of hardcoding it, and the
  same binary passed 19/19 on Debian 6.1, Ubuntu 5.15 and Fedora 6.19 in test
  VMs, where two of the fork offsets differ. It is the best engineer-facing
  detail in the repo and deserves its own post.
- **The tagline is lowercase and unquoted**, as description rather than a
  published claim.

## The badge, before any post leans on it

`symbiot-docs` rests a lot of trust on the status-bar badge
(`127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE`, amber when a cloud route is
on). The component exists at `app/src/ui/primitives.tsx`, and its comment is
the clearest statement of the whole principle: it derives its state from the
facts rather than a `mode` prop, because *"the only way to show NOTHING LEAVES
THIS MACHINE is for it to be true"*.

It belongs to the previous shell, which this copy no longer mounts, and the
current frontend renders no local/cloud badge at all. The Agent status already
carries every input it needs — `cloud_sources_enabled`,
`remote_operator_enabled`, `deep_inspection`, `route_probes_enabled` — so
wiring `LocalBadge` / `localBadgeMode` into the design shell is small and
contained. Until it is wired, no post should mention the badge, and
`docs/privacy.md` should not either.

## Corrections made alongside this file

Six lines claimed more than the code did. They were corrected in the same
change; if any come back, fix them before posting, because they are the first
thing a security-minded reader tests:

1. `docs/privacy.md` — the amber/green corner badge, which the mounted
   frontend does not render. The most load-bearing of the six: it is a privacy
   claim.
2. `docs/what-symbiot-does.md` — DNS lookups listed under "What it watches".
3. The same list's "how much data" for connections, which the poller nulls.
4. `docs/what-symbiot-does.md` — "no geographic database ships, so the map has
   no country names", stale since a local database can be configured and is
   attributed in Settings.
5. `docs/what-symbiot-does.md` — "the inbox is held in memory, so a restart
   clears it"; alerts persist one row each plus `next_id`.
6. `BUILD-STATUS.md` — read as current while describing the pre-replacement
   state.
