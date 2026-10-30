// The screen a nav entry shows before its screen exists.
//
// The design declares 17 views. Showing only the ones that are finished would
// make the rest undiscoverable — a user cannot ask for what they cannot see,
// and finding a whole section later, by accident, is worse than being told it
// is coming. So every entry in the design's `NAV` is in the sidebar, and the
// ones without a screen land here.
//
// It says three things, in this order: what the screen is for, that it is not
// built, and what the Agent would need before it could be. The third is the
// part that makes this honest rather than a shrug — a user reading "needs DNS
// capture, which needs the kernel probe" knows the gap is real and not a
// forgotten button.

import { Page, PageHeader } from "../ui/page";
import { Icon } from "../ui/icons";
import type { IconName } from "../ui/icons";

export interface NotBuiltProps {
  title: string;
  icon: IconName;
  /** One sentence: what this screen is for, in the design's own words. */
  purpose: string;
  /**
   * What is missing. `null` means the screen is simply not written yet and
   * the data is already there — which is a different and much smaller gap,
   * so it reads differently.
   */
  blockedOn?: string | null;
}

export function NotBuilt({ title, icon, purpose, blockedOn = null }: NotBuiltProps) {
  return (
    <Page testId={`not-built-${title.toLowerCase().replace(/\W+/g, "-")}`}>
      <PageHeader title={title} description={purpose} />
      <div
        style={{
          display: "flex",
          gap: "var(--sp-3)",
          alignItems: "flex-start",
          maxWidth: "48ch",
          padding: "var(--sp-4)",
          border: "1px solid var(--ln)",
          borderRadius: "var(--r-lg)",
          background: "var(--srf)",
        }}
      >
        <span style={{ color: "var(--dim)", flex: "none", marginTop: 2 }}>
          <Icon name={icon} size={18} />
        </span>
        <div style={{ display: "grid", gap: "var(--sp-2)" }}>
          <strong className="t-body" style={{ color: "var(--ink)", fontWeight: 600 }}>
            This screen is not built yet.
          </strong>
          <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
            {blockedOn
              ? `It is waiting on ${blockedOn}`
              : "The Agent already serves what it needs; the screen itself is "
                + "not written. Nothing is missing on the machine."}
          </p>
        </div>
      </div>
    </Page>
  );
}
