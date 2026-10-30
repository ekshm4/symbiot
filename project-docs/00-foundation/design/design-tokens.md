# Design Tokens

**Version:** 1.0.0 · Source: the standalone prototype, with type sizes raised
for readability (D-033, proposed). All App UI uses these tokens — no raw
colors or sizes in components.

> **Proposed role change (D-070), applied in design v2:** teal `--ok` becomes the
> brand and primary color; pink `--hot` is used only for ACT NOW, flagged,
> failing and destructive; blue `#4C8DFF` is added for FYI. Text on filled
> buttons is dark (`--bg`) in the dark theme. Light-theme accents: teal `#0B7A71`,
> pink `#C8104F`, amber `#9A5B0B`, blue `#1D4ED8`. The values below change to
> 1.1.0 once D-070 is accepted.

## 1. Color — dark (default)

| Token | Value | Use |
|-------|-------|-----|
| `--bg` | `#0C0B0E` | app background |
| `--srf` | `#15141A` | panels, cards |
| `--srf-2` | `rgba(20,18,24,.65)` | overlays, node bodies |
| `--ink` | `#EDEAE3` | primary text |
| `--mut` | `rgba(237,234,227,.52)` | secondary text |
| `--dim` | `rgba(237,234,227,.30)` | tertiary text, hints |
| `--ln` | `rgba(255,255,255,.12)` | borders, dividers |
| `--ln-soft` | `rgba(255,255,255,.09)` | subtle dividers |
| `--hot` | `#F5256F` | brand accent, `ACT NOW`, anomaly, primary action |
| `--hot-hover` | `#FF6398` | hover |
| `--hot-bg` | `rgba(245,37,111,.12)` | hot badge background |
| `--ok` | `#17A398` | `FYI`, normal, connected, success |
| `--ok-bg` | `rgba(23,163,152,.14)` | |
| `--warn` | `#D98E2B` | `WATCH`, suspicious, paused |
| `--warn-bg` | `rgba(217,142,43,.14)` | |
| `--neutral-bg` | `rgba(128,128,128,.14)` | exclude / unknown |
| `--glow-hot` | `0 0 26px rgba(245,37,111,.28)` | selected/active hot elements |
| `--glow-ok` | `0 0 26px rgba(23,163,152,.4)` | selected ok elements |
| `--shadow` | `0 6px 20px rgba(0,0,0,.45)` | floating panels |

## 2. Color — light

| Token | Value |
|-------|-------|
| `--bg` | `#F2EDE4` |
| `--srf` | `#FFFFFF` |
| `--ink` | `#17130E` |
| `--mut` | `rgba(23,19,14,.55)` |
| `--dim` | `rgba(23,19,14,.38)` |
| `--ln` | `rgba(23,19,14,.12)` |

Accent tokens (`--hot`, `--ok`, `--warn`) are the same in both themes.

## 3. Semantic mapping

| Meaning | Token |
|---------|-------|
| Risk `ACT NOW` / label `anomaly` / destructive | `--hot` |
| Risk `WATCH` / label `suspicious` / paused | `--warn` |
| Risk `FYI` / label `normal` / healthy / capturing-ok | `--ok` |
| Label `exclude` / disabled | `--neutral-bg` + `--dim` |
| Capture `CAPTURING` indicator | `--hot` pulsing (prototype) |
| Local-only / private badge | `--ok` |
| Cloud model in use | `--warn` badge "CLOUD" |

Color is never the only signal: every state also has a text label.

## 4. Typography

| Token | Value |
|-------|-------|
| `--font-ui` | `'Space Grotesk', system-ui, sans-serif` (weights 400–700) |
| `--font-mono` | `'IBM Plex Mono', ui-monospace, monospace` (weights 400/500/600) |

Both fonts are bundled with the App (no network fetch).

| Token | Size / line | Use | Prototype was |
|-------|------------|-----|---------------|
| `--t-label` | 11 px / 1.3, mono, 500, uppercase, letter-spacing 1.5px | section labels, pills, badges | 7.5–9 px |
| `--t-meta` | 12 px / 1.4, mono | timestamps, block headers | 9.5–10 px |
| `--t-body` | 13 px / 1.5, ui | body text | 11–12 px |
| `--t-body-lg` | 15 px / 1.5, ui | plain summaries in alerts | 13 px |
| `--t-code` | 13 px / 1.5, mono | terminal, code, technical fields | 11–12 px |
| `--t-h3` | 16 px, ui, 600 | panel titles | — |
| `--t-h2` | 20 px, ui, 600 | view titles | — |
| `--t-hero` | 32 px, ui, 700 | "See everything. Share nothing." | — |

Tracking: uppercase mono labels use 1.5–3 px letter-spacing (prototype
style: `SYMBIOT`, `LOCAL PIPELINE — LIVE`).

## 5. Spacing, radius, size

| Token | Value |
|-------|-------|
| `--sp-1` … `--sp-6` | 4, 8, 12, 16, 20, 24 px |
| `--r-sm` | 2 px (chips, table cells) |
| `--r-md` | 8 px (inputs, buttons) |
| `--r-lg` | 12 px (cards, modals) |
| `--r-pill` | 99 px (pills, status) |
| `--r-round` | 50% (dots, node ports) |
| `--titlebar-h` | 38 px |
| `--statusbar-h` | 26 px |
| `--hit-min` | 32 px minimum clickable size |

## 6. Motion

| Token | Value | Use |
|-------|-------|-----|
| `--anim-pulse` | `ckPulse 1.1s infinite` (opacity 1 → .25 → 1) | live/capturing dots, anomaly flag |
| `--anim-flow` | `ckDash 1.1–1.3s linear infinite` (stroke-dashoffset → −16) | active data edges on canvas |
| `--anim-blink` | `ckBlink` (steps) | terminal cursor |
| `--ease` | `cubic-bezier(.2,.8,.2,1)` 150 ms | hovers, panels |

When `ui.motion = false` or OS "reduce motion" is set, all infinite
animations stop (static state shown instead).
