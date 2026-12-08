# Selected reliability and recovery additions

All sixteen additions below have been selected for implementation in the
symbiot-gpt copy. The updated Wazuh comparison is an input for these additions;
it does not replace Symbiot's product decisions, code, interfaces, or visual
design. Selection records intended scope, not completion. Each item stays
unverified until its behavior, tests, and integration evidence are recorded.

This work is an additional track. It does not change the existing **756 of 945**
80% completion milestone or its behavior denominator. Existing requirements and
working behavior remain intact. Work is added in the order below, with each
slice connected through the existing desktop, Agent Tool API, and packaging
boundaries.

## Product constraints

- symbiotd remains independently installable and useful on each Linux PC.
- The desktop may connect directly to several Agents through the existing
  OpenSSH fixed relay. No central manager, hosted CA, public listener, password
  storage, or automatic key acceptance is introduced.
- Local-first defaults remain. Optional imports require existing consent;
  notices, exports, and backups remain local and user initiated.
- Destructive actions still require a human-confirmed plan. Unknown outcomes do
  not trigger an automatic retry.
- Captured input remains data, is redacted before persistence, and never becomes
  instructions.
- The original symbiot checkout is not a target for changes.

## Selected work

| ID | Addition | Delivery phase | State |
|---|---|---|---|
| P01 | Pipeline stage counters and honest loss visibility | A — evidence and safeguards | Agent lifetime queue admission/loss and category breakdown now survive shedding-report resets; Health counts each new drop once in the five-minute window. A 500-event overload is verified through live system.status over the Unix socket, and Core shows admission, loss by category, rejection, persistence, and delivery offers with unknown values for older Agents. Full Agent suite, Core tests, and App typecheck pass |
| P02 | Inventory generations and freshness | B — reliable processing | Agent process-tree responses expose generation, observation time, completeness, skipped count, and item count; Unix-socket coverage verifies atomic metadata and recursive item counts, while App runtime tests verify partial/failed refreshes retain the last complete generation and mark it stale; tree-screen acceptance now verifies the current snapshot indicator, while stale/partial retention remains covered by App runtime tests |
| P03 | Bounded durable scan jobs | B — reliable processing | Agent persistence, human-only admission/audit, bounded progress, restart resumption, and Modules UI wired for process inventory. A lost saved source after partial progress durably fails the job without losing its count or holding an active slot. Oversized records remain within the per-item cap and mark retained evidence incomplete. Restart, socket, and Modules fixtures pass; Debian-family installed-package snapshots now use a separate human-started durable job with a bounded dpkg source, explicit incomplete/unsupported states, and Modules progress; broader crash/denial coverage remains pending |
| P04 | Validated offline content generations | B — reliable processing | Offline IOC/vulnerability schema validation, explicit unverified provenance, atomic encrypted activation, audit, status and Modules import UI implemented. IOC and vulnerability generations now coexist in one atomic active row; legacy single-manifest stores remain readable and migrate on the next import. Rules replay still uses the IOC generation after a vulnerability import, while assessment metadata selects the vulnerability generation without counting it as a pass. Owner-configured Ed25519 verification, explicit unverified fallback, signer provenance, and the Modules signed import path are implemented; a bounded read-only `vulnerability.preview` now matches complete package evidence against imported `apt` advisories using dpkg version ordering; a human-started, encrypted saved apt review now resumes after interruption and reports findings or no listed findings, never a passing check; broader ecosystems and policy coverage remain pending |
| P05 | Deterministic decoder-to-alert replay | B — reliable processing | Read-only Agent replay remains bounded by event/rule/byte/evaluation/output limits. The shared live/replay detector now applies per-rule, per-group count and distinct correlation windows; replay uses retained event time, reports applied or partial correlation coverage, and fingerprints full rule definitions. Agent socket, live detector, replay, and Rules UI tests pass; a normalized process/network/DNS/file socket matrix now matches live detector rule IDs and confirms replay leaves events/audit unchanged, and a 61-pair normalized category/type matrix now reaches the same live/replay rule IDs; 15 positive/negative source-field operator pairs now match live detection, and raw DNS wire, /proc process, /proc TCP, eBPF process-record, and eBPF TCP-record fixtures reach the same live/replay IDs; file-source and live kernel attachment replay evidence remain pending; encrypted named lists now feed live detection and replay, with eight prior revisions available for selected replay; missing list references are excluded and reported |
| P06 | Effective configuration origins and safe previews | A — evidence and safeguards | Config origin metadata, generation-bound read-only previews, and Settings UI implemented. Preview now refuses values the runtime would clamp/truncate or TOML cannot represent, keeps loopback aliases consistent, and a socket fixture verifies no mutation; broader permission/failure matrix pending |
| P07 | Pairing and connection identity health; owner-led recovery | A diagnostics, C recovery | SSH endpoint/Agent identity and strict OpenSSH verification status shown in Settings; fixed-relay and host-verification unit tests pass; the isolated live OpenSSH fixture reached an independent Agent, removed its relay socket, and refused a changed host key. Changed or unknown SSH host keys now stop automatic reconnects and route the user to owner-led fingerprint verification in Settings; manual reconnect retains strict OpenSSH checking and no known_hosts mutation. The live desktop SSH/PTY fixture also passes against the Agent binary extracted from a fresh eBPF-enabled GPT package. A fully guided trusted-key renewal transaction remains pending |
| P08 | Local desktop alert notices and digest | C — local delivery and recovery | Settings opt-in notices default off; Tauri native permission request/check/revocation, generic notice delivery, and a browser-preview fallback implemented; startup and Agent-switch replay suppression, numeric Agent severity 4–5 eligibility, digest, denied/unavailable permission, revocation, and generic-payload tests pass; live OS notification delivery e2e remains pending |
| P09 | Bounded, redacted local evidence export | C — local delivery and recovery | Settings exports selected retained events/alerts/audit with record and byte caps plus omission manifest; recursive secret-key, user-home-path, IPv4, compressed/mapped/scoped IPv6, MAC, and email redaction tests pass; bounded prefix fitting replaces per-record reserialization; explicit byte-cap truncation and a realistic oversized-single-record refusal fixture pass; an all-empty ready selection still exports its manifest |
| P10 | Encrypted local backup and restore rehearsal | C — local delivery and recovery | App evidence backup remains portable and non-mutating. Agent store backup/restore now uses a separately prompted SQLCipher passphrase, refuses cross-Agent identity restore, validates before atomic replacement, and preserves the old database; authentication, corruption, wrong-passphrase, missing-key, interrupted-restore, identity, and hidden-passphrase CLI PTY tests pass. Machine configuration is excluded. The GPT-only package structure test passes, and an eBPF-enabled debug Agent package was built and its extracted binary verified; the extracted package CLI passed backup/restore through a PTY; GPT-only maintainer scripts now preserve the prior service running/disabled state, stage a private local archive before upgrade, and restart after abort; five rootless lifecycle fixtures and an eBPF-enabled debug .deb build pass. Installed-service upgrade/rollback in a systemd VM remains pending |
| P11 | Bounded admission, typed errors, safe retry guidance | A — evidence and safeguards | Typed outcome/retry metadata and transport admission via the bounded 20-client Unix-socket limit implemented; typed retry/outcome classification now covers rate-limited, unknown, known-failed, malformed, denied, missing, and conflict results; step-specific write errors retain these fields alongside the step ID, verified over the socket with a profile-denied plan; 21st-client refusal now verifies not-admitted/backoff metadata and successful tool access when a slot frees; the desktop matrix covers twenty-three current reliability tools; the Agent socket covers fourteen reads and all nine direct writes across denial, framing, and lost-reply cases. An eBPF-enabled package-extracted Agent now passes rootless pre-handshake, actor/malformed-write, 20-client overload/recovery, and truncated-reply durable-write acceptance; the desktop connects over strict OpenSSH to the same packaged Agent, but mid-flight desktop-to-package failure cases remain pending |
| P12 | Permission and failure evidence matrix | A — evidence and safeguards | Partial: malformed-input, missing-source/socket, bounds, and incomplete-generation cases are covered across selected Agent tests; all nine current direct write tools reject unknown arguments over the socket and reject both operator and AI actors with typed not-admitted/no-retry errors and no state or audit changes. A registry-wide socket test rejects unknown fields for every registered tool and missing required fields wherever defined. Desktop in-flight calls for all fourteen current reads and nine current writes report unknown transport outcomes with inspect-state guidance if the pinned connection closes before delivery; calls made after closure are not admitted. All fourteen current read and nine current write tools now refuse pre-handshake requests with typed not-admitted/no-retry errors and no state changes; all nine current direct writes are refused before dispatch at the 20-client socket limit with typed backoff, while admitted readers continue to work. Disconnected unterminated frames are refused before dispatch for all nine current direct writes, and frame buffering is capped at 4 MiB. All fourteen current reads now tolerate complete-frame disconnects without event or audit changes. All nine direct writes survive lost replies with saved state and audit evidence visible through a fresh socket; an eBPF-enabled package-extracted Agent passes pre-handshake, actor/malformed-write, overload/recovery, and truncated-reply durable-write cases; the packaged desktop SSH relay passes normal connection/host-key refusal/PTY acceptance, while mid-flight desktop-to-package failure evidence remains pending |
| P13 | Action outcome reconciliation | B — reliable processing | Encrypted pre-effect intent and post-result journal, restart-visible unknown outcome, no replay, unique plan IDs, and a child-process crash through the actual executor are covered. A failed post-effect journal write now returns `OUTCOME_UNKNOWN` instead of success; the retained intent stays unknown and blocks retry. Service errors also remain unknown while explicit denials are known failures. An unknown result for any step now blocks admission of every other step in that plan. Automatic plan execution and explicit step retry now persist intents before execution and record outcomes afterward; dry runs and plans waiting at a confirmation gate make no action receipt. Agent library and socket suites pass; a test-only child server now crashes through a real Unix-socket confirmation after the production `geo.set_home` action durably saves its location; the restarted socket server shows that location and refuses the same plan with an unknown outcome. A packaged daemon crash rehearsal remains pending |
| P14 | File baseline reconciliation after capture gaps | B — reliable processing | Implemented: bounded encrypted metadata-only baselines, recursive inotify monitoring, automatic startup/overflow gap reconciliation, live watcher health, automatic-gap audit records, and a confirmed human-only stop/delete control; native watcher and stop-control tests pass |
| P15 | Assessment freshness and incomplete evidence | B — reliable processing | assessment.status now distinguishes complete, stale, in-progress, incomplete, and unavailable inventory evidence, and labels vulnerability content stale after its bounded freshness window; a partially recorded job with lost source is durably failed, and a completed job with shortened evidence remains incomplete; both stay non-passing over the socket and in Modules. Vulnerability-feed metadata remains non-passing even when its signature is verified. A bounded Debian/Ubuntu installed-package inventory is now stored as a separate durable job and shown in Modules, and a bounded read-only advisory preview consumes it without counting as an assessment pass. A human-started apt review now saves source identity, bounded findings, and incomplete/unknown results across restart; missing saved package evidence revokes current status. A bounded Config Check policy parser and fixture-root evaluator now cover file existence, mode, owner UID, regex content, sysctl, and boolean combinations, and are exposed through a read-only 50-check built-in preview in the Agent and Modules UI. Optional distro/version applicability reads a bounded OS release identity from the fixture or host; mismatched policies are skipped without scoring, while missing identity or version stays unknown; it stays non-passing and the remaining SSH Match-context, firewall, other update mechanisms, active security-repository and successful-upgrade verification, full sudo policy interpretation, other users' and sudo PATH-entry coverage, and other mount contexts, scheduler, and full scored results remain pending; service and package probes now support the Debian-family automatic-upgrade schedule check; the allowlisted-command evaluator is not yet used by the shipped preview. Four fixed system command directories now receive bounded owner/write-bit scans of direct entries; unresolved symlinks, unusual entries, and an exhausted entry cap remain unknown. Exact /dev/shm and /tmp mount-option checks now use bounded mountinfo evidence; missing, duplicate, malformed, or oversized records remain unknown. Broader Vuln Check coverage remains pending |
| P16 | Docker event-gap recovery | B — reliable processing | Implemented: bounded local Docker Unix-socket inventory, filtered container event stream, rate-limited automatic snapshots, reconnect uncertainty, audited reconnect reconciliation, and a confirmed human-only stop/delete control; socket-fixture and stop-control tests pass |

