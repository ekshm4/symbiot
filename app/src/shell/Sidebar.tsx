// The navigation rail — the redesign's left sidebar.
//
// It is DRIVEN BY THE REGISTRY, not by a list written here: `ViewDef` already
// carries `section` (the group heading) and `order`, which is what the tab bar
// used before. So a feature that registers a view appears in the sidebar
// without this file knowing it exists, and the one place a view's position is
// decided stays the view's own definition.
//
// Sections are rendered in the order the registry yields them, with their
// headings in the design's small uppercase label. A view with no section is
// grouped last under no heading rather than being hidden, because a view that
// forgot its section should be visibly mis-filed instead of invisible.

import type { ViewDef } from "./views";
import { Icon } from "../ui/icons";

export interface SidebarProps {
  views: readonly ViewDef[];
  activeId: string;
  onSelect: (id: string) => void;
  /** Per view id. Absent or 0 renders no badge — never a "0" chip. */
  badges?: Readonly<Record<string, number>>;
  collapsed?: boolean;
  onToggleCollapse?: () => void;
  /**
   * Open Settings. Its own control at the foot rather than a nav entry,
   * because the design keeps it out of the seven groups — and because a
   * settings screen in the middle of the "See" list is a settings screen
   * people stop finding.
   */
  onOpenSettings?: () => void;
  /** True while Settings is the screen on display. */
  settingsActive?: boolean;
}

/** Views grouped by `section`, in registry order, sections in first-seen order. */
export function groupBySection(
  views: readonly ViewDef[],
): { section: string | null; views: ViewDef[] }[] {
  const out: { section: string | null; views: ViewDef[] }[] = [];
  for (const v of views) {
    const key = v.section ?? null;
    const found = out.find((g) => g.section === key);
    if (found) found.views.push(v);
    else out.push({ section: key, views: [v] });
  }
  // An unsectioned group sorts last: it is the odd one out, and putting it
  // first would push the named groups down for the sake of a mistake.
  return out.sort((a, b) =>
    a.section === null ? 1 : b.section === null ? -1 : 0,
  );
}

