# Claude Design — palette D (teal brand, pink only for danger)

**Serves:** design: the color change applied to v2 (D-070)
**Inputs:** the v2 file in the Symbiot Desktop Claude Design project
**Outputs:** v2 recolored in place, plus a list of the changes
**Gate:** Ek reviews; token changes go to `00-foundation/design/design-tokens.md` after approval

Paste into the same Claude Design project. It edits the v2 file only.

```
Change the color palette of the existing "v2" design in this project. Edit the v2
file only.

STRICT SCOPE
- Do NOT create a new file, page, version, duplicate or variant. Edit v2 in place.
- Change COLORS ONLY. Do not change layout, spacing, sizes, fonts, components, copy,
  data, icons or interactions.
- Apply the change to every screen and state in v2, in both dark and light themes.

WHY
Today the pink #F5256F is both the brand color and the "ACT NOW" danger color, so
the whole app looks alarmed and real alarms don't stand out. From now on teal is
the brand and pink means danger only.

NEW ROLES (dark theme)
- Background #0C0B0E · panel #15141A · text #EDEAE3 (unchanged)
- BRAND / PRIMARY → teal #17A398: logo mark, primary buttons, active sidebar item,
  selected tabs, links, toggles, sliders, progress bars, focus ring (2px), the
  selected row and selected chart point.
- ACT NOW / critical / destructive → pink #F5256F ONLY: ACT NOW badges and cards,
  destructive steps and buttons, flagged arcs and dots on the Globe, the anomaly
  marks, failed checks, and the kill-switch banner. Nothing else may be pink.
- WATCH / caution / anything leaving the machine → amber #D98E2B.
- FYI / informational → blue #4C8DFF.
- OK / connected / local-only / success / passing → teal #17A398. The
  "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE" badge stays teal.
- Tints: the role color at 12–14% opacity.

LIGHT THEME
Background #F2EDE4 · panel #FFFFFF · text #17130E. Accents: teal #0B7A71, pink
#C8104F, amber #9A5B0B, blue #1D4ED8.

BUTTON TEXT
Dark theme: text on teal, pink and amber fills is #0C0B0E (dark), never white.
Light theme: text on teal, pink and blue fills is #FFFFFF.

CHARTS
Series colors, in order: teal, blue, amber, neutral grey. Pink only for flagged or
anomalous points. Every colored state keeps its text label.

CHECK BEFORE FINISHING
- Search v2 for any #F5256F or #FF6398 that isn't ACT NOW, critical, destructive
  or flagged, and switch it to teal.
- All text meets WCAG AA (4.5:1) in both themes.
- List every place you changed, grouped by screen. Confirm that no new file or
  version was created and nothing other than color changed.
```