### Phase A — evidence and safeguards

Implement P01, P06, P11, P12, and read-only P07 diagnostics first. Counters
must name their source and unit; unavailable stages report unknown, not zero.
Configuration previews redact secrets and use generation checks. Error
responses distinguish not admitted, known failure, and unknown outcome while
preserving the existing JSON-RPC error codes. Tests include authorization-deny
cases for every new tool.

### Phase B — reliable processing

Implement P02–P05 and P13–P16. Use atomic complete inventory/content
generations, bounded idempotent scan jobs, and deterministic side-effect-free
replay. Reconcile action outcomes by intent without re-executing an uncertain
effect. Make file and Docker event gaps visible and rescan only within bounded
scope. Interrupted or unsupported assessments remain unknown and never count as
passing.

### Phase C — local delivery and recovery

Implement P08–P10 and owner-led P07 recovery. Notifications are disabled on a
fresh install and contain generic lock-screen text. Evidence export is selected,
redacted, bounded, and accompanied by a manifest that reports missing retained
evidence. Backups use a separately entered portable passphrase; never persist
it, place it in process arguments or environment variables, or silently clone
Agent identity. Restore remains a local CLI operation with explicit consent.

## Direct-Agent and standalone package acceptance

`tools/dev/check-ssh.py` started a disposable loopback OpenSSH server and an
independent real Agent without editing system SSH settings or keys. The
desktop fixed relay authenticated to that Agent, read its identity and status,
removed its forwarding socket on close, and refused a changed host key. The
same fixture ran the native PTY acceptance for installed Neovim themes,
monitor and pager input, resize, persistent shell state, interrupts, and
command/switch races.

