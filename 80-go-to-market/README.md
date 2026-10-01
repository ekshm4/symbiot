# 80-go-to-market

How Symbiot reaches people and earns their trust.

## Written now (Wave 1)

| File | What |
|------|------|
| `trust/WHAT-LEAVES-YOUR-MACHINE.md` | every feature that can use the network: its default, what's sent, how you can see it |
| `trust/SECURITY-OVERVIEW.md` | how the Agent's power is limited, how data is protected, and what Symbiot does **not** protect against |
| `../SECURITY.md` (repo root) | how to report a vulnerability |

The trust documents come first because charter users test them in
prototype round 2 (`70-discovery/VALIDATION-PLAN.md`, H5).

## Written after the validation gate (Wave 2, D-061)

These depend on what charter users say. Writing them earlier would mean
writing guesses (Cagan, *Inspired*, ch. 12 and 20).

| File | Waits for |
|------|-----------|
| `POSITIONING.md` | first-impression quotes and the one-minute test (H2, H7) |
| `COMPETITIVE-LANDSCAPE.md` | the first competitor-watch run (Ops Agent T8) |
| `MVP-SCOPE.md` | the gate passing. It's frozen there. |
| `PRICING-AND-PACKAGING.md` | willingness to pay (H8, H9). It includes the cost side: AI inference, code signing, update hosting, payment fees from Rwanda. |
| `METRICS.md` | the north-star metric confirmed in `OPPORTUNITY-ASSESSMENT.md` §4 |
| `LAUNCH-KIT.md` | channels, rules, the 1-week rapid-response plan after launch (Cagan ch. 25) |
| `RELEASE-AND-UPDATE.md` | signing, update channels, rollback, gentle rollout (Cagan ch. 24) |

The Part B specs come in Wave 2 too: n8n integration, playbooks and
feedback (D-053 to D-056), plus `99-integration/demo-mode` and
`ops-automation`.
