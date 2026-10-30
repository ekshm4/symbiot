# Opportunity Assessment

**Status:** Draft v0 · 2026-10-01 · owner: Ek · rewritten after the first
round of charter interviews (`CHARTER-USERS.md`).

This answers ten questions about the **problem**, not the solution, and ends
in a go / no-go. It comes before every other discovery and go-to-market
document. The question set follows Marty Cagan, *Inspired* (ch. 11). The
answers are Symbiot's own.

Each answer has a **confidence** level:

- **Known:** we have evidence, with the source listed.
- **Believed:** it's reasoned but untested.
- **Guess:** someone needs to test it.

Every Believed or Guess answer appears as a hypothesis in
`VALIDATION-PLAN.md`. Lines marked **NEEDS EK** wait on an owner input.

---

## 1. Exactly what problem does this solve? (value proposition)

**Draft answer (Believed):**

> People who run Linux machines for real work can't tell, in plain terms,
> whether a machine is doing something it shouldn't, and they have no safe
> way to act when it is. The tools that could tell them are either a single
> narrow check (a firewall prompt, a rootkit scan), or a server-based
> platform built for a security team. Both leave the user to put the story
> together from raw logs.

**One-line version, to test:** *"Know what every program on your Linux
machine is doing, in one sentence, and stop it safely, without sending
your data anywhere."*

**What this is not:** a feature list. The vision's "Complete" pillar
describes the eventual solution. It is not the problem, and it must not
drive v1 scope (see `PERSONAS.md` and D-061).

**What would change it:** interviewees can't name a recent moment when
they didn't know what a machine was doing (H1 in `VALIDATION-PLAN.md`).

## 2. For whom do we solve it? (target market)

**Draft answer (Believed):** developers and technical people who run Linux
day to day and also look after at least one other Linux box (a VPS,
homelab or Raspberry Pi), and who are **not security specialists**. Full
persona, secondary persona and the "not for v1" list are in
`PERSONAS.md`.

**NEEDS EK:** first market focus. Options:

- (a) global English-speaking developers
- (b) East Africa first
- (c) both, with East Africa as charter users

## 3. How big is the opportunity? (market size)

**Known inputs:**

- 27.7% of professional developers use Ubuntu at work, and 17.6% use Linux
  (not WSL) personally. Source: Stack Overflow Developer Survey 2025,
  Technology section.
- Wazuh, the closest server-based reference, reports 15M+ protected
  endpoints, 100K+ enterprise users and 30M+ yearly downloads (wazuh.com,
  checked 2026-10-01). That is demand for host security at server scale,
  not for a personal cockpit.
- Warp reports about one million developers using an AI terminal (Help Net
  Security, 2026-04-30). That shows developers will adopt a new AI tool for
  daily work.

**Bottom-up model (Guess).** Every input is a number to replace with real
data:

```
reachable Linux developers in our channels (R)
× try it after hearing about it (t)
× keep it after 30 days (k)
× pay (p)
× price (P)
= revenue from individuals
```

The earlier scenarios (individuals only) gave:

| Scenario | ARR |
|----------|----:|
| Cautious | ~$1.2K |
| Base | ~$12K |
| Strong | ~$92K |

Freemium-to-paid in 2026 has a median around 8%, with the bottom quartile
under 2.5% (ChartMogul / Growth Unhinged / ProductLed benchmark, via
Userpilot). Plan with 2.5% until our own data replaces it.

**Conclusion (Believed):** sales to individuals alone don't make a
business. The **small-team plan** (a team lead buying for 3–20 machines)
is the path to revenue that matters. It gets tested separately
(H9, H10).

## 4. How will we measure success? (metrics)

For discovery, the pass marks are in `VALIDATION-PLAN.md` §1 and the decision gate in §4. For the
product after launch, the draft north-star metric is:

**Weekly protected machines with the App opened at least once that week.**

In words: weekly active machines that are both protected and looked at.
It counts protection that people actually use, not installs.

The full metric tree is part of `METRICS.md`, which is Wave 2.

## 5. What alternatives exist now? (competition)

| Alternative | What it covers | Gap for our persona | Confidence |
|-------------|----------------|---------------------|------------|
| Little Snitch for Linux (Objective Development, April 2026) | per-app connections, blocking, eBPF, web UI | free. Kernel part and UI are open source; the back end is closed. Network only. The maker says it isn't meant to stop software that is trying to evade it. Confirmed on kernel 6.12+. | Known (Help Net Security, 2026-04-10) |
| OpenSnitch | per-app firewall prompts | network only; no host security or explanations | Known |
| Portmaster (Safing) | app firewall, privacy network | network and privacy focus. Paid tiers; Pro dropped to €80 a year (Safing blog, 2026-02-24). | Known |
| Wazuh | full host security, compliance | needs a manager, indexer and dashboard; built for teams and SOCs | Known |
| CrowdSec | shared, community IP blocking | server and edge focus; B2B pricing | Known |
| Falco / Tetragon | eBPF runtime security | built for Kubernetes and cloud; rules-first; not for a person at a desk | Believed |
| The DIY kit: auditd, rkhunter, ClamAV, Lynis, `ss`, `journalctl` | each piece | the user puts the story together by hand | Known |
| **Do nothing** | — | the most common choice. Interviews must find out why. | Believed |