The current eBPF probe and eBPF-enabled Agent/CLI built offline. The GPT
package structure test passed, and `packaging/gpt/build.py --debug` produced
a standalone `.deb`. Its extracted Agent reports `ebpf`,
`ssh_stdio_relay`, and `standalone_gpt` enabled. The CLI extracted from that package passed the same PTY backup/restore
rehearsal: hidden passphrase entry, same-Agent identity, restored data, and a
retained pre-restore recovery copy. The package was not installed onto this
PC, so live service upgrade/rollback remains unverified.

## P01 pipeline loss acceptance

The queue records lifetime admissions and losses in one consistent snapshot,
separately from its ten-second shedding reports. Health observes monotonic
totals and adds only the new loss delta to the five-minute status window;
repeated reads cannot inflate it.
`pipeline_loss_is_visible_over_socket_without_double_counting` submits 500
file events to a ten-entry queue alongside process events, pumps the admitted
batch, and reads `system.status` through a real Agent Unix socket. It verifies
492 file queue losses, one normalization rejection, nine persisted events,
11 queue admissions, and zero subscriber offers. Core presents these stages in
plain language, names the lost event category, and distinguishes queue losses
from source rate-limit drops. Older Agents with missing stage counters are
shown as unknown. The full Agent suite, Core component
tests, and App typecheck pass. A packaged desktop connected to a live Agent
under sustained load remains unverified.

