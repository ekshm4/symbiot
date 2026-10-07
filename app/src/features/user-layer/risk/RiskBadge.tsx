// risk-levels behaviours 1 and 3 — the badge used everywhere a risk is shown.
//
// `component-library.md` lists `RiskBadge` as a design-system component owned
// by 01-ui-shell. `app/src/ui/components.tsx` does not carry it yet and this
// section may not add to that file, so the badge is composed here from the
// `Pill` primitive and the tokens the guide assigns to each level (D-031).
// When ui-shell ships the real one, delete this and import it.

import { Pill, type Tone } from "../../../ui/components";
import type { RiskLabel } from "../types";

/** `plain-language-guide.md` "Risk labels (D-031)": FYI info, WATCH warn, ACT NOW hot. */
const TONE: Record<RiskLabel, Tone> = {
  FYI: "info",
  WATCH: "warn",
  "ACT NOW": "hot",
};

export interface RiskBadgeProps {
  level: RiskLabel;
}

/**
 * Behaviour 3: "color is never the only signal: each badge has its text
 * label." The label is the Pill's own text content, not a `title` or an
 * `aria-label`, so it is readable by someone who cannot tell amber from pink
 * AND by someone reading a screenshot.
 */
export function RiskBadge({ level }: RiskBadgeProps) {
  return (
    <span data-testid="risk-badge" data-level={level}>
      <Pill tone={TONE[level]}>{level}</Pill>
    </span>
  );
}
