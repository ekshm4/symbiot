# Claude Design — v2 fixes after review

**Serves:** design: the fixes found when v2 was reviewed (2026-10-02)
**Inputs:** the v2 file in the Symbiot Desktop Claude Design project
**Outputs:** v2 fixed in place, plus a change list
**Gate:** Ek reviews; then a new copy goes to `15-design/versions/`

```
Edit the existing "v2" design only. Do not create a new file, page, version or
duplicate. Fix only the items below; change nothing else.

1. ONE COLOR PER ACTION. Rule: the problem is pink, the fix is teal.
   - Use pink (#F5256F) only for alarm states: Act now chips and card tints,
     Flagged, failing checks, destructive steps, and Cancel / destructive-confirm
     buttons.
   - Every fix or primary action is a teal fill (#17A398) with dark text (#0C0B0E):
     Block it (Home cards AND Globe panel), Cut mic access, Review plan, Run next
     step, Apply fix, Approve.
   - In light theme, primary fills are teal #0B7A71 with white text.
2. BRAND PRESENCE.
   - Add a small teal logo mark before the SYMBIOT wordmark.
   - Give the active sidebar item a 3px teal left bar and a teal icon.
   - Make selected tabs and segmented controls use a teal underline or fill
     instead of grey.
3. BLUE FOR FYI. Use blue #4C8DFF (light theme #1D4ED8) for FYI severity chips,
   info notices and informational chart series. Keep teal for OK, connected and
   local-only.
4. PROTOTYPE LABEL. Move "Prototype · demo data" into the status bar, at its right
   end, so it never overlaps content.
5. LAYOUT.
   - Top programs rows: don't truncate the "pid · destinations" line.
   - Globe: make the map fill the center column.
   - Home: make sure the Top programs and Destinations cards fit fully above the
     fold at 1440×900, or reduce the Activity chart height.

When done, list each change by screen and confirm that nothing else was changed.
```
