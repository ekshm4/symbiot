"""ARCHIVE — used once in Pass A (2026-10-01) to write 20-increments/.
The INCREMENT.md and RETURN-QUEUE.md files are now the source of truth and are edited by hand
(prompts/planning/pull-next-increment.md). Re-running this would overwrite those edits. Kept for the record."""
import os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from increment_data import *
R = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))  # repo root
D = os.path.join(R, '20-increments')

def nb(p):
    t = open(f'{R}/{p}/product.md').read()
    s = t.split('## Behavior\n')[1].split('\n## ')[0]
    return len(re.findall(r'^\d+\. ', s, re.M))

def fmt(b):
    if b == 'all':
        return 'all'
    out, i = [], 0
    while i < len(b):
        j = i
        while j + 1 < len(b) and b[j + 1] == b[j] + 1:
            j += 1
        out.append(str(b[i]) if i == j else f'{b[i]}–{b[j]}')
        i = j + 1
    return ', '.join(out)

def count(I):
    return sum(nb(sp) if b == 'all' else len(b) for st in I.values() for sp, b, _ in st), len({sp for st in I.values() for sp, _, _ in st})

def table(rows):
    lines = ['| Spec | Behaviors | Note |', '|------|-----------|------|']
    for sp, b, note in rows:
        lines.append(f'| `{sp}` | {fmt(b)} | {note} |')
    return '\n'.join(lines)

STEP_TITLES = {
    'frontend': ('Step 1 — Frontend', 'Screens first, against the testkit fakes and then `mock-agent` replaying fixtures. Nothing real is needed yet.'),
    'backend': ('Step 2 — Backend (the App\'s Rust side)', 'Replaces the fakes at the contract boundary (`app-agent-protocol`, `tool-api`). The App now runs end to end against `mock-agent`.'),
    'agent': ('Step 3 — Agent (`symbiotd`)', 'Produces the same contract for real. `mock-agent` is swapped for the real Agent; the screens do not change.'),
    'integration': ('Step 4 — Integration', 'Proves the whole slice on real machines and prepares the release.'),
}

def write_inc(folder, title, status, goal, user_story, timebox, step0, fixtures, I, extra_steps, done, release, after):
    b, n = count(I)
    parts = [f'# {title}', '',
             f'**Status:** {status}', f'**Size:** {n} specs, {b} behaviors · **Time box:** {timebox}', '',
             '## Goal', goal, '', '## What a user can do when this ships', user_story, '',
             '## Build order inside this increment (D-063)', '',
             'Frontend → backend → agent → integration. Each step builds against the contracts and mocks, so it can start before the next layer exists. Agent feasibility spikes run in parallel with step 1.', '',
             '### Step 0 — Foundation tooling', step0, '']
    for step in ('frontend', 'backend', 'agent', 'integration'):
        if step in I:
            t, d = STEP_TITLES[step]
            parts += [f'### {t}', d, '', table(I[step]), '']
        elif step in extra_steps:
            t, _ = STEP_TITLES[step]
            parts += [f'### {t}', extra_steps[step], '']
    parts += ['### Fixtures and mocks used', fixtures, '',
              '## Done when', done, '', '## Release', release, '', '## After this increment', after, '',
              '---', '*Behaviors are the numbered items under `## Behavior` in each spec\'s `product.md`. "all" means every behavior in that spec. A behavior belongs to exactly one increment or one return-queue group (`tools/docs/check_docs.py` checks this). The build prompt is `prompts/build/build-kickoff-increment.md`.*', '']
    os.makedirs(os.path.join(D, folder), exist_ok=True)
    open(os.path.join(D, folder, 'INCREMENT.md'), 'w').write('\n'.join(parts))
    return b, n

RELEASE = '''- Release notes in plain language: what is new, what is not there yet.
- Rollback: the previous package stays installable; `symbiot doctor` reports the version; data migrations are reversible or backed up first.
- A fix week: the week after shipping is for fixing what charter users hit, not for new features (Cagan, ch. 25).
- Before release: `99-integration/release-checklist` items that apply to this slice, no demo code or fixtures in the package (D-057), and `80-go-to-market/trust/WHAT-LEAVES-YOUR-MACHINE.md` still true.'''

b0, n0 = write_inc('inc-0-walking-skeleton', 'Increment 0 — Walking skeleton',
    'Not started · may start when the validation gate passes (D-061) and spikes S1, S2 and S10 pass',
    'One kind of event flows end to end, from an installed package on a real machine into the App. It proves the pipe, the packaging and the contracts — not the features.',
    'Install a `.deb`, open the App, and watch programs start and stop on this machine in a live list. Run `symbiot status` and `symbiot events tail` on the command line.',
    '2–3 weeks (**NEEDS EK:** weekly hours)',
    '- `tools/mocks/mock-agent` with the subset this increment needs: `system.hello`, `system.status`, `events.subscribe`, `events.query`, scenario replay (`00-foundation/mocks/mock-agent.md`).\n- Fixture scenario `quiet_day` and the tool descriptors under `tools/fixtures/`.\n- The App testkit (`app/src/testkit`) with fake services.',
    '`quiet_day` (normal activity), `flood` (queue limits), testkit fakes, `mock-agent`.',
    INC0, {'integration': 'No integration spec behaviors yet. The increment acceptance test below stands in for them: install on a clean Ubuntu 24.04 VM, start, see events.'},
    '- `sudo apt install ./symbiot*.deb` on a clean Ubuntu 24.04 VM, then opening the App, shows live process starts within 2 minutes.\n- `symbiot status` is green and `symbiot events tail` streams the same events.\n- Every pulled behavior has its named test passing in CI.\n- Spikes S1, S2 and S10 have passed (`10-discovery/FEASIBILITY-SPIKES.md`).',
    RELEASE.replace('- A fix week', '- Internal only: increment 0 goes to Ek\'s own machines, not to charter users.\n- A fix week'),
    'Increment 1 builds on this skeleton. Nothing here is thrown away.')

