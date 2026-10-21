# Verified completion target

The target is 756 passing documented behaviors out of 945. The implementation
candidate set contains 829. Requirements remain in the denominator even when
deferred, blocked, changed by an explicit user preference or unsupported on this
PC. Existing frontend appearance follows the supplied application; documentation
frontend designs are not the replacement reference.

## Measurement

The complete numbered behavior and named-test catalog is in
tools/dev/behavior-catalog.json. Reviewed bindings are in
 tools/dev/behavior-bindings.json. Run from the GPT repository:

~~~sh
python3 tools/dev/coverage.py run agent
python3 tools/dev/coverage.py report
~~~

The runner stores receipts and reports under target/behavior-coverage. A passing
claim needs all reviewed named tests, a successful suite, the documented test
level, and unchanged Agent sources, catalog and binding review. Ignored tests,
weaker substitute checks, old tracker clicks and stale logs do not count.

The evidence audit is incomplete. An unverified entry does not establish that a
feature is absent. The earlier 50–60% estimate was not a measured score and must
not be represented as one. Only the reviewed bindings have been audited so far.

## Delivery order

| Stage | Work | Current state |
|---|---|---|
| Foundation | catalog, reviewed evidence, isolated Agent package, migration recovery | Catalog and runner implemented; package prepared; behavior mapping continues. |
| Capture | process, TCP/UDP, DNS, files, security syscalls, bounded pipeline | TCP probes/loader integrated; local privileged acceptance pending. UDP remains polling; DNS payload, file and syscall sources remain unfinished. |
| Detection | file/kernel changes, safe malware tests, DNS/threat lists, real alert evidence | Existing rules/alerts retained; remaining modules require implementation. |
| Actions | typed privileged executor, real enforcement, protection guards, undo and audit | Planner and audit retained; actual privileged response remains unfinished. |
| Management | rule/profile/module/retention editing, inventory, logs, cron, containers, assessments | Existing services retained; missing capabilities require real services and screens. |
| Remote control | standalone Agent, encrypted connection, machine isolation, later certificate pairing/roles | SSH fixed relay and desktop machine selection implemented; acceptance and package installation tracked separately. |
| AI and coding | evidence-based investigation, structured drafts, sandbox, diffs, Git, saved commands | Existing AI endpoints, approval flow, terminal and checkpoints retained; full tool investigation and coding runtime remain unfinished. |
| ML and Canvas | full features/scoring/model lifecycle; validated graph actions | Existing labeling/training/routing retained; full documented pipelines remain unfinished. |
| Final gate | real-PC acceptance, builds, install/upgrade/remove, mapped coverage | Cannot declare 80% until at least 756 behaviors have current passing evidence. |

The selected set is documented v1 plus return-queue groups 1–7, 10, 12 and 13.
Deep inspection/privacy expansion, route probing, cloud sources and the media
pipeline remain deferred (116 behaviors). Existing working features remain.

## Validation boundaries

Only this PC is the acceptance target. Loopback SSH proves encrypted transport
to an independent local Agent, not multi-machine or cross-distribution operation.
BPF compilation is not successful kernel attachment or a latency measurement.
A package build is not an installed/upgrade/rollback acceptance result.

The GPT installation uses symbiot-gpt-agent.service, /run/symbiot-gpt,
/var/lib/symbiot-gpt, /etc/symbiot-gpt and /usr/lib/symbiot-gpt. Administrator
installation is required to exercise privileged capture here. The desktop and
its terminal continue running as the normal user.


## Separate reliability and recovery track

All sixteen additions in [RELIABILITY-ADDITIONS.md](RELIABILITY-ADDITIONS.md) are selected for implementation after review against this codebase. They are additional to the 756/945 milestone and are tracked separately; their behaviors do not change that denominator. Work proceeds through evidence and safeguards, reliable processing, then local delivery and recovery. The direct SSH relay to independently installed Agents remains the connection model. Selection does not imply implementation or passing evidence.