## P02 inventory generation and freshness evidence

`inventory_generation_is_atomic_and_freshness_is_visible` makes two live
`system_map.get_process_tree` calls through the Agent Unix socket and verifies
that the generation advances, observation time and completeness are present,
and the reported item count matches the recursive process tree. App runtime
tests verify that an incomplete generation does not replace the last complete
tree and that the retained generation is marked stale; a transport failure
also preserves that tree and marks it stale. The process-tree browser acceptance in
`app/tests/tree.spec.ts` verifies that a complete Agent inventory is presented as current; stale and
incomplete display behavior is covered at the App runtime boundary.

## P03 and P15 interrupted inventory evidence

`package_inventory_job_is_durable_evidence_but_not_a_vulnerability_pass` starts a human-owned package job through the real Agent socket, advances bounded batches to completion, checks audit and retained progress, and proves `assessment.status` keeps package evidence separate from process inventory and Vuln Check unknown. The local collector reads only installed dpkg package name, version, and architecture on Debian-family systems. Its input is capped at 16 MiB and 5,000 packages; unreadable, unsupported, malformed, or capped input is incomplete rather than clean. Modules offers a separate “Review installed packages” action and labels the result inventory only. A bounded read-only `vulnerability.preview` compares complete saved package evidence with imported `apt` advisories using dpkg version ordering. It reports partial coverage for unsupported ranges or capped comparisons and never grants an assessment pass. The Agent releases its store lock before the bounded dpkg comparisons; a concurrent socket test verifies other store access remains available. A human-started saved apt review uses the same bounded comparison, persists its source IDs and findings, and resumes a running review after restart. It never establishes a passing security check; broader vulnerability coverage remains pending.

`missing_source_after_restart_persists_failed_incomplete_job` records one bounded
batch, removes the separately saved source, reopens the encrypted Agent store,
and reads the job again. The job becomes durably failed with an incomplete
result and a fixed `SOURCE_UNAVAILABLE` reason; its 50 recorded items remain
visible, repeated reads do not advance it, and its active slot is released.
`interrupted_inventory_source_is_failed_and_never_passes_over_socket`
checks the same state through the Tool API and confirms assessment checks
stay unknown and `counts_as_pass` stays false. The socket test also verifies a
completed inventory reports complete evidence while the unsupported checks
remain unknown and non-passing. Modules shows the failure
and directs the user to start a new review. Oversized retained program
records are capped, counted, and mark the completed review evidence incomplete
even if the source inventory was complete. The socket and Modules tests confirm
that shortened evidence stays non-passing. These are inventory recovery
fixtures; Config Check remains unavailable, while saved apt advisory evaluation is available with non-passing outcomes.

## P15 source-age evidence

`assessment.status` now checks the observed time of a complete process inventory
against a 24-hour freshness window and the generated time of a vulnerability
feed against a 30-day window. It reports stale, unknown time, and future
clock-skew states separately from trust and completeness. A stale inventory
does not count as a passing check; a signature-verified feed alone stays unconsumed until a saved review runs. A socket fixture uses old, otherwise complete
sources to prove both become stale without a false pass. Modules shows the
stale state and directs the user to start a new review. The full Agent
suite, 23 Modules tests, App typecheck, and documentation check pass. Actual
Config Check now has a bounded read-only policy parser and partial evaluator core. Optional `applies_to` distro and version-prefix rules use bounded OS release data without following fixture-root symlinks outside the root. A mismatch skips the policy without a score, and missing or invalid release data is unknown; fixture tests cover applicable, mismatched, missing-version, and vendor-file fallback cases. It rejects path traversal, symlink traversal, unsafe commands, and oversized inputs; its preview never counts as a passing assessment. A fixed 50-check SSH base, /tmp, kernel, network, account-file, sudoers-metadata, and NOPASSWD-tag/Defaults !authenticate preview reaches Tool API and Modules. A local human can save a fresh partial review in the encrypted Agent store; it retains the last 30 runs atomically, pins the policy digest, records an audit entry, and remains non-passing across restart or a lost reply. Modules shows saved review history and state-inspection guidance for an uncertain write. The remaining SSH Match-context, firewall, other update mechanisms and active security-repository and successful-upgrade verification, full sudo policy interpretation, other users' and sudo PATH-entry coverage, and other mount contexts, schedule, and full scored findings are still absent, so assessment.status correctly keeps Config Check unknown. Broader vulnerability evaluators remain pending.

