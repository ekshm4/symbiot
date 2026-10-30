# Claude Design — full App brief (reference)

**Serves:** designing the screens of a return-queue group when it's pulled into an increment
**Inputs:** `01-frontend/DESIGN-BRIEF.md` (the full 59-screen brief) and the pulled group in `20-increments/RETURN-QUEUE.md`
**Outputs:** designs for the screens that group pulls, and only those
**Gate:** Ek reviews; charter users see the designs in the increment's step 1

Don't paste the whole brief. Paste:

1. The shared block at the top of `01-frontend/DESIGN-BRIEF.md`: the product
   description, tokens, type, spacing, motion and components.
2. Tier 0 (the shared shell), so new screens match.
3. **Only** the screen entries whose spec paths appear in the pulled group or
   increment.

Then add:

```
Design only the screens listed above. They extend an app that already exists
(increments 0–2: alerts inbox, Globe, plan/confirm, audit, connections). Match
the existing shell exactly. Every screen needs its empty, loading, error and
reduced-motion states from its product.md.
```

For the L0 discovery prototype, use `claude-design-L0.md` instead.