Read the "do nothing" row first. Cagan's point (ch. 34) is that the real
competition is often the alternative people already put up with.

## 6. Why are we best suited to do this? (differentiator)

**Draft (Believed):** it's the only tool that puts these three things on
one machine, with no server:

1. **Host-security depth.** File integrity, malware, config checks,
   vulnerabilities, logs, containers and response. This is the
   Wazuh-agent-and-manager part (`00-foundation/AGENT-VS-WAZUH.md`).
2. **Per-program network truth.** The Globe, a Little Snitch-style per-app
   view, and opt-in deep inspection.
3. **Plain language plus an AI that can act**, but only through PLAN →
   CONFIRM → EXECUTE (P2, P3).

**The two-minute test (Cagan ch. 41):** can Ek explain this difference to
a smart customer in one minute? Practice it in every interview and record
whether they repeat it back.

**Honest weaknesses:**

- solo founder
- a 152-spec scope
- no brand yet
- no public security track record

`CHARTER-USERS.md` and the trust documents exist to reduce the last two.

## 7. Why now? (market window)

- **Category proof (Known):** Little Snitch arriving on Linux in April 2026
  shows a known vendor sees demand for "what are my apps connecting to" on
  Linux. It covers network only and avoids host security.
- **Technology (Known):** eBPF with BTF ships in mainstream distro kernels,
  and Rust eBPF tooling (aya) is mature. A light, live agent is practical
  now in a way it wasn't five years ago.
- **New pain (Guess, test as H3):** AI coding agents and MCP tools now run
  commands on developers' machines. "What did that agent just do on my
  laptop?" may be a fresh, angry question that nobody answers locally.
- **Expectations (Believed):** Warp open-sourcing its client (April 2026)
  made AI-first terminals normal. People now expect an AI built into their
  tools.

## 8. How will we get it to market? (go-to-market)

**Draft (Believed):** developer-led and free first, then a team plan.

1. Charter users (6 referenceable at launch).
2. An open GitHub presence with the 60-second demo (`DEMO-BUILD.md`).
3. Launch posts in channels where Linux developers already talk. Channel
   rules go in `LAUNCH-KIT.md` (Wave 2).
4. A team plan sold to leads who show up through individual use.

**NEEDS EK:**

- license model, e.g. open core, source-available or closed
- how payments will be taken from Rwanda
- company setup

## 9. What factors are critical to success? (solution requirements)

These are constraints, not features:

- **Installs in one command** on Ubuntu, Debian and Fedora, and works with
  zero configuration (P12; Cagan ch. 38 on installation).
- **Stays inside the performance budget** on an ordinary laptop and a
  Raspberry Pi 4 (`03-agent/02-capture-core/SECTION.md`). Proven by
  [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md).
- **Trust before features.** It's a root daemon that watches everything.
  The trust documents (`80-go-to-market/trust/`) and a public `SECURITY.md`
  must exist before launch.
- **Never surprises the user.** No destructive action without confirmation.
  Gentle updates and rollback come in `RELEASE-AND-UPDATE.md` (Wave 2).
- **The demo works on the first try**, in 60 seconds.

## 10. Recommendation (go / no-go)

**GO for discovery. NO-GO for building beyond feasibility spikes**, until
the gates in `VALIDATION-PLAN.md` pass.

- **Time box:** 6–8 weeks from the start of charter recruiting.
  **NEEDS EK:** the hours per week Ek can give it.
- **Pivot signals:**
  - fewer than 5 charter users recruited after 3 weeks of active outreach
  - fewer than half of interviewees describe a real recent incident (H1)
  - value scores flat below 6/10 after three prototype rounds
- **Pivot options, already written down so they aren't invented under
  pressure:**
  - a network-only cockpit (the Globe plus blocking)
  - a team product first
  - an "AI agent watcher" for developer machines, if H3 turns out to be
    the strongest pain

---

## Sources

- Stack Overflow Developer Survey 2025, Technology: https://survey.stackoverflow.co/2025/technology
- Wazuh home page (adoption figures): https://wazuh.com/
- Little Snitch for Linux: https://www.helpnetsecurity.com/2026/04/10/little-snitch-for-linux-privacy/ · https://obdev.at/products/littlesnitch-linux/download.html
- Portmaster Pro price: https://safing.io/blog/2026/02/24/price-update/ · https://safing.io/pricing/
- Warp open-source client: https://www.helpnetsecurity.com/2026/04/30/warp-open-source-client/
- Freemium conversion benchmarks: https://userpilot.com/blog/freemium-to-premium/
- Method: Marty Cagan, *Inspired*, ch. 11 (opportunity assessment), ch. 34–35 (emotion and adoption), ch. 41 (worry list)