## P15 fixed command-directory evidence

The built-in partial preview now checks `/usr/bin`, `/usr/sbin`, `/usr/local/bin`, and `/usr/local/sbin` for root ownership and group/world write access on each directory and its direct entries. It inspects at most 8,192 entries per directory through an already verified directory handle. Missing or symlinked paths and unresolved or unusual entries remain unknown; a detected unsafe owner or write bit fails the check. A fixture tests safe, writable, and symlinked entries, and the Agent socket fixture verifies the new 50-check preview and saved partial run stay non-passing. The Agent service PATH now has its own bounded check; other users' and sudo PATH directories and a full scored baseline remain pending.

## P15 exact-mount evidence

The partial preview now reads at most 256 KiB and 4,096 lines from the Agent process mount namespace’s `mountinfo`, matching only an exact `/dev/shm` or `/tmp` mount. `/dev/shm` requires `nodev,nosuid,noexec`; a dedicated `/tmp` mount is checked for `noexec`, while the separate sticky-bit check still applies when `/tmp` is not its own mount. A missing exact mount, duplicate or malformed record, and unreadable or oversized source remain unknown. Fixture and socket tests confirm pass/fail/unknown handling, 50 checks, and continued non-passing status. Other mount contexts remain pending.

## P12 permission and disconnected-response evidence

`new_tools_require_hello_before_dispatch_without_side_effects` sends each new read and write tool before `system.hello` on a separate real Unix socket. All twenty-three calls return `NOT_AUTHENTICATED` with `not_admitted`/`never`, leave events, audit, scan jobs, content, file baseline, and Docker inventory unchanged, and a later authenticated read still works. `overloaded_socket_cannot_admit_new_reliability_writes` holds all twenty client slots, races each of the nine current direct writes against admission, and verifies explicit `RATE_LIMITED`/`after_backoff` refusal without a write or audit; an already admitted reader remains useful.

`new_write_tools_refuse_nonhuman_actors_without_side_effects` invokes all seven
new direct write tools over the Agent Unix socket as an operator and as an AI
actor, using schema-valid arguments. Every call returns `DENIED_BY_ACTOR` with
`not_admitted` outcome and `never` retry guidance. Event and audit counts,
scan jobs, content generation, file baseline, and Docker inventory remain
unchanged. The 20-client overload fixture also verifies typed `RATE_LIMITED` backoff guidance and that `system.modules` works once a connection slot frees. The complete 62-test socket suite passes with saved-evaluation, source-integrity, actor-denial, pre-handshake, and overload coverage.

A desktop RPC whose pinned Agent connection closes before a delayed
`tools.call` read or `actions.confirm` reply now rejects with `TRANSPORT`
instead of showing that reply as current data or a successful action. A table-driven fixture covers all twenty-three current reliability tools through `call()`: lost replies carry unknown outcome and inspect-state guidance, and post-close calls are explicitly not admitted. Modules renders the corresponding inspect-state or reconnect guidance for its supported write controls; inventory-review and saved-configuration UI tests cover both outcomes. Once
closed, that client rejects new RPCs locally, ignores late status events from
the same connection generation, and stops its status poll. Connection-scoped
Vitest fixtures cover these cases; the twelve client tests and App typecheck
pass. A late reply after a mere pause remains valid. The pre-handshake and saturated-socket cases are covered across the new tools.
Unterminated JSON-RPC frames now stop at the 4 MiB cap and are discarded on disconnect, including a nine-write socket fixture with no side effects. Complete-frame disconnect fixtures now cover all fourteen current reads without event/audit mutation and all nine current direct writes with durable state plus audit where admission succeeds. The covered writes are content import, inventory admission, saved vulnerability-review admission, file reconcile, file stop, Docker reconcile, Docker stop, saved Config Check review, and named lookup update. Docker reconcile uses a controlled local Engine socket fixture and a fresh socket read verifies its saved inventory and audit. A framed authorized-read matrix covers all fourteen current reads. Mid-flight desktop-to-package failure evidence remains pending.

