// The navigation, exactly as the design declares it.
//
// `design/prototype.js` line 106 is one `NAV` constant: seven groups, each a
// list of `[id, label, lucideIcon]`. This is that, transcribed — the ids, the
// labels and the icons are the design's, not a paraphrase.
//
// It exists as DATA rather than as a list of `register` calls because the
// shell needs to draw the whole nav before every screen is built: a group
// that is missing from the sidebar is a screen the user cannot discover, and
// discovering it later as a surprise is worse than seeing it marked as not
// built. `App.tsx` registers a real view where one exists and a "not built
// yet" view where one does not, so the nav always matches the design and
// nothing in it is a dead link.

import type { IconName } from "../ui/icons";

export interface NavItem {
  id: string;
  title: string;
  icon: IconName;
}

export interface NavGroup {
  label: string;
  items: readonly NavItem[];
}

/** The design's `NAV`, in its own order. */
export const NAV: readonly NavGroup[] = [
  {
    label: "Overview",
    items: [{ id: "home", title: "Home", icon: "House" }],
  },
  {
    label: "See",
    items: [
      { id: "globe", title: "Globe", icon: "Globe" },
      { id: "services", title: "Services tree", icon: "ListTree" },
      { id: "core", title: "Core", icon: "Cpu" },
      { id: "river", title: "River", icon: "Waves" },
      { id: "stream", title: "Event stream", icon: "Activity" },
    ],
  },
  {
    label: "Act",
    items: [
      { id: "plans", title: "Plans", icon: "ListChecks" },
      { id: "rules", title: "Rules", icon: "ShieldCheck" },
      { id: "audit", title: "Audit log", icon: "ScrollText" },
    ],
  },
  {
    label: "Traffic",
    items: [
      { id: "inspect", title: "Deep inspection", icon: "Radar" },
      { id: "privacy", title: "Privacy policies", icon: "Lock" },
    ],
  },
  {
    label: "Protect",
    items: [{ id: "modules", title: "Modules", icon: "Blocks" }],
  },
  {
    label: "Learn",
    items: [
      { id: "review", title: "Review & label", icon: "Tags" },
      { id: "training", title: "Training", icon: "GraduationCap" },
    ],
  },
  {
    label: "Build",
    items: [
      { id: "terminal", title: "Terminal", icon: "SquareTerminal" },
      { id: "diff", title: "Diff & checkpoints", icon: "GitCompare" },
      { id: "canvas", title: "Canvas", icon: "Workflow" },
    ],
  },
];

/** Every id the design names, for the shell to check its registry against. */
export const NAV_IDS: readonly string[] = NAV.flatMap((g) => g.items.map((i) => i.id));

/** The group a view belongs to, or null for one the design does not list. */
export function sectionOf(id: string): string | null {
  return NAV.find((g) => g.items.some((i) => i.id === id))?.label ?? null;
}

/** Where a view sits in the design's own order. Views it does not name sort last. */
export function orderOf(id: string): number {
  const i = NAV_IDS.indexOf(id);
  return i === -1 ? 999 : i;
}

export function navItem(id: string): NavItem | undefined {
  for (const g of NAV) {
    const found = g.items.find((i) => i.id === id);
    if (found) return found;
  }
  return undefined;
}
