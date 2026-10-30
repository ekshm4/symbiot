# Tech Spec: Globe

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Context
d3-geo orthographic projection on canvas (Three.js not required). Consumes the `destinations` live channel from `03-agent/03-event-pipeline/known-destinations-cache`.

## Target layout
- `app/src/features/visual/globe/Globe.tsx` — canvas view
- `app/src/features/visual/globe/arcs.ts` — arc lifecycle, animation, bundling
- `app/src/features/visual/globe/world-110m.json` — bundled geometry

## Proposed changes
### 1. Projection and render
Globe, home ring, dots, arcs.

### 2. Arc lifecycle
Fade-in, settle, fade-out, seen-before tick.

### 3. Load handling
Bundling and density ring.

### 4. States
Empty, geo missing, reduced motion.

## Data and contracts
Types from `app/src/contracts/` (generated); uses `DestinationRecord` from the rebuild's contract additions.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `home_point` | component |
| 2 | `counters_strip` | component |
| 3 | `arcs_colored_by_verdict` | component |
| 4 | `new_vs_seen_animation` | component |
| 5 | `private_grouped` | component |
| 6 | `click_selects` | component |
| 7 | `flood_bundling` | component |
| 8 | `geo_missing_state` | component |
| 9 | `reduced_motion` | visual |
| 10 | `no_network` | e2e |

## Rollout / migration
None — new code.