The desktop SSH acceptance fixture now includes a test-only relay that receives
the completed `lookups.list` or `lookups.update` reply from the Agent and then
closes before delivering it to the desktop tunnel. The new native test checks
the lost read, reconnects to confirm unchanged lookup state, then loses a
completed write reply and reconnects to inspect its saved revision and audit
record. This is not yet passing package acceptance: the migrated workspace's
Cargo cache lacks `reqwest` and its restricted network cannot resolve
crates.io, so the native and package runs have not completed here. P12 remains
partial until that test passes against a freshly built package.

## P13 post-effect outcome persistence

The action executor used to ignore a failed post-effect reconciliation write and
return its original success response. It now reports `OUTCOME_UNKNOWN` with
inspect-state guidance when the journal cannot record the result. A fixture
confirms a real `profiles.set_active` step runs, the store becomes read-only
before the journal write, the intent remains unknown, and another confirmation
is refused. `SERVICE_ERROR` results remain unknown in the journal; explicit
profile denials remain known failures. `automatic_plan_persists_intent_before_effect_and_records_result` verifies that a read-only store stops a real auto-gated `geo.set_home` step before it changes the saved workspace, while a writable store records the result. Dry runs and a later auto step behind a confirmation gate leave no receipt. `retried_step_has_its_own_durable_outcome` verifies a separate receipt for a retry. `confirmation_only_plan_is_journaled_when_it_executes_over_socket` verifies a gated plan writes no receipt until confirmation runs it. The 62 Agent library tests and 42 socket tests pass. A child server also accepts a real Unix-socket `actions.confirm`, exits at the
post-executor/pre-journal boundary, and leaves the encrypted intent unknown.
The confirmed `geo.set_home` step saves the selected location through the
normal encrypted workspace path. After the child exits before the journal
result write, the parent reopens the Agent store and verifies the location is
durable while the action intent remains unknown. A restarted socket server
returns that saved location in `system.status`, refuses the same plan with
`OUTCOME_UNKNOWN`, and leaves the location unchanged. A separate fixture
verifies that an unknown result on step `s1` blocks step `s2` and the unnamed
next step of the same plan while an unrelated plan remains admissible. This
exercises a real persisted action effect across the socket crash boundary; a
packaged daemon rehearsal remains pending.

## P04 independent offline content generations

The Agent keeps IOC and vulnerability manifests independently in one versioned
encrypted active row. Importing either kind validates the entire candidate,
then atomically replaces only that kind; a failed import preserves both prior
generations. Existing single-manifest stores remain readable and migrate on the
next successful import. Calendar-invalid UTC timestamps and unknown top-level
bundle fields are rejected before activation.

Fresh installs have no content trust key. An owner can install bounded Ed25519
public keys in the Agent configuration. A `verified` import checks the signed
bundle against the configured key before activation; missing keys and tampered
signatures are refused. A local human can still choose `unverified` explicitly.
The Agent records trust and signing key ID in generation metadata and audit,
and Modules offers the verified path for signed files when a key is configured.

`content.status` returns both generation summaries, preserving the latest
summary at the top level for older clients. Rules replay selects the IOC
generation and labels its verified or unverified trust while remaining a
side-effect-free preview. Assessment metadata selects the vulnerability
generation without treating it as a passing check. A Unix-socket fixture
imports both kinds and confirms replay and assessment isolation; another
verifies a signed import and tamper refusal. The Modules and Rules UI tests
cover trust choices and labeling. A separate read-only advisory preview compares the active vulnerability generation with a complete saved package job. A human-started durable apt review now records bounded findings and source identity; broader ecosystem coverage remains pending.

## P05 timed-rule replay evidence

The shared alert detector now applies the bounded correlation threshold before
creating a live alert. Replay uses the same detector with an event-relative UTC
clock, so count and distinct thresholds, group isolation, and window expiry
produce the same temporary alert result on retained events. Invalid,
out-of-order, or oversized timed events are skipped and reported as partial
correlation coverage. The Rules screen names complete, partial, and older-Agent
unavailable coverage. A replay run ID includes the full rule condition and
correlation settings, so editing a rule produces a different identity.

The full Agent suite, focused Rules UI tests, App typecheck, and two live
Unix-socket replay fixtures pass. The socket fixture confirms deterministic
results, correct rule identity, and unchanged event/audit counts. A broad
cross-decoder replay fixture matrix remains to be added.

## Verification record

Update this table as each slice is built. A selected item becomes implemented
only after its named tests pass and the documented integration scope is tested.