b1, n1 = write_inc('inc-1-see', 'Increment 1 — See',
    'Not started · after increment 0',
    'A user sees what every program on the laptop talks to, on the Globe and per program, and gets plain-language alerts with evidence and an Explain button. Read-only: nothing can be changed yet.',
    'Amani installs Symbiot on a laptop, sees the live Globe and the per-program list, opens a flagged connection, reads why it was flagged in one sentence, and asks Explain (local model by default). The status bar shows nothing leaves the machine.',
    '6–8 weeks (**NEEDS EK:** weekly hours)',
    '- `mock-agent` gains alerts, `destinations.*`, `network.process_rollup` and `lookups` from the scenarios below.\n- `mock-llm` scripts for Explain.',
    '`globe_session`, `destinations_mix`, `process_rollup`, `sysupd_exfil` (alert only), `quiet_day`, `flood`, mock-llm `explain` and `prompt_injection` scripts.',
    INC1, {},
    '- At least 6 charter users run it on their real laptops for 2 weeks.\n- Prototype test tasks T1, T2, T3 and T5 reach ≥ 80% success with the real App.\n- No data leaves by default: checked with `ss`/`tcpdump` against `WHAT-LEAVES-YOUR-MACHINE.md`.\n- The capture and pipeline budgets hold on the reference laptop.',
    RELEASE,
    'Increment 2 adds actions and the server. Feedback from this increment re-ranks the return queue.')

b2, n2 = write_inc('inc-2-stop-and-server', 'Increment 2 — Stop, and the server',
    'Not started · after increment 1',
    'A user can act safely — block a destination, stop a program — always through PLAN → CONFIRM → EXECUTE with dry run, undo and audit, and can watch a server from the laptop.',
    'Amani blocks the flagged connection from the Globe panel, sees exactly what will change and how to undo it, confirms, and finds it in the audit log. Then pairs the VPS with a one-time code and sees both machines in the project switcher; on the server, confirms a plan from the CLI.',
    '4–6 weeks (**NEEDS EK:** weekly hours)',
    '- `mock-agent` plan lifecycle with gates from the built-in profiles, and `--role viewer` for permission tests.\n- A second `mock-agent` instance acting as the remote server.',
    '`sysupd_exfil` (block and stop plans), `docker_cleanup` (plan view with a destructive step), `quiet_day`.',
    INC2, {},
    '- Charter users block and undo a real destination and pair a real server; tasks T4, T6 and T7 reach ≥ 80%.\n- Every action appears in the audit log and `audit.verify` is `ok`.\n- Multi-machine and permission end-to-end tests pass.\n- This completes **v1** (increments 0–2). The L1 demo and launch work (`10-discovery/DEMO-BUILD.md`, Wave 2 documents) use this build.',
    RELEASE,
    'v1 is complete. The next increment is pulled from the return queue with `prompts/planning/pull-next-increment.md`.')

# Return queue
lines = ['# Return queue', '',
         '**Status:** Proposed · ranked · re-ranked after every increment from charter-user evidence (`prompts/planning/pull-next-increment.md`).', '',
         'Everything here is part of the product (D-064). Nothing was deleted. A group comes back when its trigger is met, not when it is next in a list. When a group is pulled, its specs are refreshed first (`prompts/planning/spec-refresh.md`), then it becomes an increment with the same frontend → backend → agent → integration order.', '',
         '| Rank | Group | Specs | Behaviors | Comes back when |', '|-----:|-------|------:|----------:|-----------------|']
qb = 0
for r, name, trig, items in Q:
    b = sum(nb(sp) if bb == 'all' else len(bb) for sp, bb in items); qb += b
    lines.append(f'| {r} | {name} | {len(items)} | {b} | {trig} |')
lines += ['']
for r, name, trig, items in Q:
    lines += [f'## {r}. {name}', f'**Comes back when:** {trig}', '', '| Spec | Behaviors | Note |', '|------|-----------|------|']
    for sp, bb in items:
        note = 'remaining behaviors of a spec started in v1' if bb != 'all' else ''
        lines.append(f'| `{sp}` | {fmt(bb)} | {note} |')
    lines.append('')
open(os.path.join(D, 'RETURN-QUEUE.md'), 'w').write('\n'.join(lines))
print('inc0', n0, b0, 'inc1', n1, b1, 'inc2', n2, b2, 'queue behaviors', qb)
