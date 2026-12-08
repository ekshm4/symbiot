# Security policy

Symbiot is a security tool, so a weakness in it can hurt the people who
trust it. If you find one, please tell us privately first. We'll work with
you and credit you, if you want credit.

## How to report

- **Email:** `security@<domain>` (**NEEDS EK:** set up the address before
  any public release; until then use GitHub's private vulnerability
  reporting on this repository)
- **Or:** GitHub → this repository → *Security* → *Report a vulnerability*

Please include:

- what you found
- how to reproduce it
- the version, distro and kernel
- what an attacker could do with it

Don't include real personal data from anyone's machine.

## What happens next

| Step | Target time |
|------|-------------|
| We confirm we got your report | within 3 working days |
| First assessment (is it real, how severe) | within 10 working days |
| A fix or a plan, shared with you | within 30 days for high or critical issues |
| Public advisory, after a fix is available | coordinated with you; normally within 90 days of your report |

Symbiot is built by a very small team. If we're going to miss a target,
we'll tell you, and we won't go quiet.

## In scope

- `symbiotd` (the Agent), the `symbiot` CLI, and the Symbiot App
- the Tool API (local socket, remote server, MCP bridge)
- anything that breaks the promises in
  `80-go-to-market/trust/WHAT-LEAVES-YOUR-MACHINE.md` or
  `80-go-to-market/trust/SECURITY-OVERVIEW.md`. **Data leaving the machine
  when it shouldn't is always a security bug.**
- ways for AI to act without a person's confirmation, including prompt
  injection that leads to an action
- release packages and their signatures (once releases exist)

## Out of scope

- attacks that need root on the machine already (see the overview §6),
  unless Symbiot makes them **easier** or **silent**
- denial of service by overwhelming eBPF capture, when Symbiot reports the
  dropped events as designed
- problems in third-party services you connect yourself (AI providers,
  cloud accounts, feeds); report those to that provider
- social engineering, or physical access to an unlocked machine

## Safe harbor

We won't take legal action against good-faith research that:

- follows this policy
- only touches your own machines and accounts
- doesn't access or keep other people's data
- gives us reasonable time to fix the problem before it's made public

## Rewards

There's no paid bug bounty yet. We'll credit you in the advisory and the
changelog if you want, and we'll say so here if that changes.