| Phase | Items | Code evidence | Acceptance evidence | State |
|---|---|---|---|---|
| A | P01, P06, P07 diagnostics, P11, P12 | Agent pipeline metrics, Core display, typed RPC errors, config origins/previews | P06 Agent preview tests, Settings UI test, and typecheck pass; desktop-to-package load/denial acceptance remains | In progress |
| B | P02–P05, P13–P16 | P02 inventory generations, P03 durable jobs, P04 independent signed/unverified content, P05 replay, P13 action journal | Agent unit/socket tests and frontend typecheck pass, including signed content tamper refusal and non-passing vulnerability metadata; P14 recursive file watching and P16 filtered Docker event reconciliation are covered by live local-socket fixtures; broad crash-boundary and permission/load matrices remain pending; P15 unknown status is surfaced, while broad e2e/crash-boundary acceptance remains pending | In progress |
| C | P07 recovery, P08–P10 | P10 now includes same-Agent SQLCipher store backup/restore CLI alongside App evidence backup | Encrypted round-trip, corruption, wrong-passphrase, missing-key, identity-refusal, and interrupted-swap tests pass; CLI backup and confirmed restore pass through a PTY fixture, and the GPT wrapper is tested to target the isolated Agent store; an extracted-package CLI backup/restore rehearsal passes; installed-service rehearsal remains pending | In progress |

## GPT Agent package upgrade recovery

The standalone `symbiot-gpt-agent` maintainer scripts track whether its service was active before an upgrade. A successful upgrade or abort restores a previously running service without enabling one the owner had disabled. An inactive service stays inactive; a fresh install still enables it. The pre-upgrade snapshot is written as a mode-0600 local tar archive through a partial file and contains both the encrypted database and its machine key. It is a root-only local rollback aid, not the portable passphrase-encrypted backup created by `symbiot backup`. An archive failure aborts the upgrade, removes the partial file, and the unwind restarts the old service. The first upgrade from older packages without a recorded marker infers intended startup from the enabled setting. Rootless maintainer-script fixtures cover those states; a live systemd package upgrade remains the release gate.

## Agent-only source branch

The `gpt/standalone-agent` orphan branch contains a copy of the Agent source, eBPF crates, package scripts, Agent fixtures, and its install/SSH guide. The desktop code stays on `gpt/frontend-replacement`, where the Agent also remains. A fresh eBPF-enabled package built from the isolated branch passed package structure, maintainer-script lifecycle, refusal/admission/lost-reply fixtures, and direct OpenSSH relay plus PTY acceptance against the GPT desktop. This verifies the copied package path, not an installed-service upgrade on another PC. Keep the branch in sync when Agent code changes.

## P15 automatic-update schedule evidence

The partial built-in preview now contains 50 checks. On Debian and Ubuntu, the new automatic-upgrade check reads at most 128 APT configuration entries and 256 KiB of source, respecting APT fragment filename and lexical-order rules and the later main apt.conf file. It requires an explicit unattended-upgrade schedule, the unattended-upgrades package, and an active, enabled apt-daily-upgrade.timer. A disabled setting, missing package, or inactive/disabled timer fails this narrow check. Missing or unsupported configuration, unsafe files, source limits, APT_CONFIG, includes, #clear, and distribution mismatch remain unknown. A separate check reviews effective allowed security-origin patterns; neither check proves the matching repository is active or updates succeeded, and the whole assessment remains partial and non-passing. The APT file ordering and fragment rules follow the [Debian apt.conf manual](https://manpages.debian.org/unstable/apt/apt.conf.5.en.html).

## P15 effective APT security-origin evidence