export function Sidebar({
  views, activeId, onSelect, badges = {}, collapsed = false, onToggleCollapse,
  onOpenSettings, settingsActive = false,
}: SidebarProps) {
  const groups = groupBySection(views);

  return (
    <nav
      className="sidebar"
      aria-label="Views"
      data-testid="sidebar"
      data-collapsed={collapsed ? "true" : "false"}
      style={{
        width: collapsed ? "var(--sidebar-w-collapsed)" : "var(--sidebar-w)",
        flex: "none",
        display: "flex",
        flexDirection: "column",
        background: "var(--bg)",
        borderRight: "1px solid var(--ln-soft)",
        overflowY: "auto",
        overflowX: "hidden",
        // The width animates; `width` is not a compositor property, but this
        // is one element moving on an explicit user action, not a list of
        // them moving on every render.
        transition: "width var(--dur-tabs) var(--ease-out)",
      }}
    >
      <div style={{ flex: 1, padding: "var(--sp-3) var(--sp-2)" }}>
        {groups.map((g) => (
          <div key={g.section ?? "_"} style={{ marginBottom: "var(--sp-4)" }}>
            {g.section && !collapsed ? (
              <h2
                className="t-label"
                style={{
                  margin: "0 0 var(--sp-2)",
                  padding: "0 var(--sp-2)",
                  color: "var(--dim)",
                }}
              >
                {g.section}
              </h2>
            ) : null}
            <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: 2 }}>
              {g.views.map((v) => (
                <li key={v.id}>
                  <SidebarItem
                    view={v}
                    active={v.id === activeId}
                    badge={badges[v.id]}
                    collapsed={collapsed}
                    onSelect={onSelect}
                  />
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>

      {onOpenSettings ? (
        <button
          type="button"
          className="t-body press"
          data-testid="open-settings"
          onClick={onOpenSettings}
          aria-label="Settings"
          aria-current={settingsActive ? "page" : undefined}
          style={{
            display: "flex",
            alignItems: "center",
            gap: "var(--sp-2)",
            width: "100%",
            minHeight: "var(--hit-min)",
            padding: "0 var(--sp-3)",
            border: "none",
            borderTop: "1px solid var(--ln-soft)",
            background: settingsActive ? "var(--brand-tint)" : "transparent",
            color: settingsActive ? "var(--ink)" : "var(--mut)",
            cursor: "pointer",
            textAlign: "left",
          }}
        >
          <span style={{ display: "flex" }}><Icon name="Settings" size={16} /></span>
          {collapsed ? null : <span>Settings</span>}
        </button>
      ) : null}

      {onToggleCollapse ? (
        <button
          type="button"
          className="t-body press"
          data-testid="collapse-sidebar"
          onClick={onToggleCollapse}
          // The label says what the NEXT press does, which is what a screen
          // reader user needs; the visible text says the same.
          aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
          aria-expanded={!collapsed}
          style={{
            display: "flex",
            alignItems: "center",
            gap: "var(--sp-2)",
            width: "100%",
            minHeight: "var(--hit-min)",
            padding: "0 var(--sp-3)",
            border: "none",
            borderTop: "1px solid var(--ln-soft)",
            background: "transparent",
            color: "var(--mut)",
            cursor: "pointer",
            textAlign: "left",
          }}
        >
          <span
            style={{
              display: "flex",
              transform: collapsed ? "rotate(180deg)" : "none",
              transition: "transform var(--dur-tabs) var(--ease-out)",
            }}
          >
            <Icon name="ArrowLeft" size={16} />
          </span>
          {collapsed ? null : <span>Collapse sidebar</span>}
        </button>
      ) : null}
    </nav>
  );
}

function SidebarItem({
  view, active, badge, collapsed, onSelect,
}: {
  view: ViewDef;
  active: boolean;
  badge?: number;
  collapsed: boolean;
  onSelect: (id: string) => void;
}) {

  return (
    <button
      type="button"
      className="t-body press"
      data-testid={`nav-${view.id}`}
      data-active={active ? "true" : "false"}
      // `aria-current="page"`, not `aria-pressed`: this is navigation, and the
      // item is not a toggle the user turns on and off.
      aria-current={active ? "page" : undefined}
      // Collapsed, the label is gone from the screen but not from the
      // accessibility tree — and `title` gives a pointer user the same name.
      aria-label={collapsed ? view.title : undefined}
      title={collapsed ? view.title : undefined}
      onClick={() => onSelect(view.id)}
      style={{
        position: "relative",
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-3)",
        width: "100%",
        minHeight: "var(--control-lg)",
        padding: collapsed ? "0" : "0 var(--sp-3)",
        justifyContent: collapsed ? "center" : "flex-start",
        border: "none",
        borderRadius: "var(--r-md)",
        background: active ? "var(--neutral-bg)" : "transparent",
        color: active ? "var(--ink)" : "var(--mut)",
        cursor: "pointer",
        textAlign: "left",
        fontWeight: active ? 500 : 400,
      }}
    >
      {/* The active marker is a bar at the leading edge, in the brand colour.
          It is a second signal beside the background, because the background
          alone is a contrast difference some people cannot see. */}
      {active ? (
        <span
          aria-hidden="true"
          style={{
            position: "absolute",
            left: 0,
            top: "50%",
            transform: "translateY(-50%)",
            width: 2,
            height: "1rem",
            borderRadius: "var(--r-pill)",
            background: "var(--brand)",
          }}
        />
      ) : null}
      <span style={{ color: active ? "var(--brand)" : "currentColor", display: "flex" }}>
        <Icon name={view.icon ?? "Cpu"} size={18} />
      </span>
      {collapsed ? null : <span style={{ flex: 1, minWidth: 0 }}>{view.title}</span>}
      {badge !== undefined && badge > 0 ? (
        <Badge count={badge} collapsed={collapsed} />
      ) : null}
    </button>
  );
}

/**
 * The count beside a view.
 *
 * Collapsed, it becomes a dot: the number would not fit, and a truncated
 * number is worse than none — "1" where there are 12 is wrong, not terse.
 */
function Badge({ count, collapsed }: { count: number; collapsed: boolean }) {
  if (collapsed) {
    return (
      <span
        aria-hidden="true"
        style={{
          position: "absolute",
          top: 6,
          right: 6,
          width: 6,
          height: 6,
          borderRadius: "var(--r-round)",
          background: "var(--hot)",
        }}
      />
    );
  }
  return (
    <span
      className="t-meta"
      style={{
        minWidth: "1.25rem",
        padding: "0 var(--sp-1)",
        borderRadius: "var(--r-pill)",
        background: "var(--hot-bg)",
        color: "var(--hot)",
        textAlign: "center",
        fontVariantNumeric: "tabular-nums",
      }}
    >
      {count}
    </span>
  );
}
