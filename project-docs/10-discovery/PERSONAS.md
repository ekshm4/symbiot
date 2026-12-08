# Personas

**Status:** Draft v0, made of hypotheses · 2026-10-01 · decision **D-062**
(Proposed).

A persona is a made-up but believable person who stands for a group of real
users. It helps us make choices, especially about **who v1 is not for**
(Cagan, *Inspired*, ch. 17). These drafts come from the planning
conversation, not from interviews yet. Rewrite each one after the first 8
charter interviews and record what changed in §6.

`vision.md` lists four long-term user types and keeps them. This file
picks **one primary persona for v1**. When a feature matters to the
primary persona and not to anyone else, it's in. When it only matters to
a "not for v1" persona, it's out, even if it's already specced.

---

## 1. Primary: Amani, a developer who also runs a server

| | |
|---|---|
| **Who** | Full-stack developer, 24–35. Uses Ubuntu or Fedora daily. Rents one or two VPSs, sometimes runs a Raspberry Pi at home. Comfortable in a terminal, **not** a security person. |
| **Machines** | 1 laptop + 1–3 servers |
| **Today** | Runs `htop`, `ss -tp` and `journalctl` when something feels off. Installed fail2ban once from a blog post. Has a vague sense that "something might be on the VPS". |
| **Trigger moments** (to confirm) | A leaked `.env` or API key. A VPS CPU spike with no clear cause. An npm/pip package in the news for being malicious. An AI coding agent ran commands they didn't read. |
| **Dominant emotion** | Fear, plus the irritation of not knowing (Cagan ch. 34). An *Irrational* in Bonforte's terms if burned before: they overspend on the problem because they hate it. |
| **Goal** | "Tell me in one sentence whether my machines are OK, and let me fix it fast without breaking anything." |
| **Must have in v1** | per-program network view (Globe, Services Tree); plain alerts with evidence; safe block and quarantine with a plan; the same view for the laptop and the VPS (several Agents per App, D-005); headless CLI on the server |
| **Doesn't need in v1** | the compliance view, cloud audit sources, the media pipeline, ML labeling, the canvas builder |
| **Says no if** | it slows the laptop, needs a server or account, sends data out, or nags |
| **Pays?** | Maybe a small amount (H8). The bigger hope is that Amani brings Symbiot into a team (H9). |

## 2. Secondary: Lena, a team lead who buys

| | |
|---|---|
| **Who** | Tech lead or CTO of a team of 3–20 engineers at a startup or agency. Responsible for "security" with no security hire. |
| **Machines** | Team laptops + 5–30 servers |
| **Today** | Uses a mix of cloud provider dashboards and a spreadsheet of who has SSH access. Looked at Wazuh and found it too heavy to run. |
| **Emotion** | Fear of the client or investor question: "how do you secure your machines?" |
| **Goal** | Evidence that machines are watched, plus a simple answer for clients. |
| **v1 relevance** | Not the v1 design target, but **the person who pays**. Interview Lena from week 1 (H9–H11). If the team plan needs a central view, D-005 (no server) gets tested here first. |

## 3. Not for v1, written down on purpose

| Persona | Why not now | Where they go |
|---------|-------------|----------------|
| **Joe, a non-technical Linux owner** | Very few such people run Linux, and they're hard to reach. The vision's "non-coder installs and is protected" stays as the Simple-mode goal (D-025), but v1 design choices favor Amani. | Keep Simple mode as the default; don't test v1 against Joe. |
| **Sam, a SOC analyst** | Needs fleets, a central manager and SIEM integrations. That's Wazuh's job, and the central manager is rejected (D-048). | Point them to Wazuh. |
| **Lovers** (eBPF and terminal enthusiasts) | They love the technology and will mislead feature choices (Cagan ch. 35). Welcome them as testers and contributors, but **don't** count them as validation. | Screened out of charter users (`CHARTER-USERS.md` §3). |
| **Windows 10/11 x64 users** | Windows port approved (D-071). | First usable monitoring release in Phase 2. |
| **macOS users** | Agent deferred until after v1 (D-052). | Waitlist tag only. |

## 4. How personas cut scope

These are inputs to `MVP-SCOPE.md` (Wave 2), proposed and not yet frozen:

- **In for Amani:**
  - `01-frontend/09-visual-views/globe`, `globe-panels`, `services-tree`
  - `01-frontend/03-user-layer/*`
  - `01-frontend/04-action-confirm-ui/*`
  - `01-frontend/01-ui-shell/*`
  - `01-frontend/02-connections-ui/*`
  - `03-agent/13-cli-and-packaging/*`
  - the Agent sections those screens need
- **Probably later:**
  - `08-feature-views/compliance-view`
  - `11-settings/cloud-integrations-settings`
  - `08-feature-views/media-controls-ui`
  - `08-feature-views/ml-labeling-ui`
  - `07-canvas-builder/*`
  - deep inspection (TLS, D-028), depending on spike S7
- **Test before deciding:**
  - the coding agent and terminal (`06-terminal-and-coding-ui`). This
    depends on whether H3 (AI agent watching) is a real pain.

## 5. Questions every persona must answer after interviews

1. What happened the last time they worried about a machine? (the story,
   not opinions)
2. What did they do, and what did it cost them in time or stress?
3. What do they use today, and what do they hate about it?
4. Who else is involved: a team lead, a client, nobody?
5. What would make them uninstall a security tool on day 1?

## 6. Change log

| Date | Change | Evidence (interview IDs) |
|------|--------|---------------------------|
| 2026-10-01 | Draft v0 | none yet |