The 50th built-in check runs the fixed read-only `apt-config dump` command with a three-second and 64 KiB output bound, then examines at most 4,096 lines for recognized Debian or Ubuntu `Unattended-Upgrade::Allowed-Origins` and `Origins-Pattern` security entries. A supported default security pattern passes this narrow configuration check. Missing, custom, malformed, oversized, or unavailable output, an `APT_CONFIG` override, and other distributions remain unknown. It does not prove that a security repository is enabled or that any update succeeded. The preview remains partial and non-passing. The recognized defaults follow [Ubuntu automatic-update documentation](https://ubuntu.com/server/docs/how-to/software/automatic-updates/) and [Debian's unattended-upgrades configuration](https://sources.debian.org/src/unattended-upgrades/2.12/data/50unattended-upgrades.Debian).

## P15 Agent executable-path evidence

The 49th built-in check inspects the PATH of the running Agent service only. It accepts at most 4 KiB and 16 entries, requires absolute stable directories, deduplicates repeated entries, and checks each ancestor for owner/write control, then reuses the bounded no-symlink directory/entry owner and write-bit scan. Writable or non-root-controlled entries fail; missing, relative, symlinked, unusual, oversized, or otherwise incomplete evidence stays unknown. It does not assess a logged-in user's shell PATH or sudo secure_path, and the entire Config Check remains partial and non-passing. The fixture covers safe, writable, symlinked, relative, empty, and over-limit paths, including writable and symlinked ancestors.

## P11–P12 package-extracted failure acceptance

`packaging/gpt/test_failure_matrix.py` extracts a freshly built eBPF-enabled GPT `.deb` and runs its actual `symbiotd` binary with a disposable unprivileged Agent socket and encrypted store. It verifies typed refusal before handshake, operator and malformed-write denials without a saved run, the 21st-client refusal at the 20-client limit and recovery after slots free, and a human-started saved Config Check run whose reply is deliberately truncated but whose evidence and audit record remain durable. The preview remains 50-check, partial, and non-passing. The standalone package file contract also passes. This covers the packaged Agent boundary; a packaged desktop using SSH to this extracted binary under mid-flight transport failure and a systemd installed-service rehearsal remain outstanding.

## P07 and P11 packaged desktop relay acceptance

`tools/dev/check-ssh.py --package <debug-deb>` extracts a GPT package into its disposable SSH fixture. The real desktop Rust tunnel authenticates through a loopback OpenSSH server to that packaged Agent, reads identity and status, removes its forwarding socket, and rejects a changed host key. The native PTY acceptance also passes through the packaged Agent. No machine SSH trust, installed service, or original symbiot checkout is changed. This proves the normal desktop-to-package path, not an in-flight failure outcome or an installed-service upgrade.

## P05 normalized category and type replay matrix

A real Agent-socket fixture now normalizes one event for each of the 61 currently declared category/type pairs across 22 event categories. It loads one YAML rule per pair, compares every live detector rule ID with a repeated retained-event replay, and verifies no event or audit mutation. The asserted pair count makes schema additions require an explicit test update. This extends the earlier process/network/DNS/file field matrix; source-specific decoders and more field/operator combinations still need coverage.

## P05 source-field operator replay matrix

A second Agent-socket fixture normalizes matching and nonmatching process, network, DNS, and file events for all 15 built-in leaf operators. It loads the corresponding rule definitions, compares exact live detector IDs with two repeated retained-event replays, and checks that the replay changes neither events nor audit records. These are synthetic normalized producer events, so raw eBPF/other source-decoder fixtures and list-backed matching remain separate work.

## P06 effective configuration preview validation

The read-only preview now rejects zero capture rates and capacity, out-of-range per-source EPS, storage values that would truncate to u32, empty paths, and numbers TOML cannot represent. A change to either loopback alias is reflected in both fields; conflicting values are refused. Unit and real Agent-socket fixtures confirm generation checks, typed refusal, no write/apply, and unchanged effective configuration and audit state. This does not add a configuration apply action.

## P05 raw DNS wire replay fixture

A socket fixture now parses raw DNS query and compressed-answer wire bytes through the production DNS parser and event constructors before normalization. Matching query and response rules produce the same two live and replay alerts; a different query does not match. Two replay calls agree and leave stored events and audit records unchanged. This proves the DNS wire path, not raw process/network/file/eBPF decoder coverage.

## P05 raw process and network replay fixtures

Raw `/proc` process stat/cmdline/status/executable fixtures and `/proc/net/tcp` rows now pass through the production poller, normalizer, live detector, encrypted event store, and read-only socket replay. Feature-gated `ProcEvent` and `TcpEvent` records pass through the production eBPF userspace converters and the same live/replay path without requiring kernel attachment. Each fixture compares live and replay rule IDs, repeats replay for deterministic output, and confirms event and audit counts do not change. File-source raw replay and privileged live kernel attachment remain separate acceptance work.

## P05 named-list replay coverage

The Agent stores bounded, typed named lists in its encrypted module store. A human can add or replace values through `lookups.update` on the Rules page; `lookups.list` reports names, types, counts, revision, and digest without returning list contents. IP, CIDR, domain suffix, hash, and text matching use the same active lookup generation in live detection and read-only replay. A referenced list that is missing excludes the whole rule, including negated and suppression expressions. Replay reports active and evaluated rule counts, `list_evaluation` (`not_needed`, `unavailable`, `partial`, or `applied`), and the active list generation digest. The digest contributes to the replay run ID, so a list update changes replay identity. Agent unit, alert, socket, Rules UI, and App typecheck checks pass. The encrypted catalog retains the current generation and eight prior revisions. The Rules page can replay a selected retained revision, and a socket fixture verifies that an earlier result survives later list edits. A revision older than the retention window is rejected. Replay defaults to the latest revision and does not automatically select the list state from each event’s capture time.

## P12 named lookup write failure evidence

The ninth direct human write, `lookups.update`, and its `lookups.list` read are now in the Agent socket and desktop disconnect matrices. Socket checks cover pre-handshake refusal, operator/AI denial, malformed input, 20-client overload refusal, unterminated-frame discard, and unchanged encrypted revision after denied writes. A complete update whose reply is lost remains encrypted and auditable through a fresh socket and reopened store. The eBPF-enabled GPT package extracted from a fresh debug build passes lookup pre-handshake, actor/malformed-input, and truncated-reply recovery checks. The full 70-case socket suite passes serially; three inventory fixtures timed out under a parallel run and then passed in the serial run.
