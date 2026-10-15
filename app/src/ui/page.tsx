// The page kit — the structure every screen in the redesign shares.
//
// Looking at the designs side by side, each screen is the same four things:
//
//   title + one-sentence description     [ a filter, a stat row, or a button ]
//   tabs, each with a count
//   filter chips under a label
//   a table
//
// Building that once is what makes the screens look like one product rather
// than six people's idea of a table. It also puts the accessibility in one
// place: the tabs are a real tablist, the chips are real toggle buttons, and
// the filter is a real labelled input.
//
// Nothing here fetches or decides. A screen passes what it has.

import type { ReactNode } from "react";
import { Icon } from "./icons";

// ---------------------------------------------------------------- header

export interface PageHeaderProps {
  title: string;
  /** One or two sentences. The design keeps it to about 80 characters. */
  description?: string;
  /** A verified/failed chip beside the title, e.g. "hash chain verified". */
  chip?: ReactNode;
  /** The filter, the stat row or the primary action. */
  aside?: ReactNode;
}

export function PageHeader({ title, description, chip, aside }: PageHeaderProps) {
  return (
    <header
      style={{
        display: "flex",
        alignItems: "flex-start",
        justifyContent: "space-between",
        gap: "var(--sp-5)",
        flexWrap: "wrap",
        marginBottom: "var(--sp-5)",
      }}
    >
      <div style={{ display: "grid", gap: "var(--sp-2)", minWidth: "min(100%, 18rem)" }}>
        <h1
          className="t-hero"
          style={{ margin: 0, display: "flex", alignItems: "center", gap: "var(--sp-3)" }}
        >
          {title}
          {chip}
        </h1>
        {description ? (
          <p
            className="t-body"
            style={{ margin: 0, color: "var(--mut)", maxWidth: "42ch" }}
          >
            {description}
          </p>
        ) : null}
      </div>
      {aside ? <div style={{ flex: "none" }}>{aside}</div> : null}
    </header>
  );
}

/** The small outlined chip beside a title: "hash chain verified ✓". */
export function StatusChip({
  tone = "ok", icon, children,
}: {
  tone?: "ok" | "warn" | "hot";
  icon?: ReactNode;
  children: ReactNode;
}) {
  const color =
    tone === "hot" ? "var(--hot)" : tone === "warn" ? "var(--warn)" : "var(--ok)";
  const bg =
    tone === "hot" ? "var(--hot-bg)" : tone === "warn" ? "var(--warn-bg)" : "var(--ok-bg)";
  return (
    <span
      className="t-meta"
      style={{
        display: "inline-flex",
        alignItems: "center",
        gap: "var(--sp-1)",
        padding: "2px var(--sp-2)",
        borderRadius: "var(--r-pill)",
        background: bg,
        color,
        // The chip carries a word as well as a colour. A state told only by
        // hue is a state some readers never receive.
        fontWeight: 500,
      }}
    >
      {icon}
      {children}
    </span>
  );
}

// ---------------------------------------------------------------- stat row

export interface StatRowProps {
  stats: readonly { value: ReactNode; label: string; tone?: "ok" | "warn" | "hot" }[];
}

/** The big-number trio the design puts beside a title. */
export function StatRow({ stats }: StatRowProps) {
  return (
    <dl
      style={{
        display: "flex",
        gap: "var(--sp-5)",
        margin: 0,
        alignItems: "flex-start",
      }}
    >
      {stats.map((s) => (
        <div key={s.label} style={{ display: "grid", gap: 2, justifyItems: "center" }}>
          <dd
            className="t-h2"
            style={{
              margin: 0,
              fontVariantNumeric: "tabular-nums",
              color:
                s.tone === "hot" ? "var(--hot)"
                  : s.tone === "warn" ? "var(--warn)"
                    : "var(--ink)",
            }}
          >
            {s.value}
          </dd>
          <dt className="t-meta" style={{ color: "var(--dim)" }}>{s.label}</dt>
        </div>
      ))}
    </dl>
  );
}

// ---------------------------------------------------------------- filter

export function FilterInput({
  value, onChange, placeholder = "Filter rows", label,
}: {
  value: string;
  onChange: (next: string) => void;
  placeholder?: string;
  /** The accessible name. Defaults to the placeholder. */
  label?: string;
}) {
  return (
    <label
      style={{
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-2)",
        width: "min(20rem, 50vw)",
        height: "var(--control-lg)",
        padding: "0 var(--sp-3)",
        border: "1px solid var(--ln)",
        borderRadius: "var(--r-md)",
        background: "var(--srf)",
        color: "var(--dim)",
      }}
    >
      <Icon name="Search" size={15} />
      {/* The visible placeholder is not a label: it disappears the moment
          someone types, and a screen reader may never announce it. */}
      <span style={{ position: "absolute", width: 1, height: 1, overflow: "hidden", clip: "rect(0 0 0 0)" }}>
        {label ?? placeholder}
      </span>
      <input
        type="search"
        className="t-body"
        value={value}
        placeholder={placeholder}
        onChange={(e) => onChange(e.target.value)}
        style={{
          flex: 1,
          minWidth: 0,
          border: "none",
          outline: "none",
          background: "transparent",
          color: "var(--ink)",
          fontSize: "0.8125rem",
        }}
      />
    </label>
  );
}

// ---------------------------------------------------------------- tabs

export interface PageTab {
  id: string;
  label: string;
  /** Rendered as a chip. `undefined` shows no chip; 0 shows "0". */
  count?: number;
}

/**
 * The underlined tab row.
 *
 * A real `tablist`, so arrow keys move between tabs and a screen reader
 * announces "tab 2 of 5" — which a row of buttons does not.
 *
 * A count of 0 IS rendered here, unlike the sidebar's badge: on a filter row
 * "Flagged 0" is the answer to a question the user asked, and hiding it would
 * read as the filter being missing rather than empty.
 */
export function PageTabs({
  tabs, activeId, onSelect, label = "Filter",
}: {
  tabs: readonly PageTab[];
  activeId: string;
  onSelect: (id: string) => void;
  label?: string;
}) {
  const idx = tabs.findIndex((t) => t.id === activeId);
  const move = (delta: number) => {
    if (tabs.length === 0) return;
    const next = (idx + delta + tabs.length) % tabs.length;
    onSelect(tabs[next].id);
  };

  return (
    <div
      role="tablist"
      aria-label={label}
      onKeyDown={(e) => {
        if (e.key === "ArrowRight") { e.preventDefault(); move(1); }
        if (e.key === "ArrowLeft") { e.preventDefault(); move(-1); }
      }}
      style={{
        display: "flex",
        gap: "var(--sp-4)",
        flexWrap: "wrap",
        borderBottom: "1px solid var(--ln-soft)",
        marginBottom: "var(--sp-4)",
      }}
    >
      {tabs.map((t) => {
        const active = t.id === activeId;
        return (
          <button
            key={t.id}
            type="button"
            role="tab"
            id={`tab-${t.id}`}
            aria-selected={active}
            // Only the active tab is in the tab order; the arrow keys reach
            // the rest. That is the tablist pattern, and it stops a row of
            // nine filters costing nine Tab presses to get past.
            tabIndex={active ? 0 : -1}
            data-testid={`tab-${t.id}`}
            onClick={() => onSelect(t.id)}
            className="t-body press"
            style={{
              display: "flex",
              alignItems: "center",
              gap: "var(--sp-2)",
              padding: "var(--sp-2) 2px",
              border: "none",
              borderBottom: `2px solid ${active ? "var(--brand)" : "transparent"}`,
              marginBottom: -1,
              background: "transparent",
              color: active ? "var(--ink)" : "var(--mut)",
              fontWeight: active ? 500 : 400,
              cursor: "pointer",
            }}
          >
            {t.label}
            {t.count !== undefined ? (
              <span
                className="t-meta"
                style={{
                  padding: "0 var(--sp-1)",
                  borderRadius: "var(--r-pill)",
                  background: active ? "var(--ok-bg)" : "var(--neutral-bg)",
                  color: active ? "var(--ok)" : "var(--dim)",
                  fontVariantNumeric: "tabular-nums",
                }}
              >
                {t.count}
              </span>
            ) : null}
          </button>
        );
      })}
    </div>
  );
}

// ---------------------------------------------------------------- chips

export interface FilterChip {
  id: string;
  label: string;
  icon?: ReactNode;
}

/**
 * A labelled row of toggles, e.g. "Verdict: Flagged · Watch · Redacted".
 *
 * Real toggle buttons with `aria-pressed`, not links: they change what the
 * table below shows and do not navigate anywhere.
 */
export function FilterChips({
  label, chips, active, onToggle,
}: {
  label: string;
  chips: readonly FilterChip[];
  active: ReadonlySet<string>;
  onToggle: (id: string) => void;
}) {
  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-2)",
        flexWrap: "wrap",
        marginBottom: "var(--sp-4)",
      }}
    >
      <span className="t-body" style={{ color: "var(--mut)" }}>{label}</span>
      {chips.map((c) => {
        const on = active.has(c.id);
        return (
          <button
            key={c.id}
            type="button"
            aria-pressed={on}
            data-testid={`chip-${c.id}`}
            onClick={() => onToggle(c.id)}
            className="t-body press"
            style={{
              display: "flex",
              alignItems: "center",
              gap: "var(--sp-2)",
              height: "var(--hit-min)",
              padding: "0 var(--sp-3)",
              border: `1px solid ${on ? "var(--brand)" : "var(--ln)"}`,
              borderRadius: "var(--r-pill)",
              background: on ? "var(--ok-bg)" : "transparent",
              color: on ? "var(--ok)" : "var(--mut)",
              cursor: "pointer",
            }}
          >
            {c.icon}
            {c.label}
          </button>
        );
      })}
    </div>
  );
}

// ---------------------------------------------------------------- page

/** The outer padding and max width every screen shares. */
export function Page({ children, testId }: { children: ReactNode; testId?: string }) {
  return (
    <section
      data-testid={testId}
      style={{ padding: "var(--sp-6)", maxWidth: "84rem" }}
    >
      {children}
    </section>
  );
}

/**
 * A banner: an explanation the user did not ask for but needs, with a way to
 * act on it. The design uses it for "TLS interception is off".
 */
export function Notice({
  tone = "info", children, action,
}: {
  tone?: "info" | "warn";
  children: ReactNode;
  action?: ReactNode;
}) {
  const color = tone === "warn" ? "var(--warn)" : "var(--info)";
  const bg = tone === "warn" ? "var(--warn-bg)" : "var(--info-bg)";
  const border = tone === "warn" ? "var(--warning-border)" : "var(--info-border)";
  return (
    <div
      role="note"
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        gap: "var(--sp-4)",
        padding: "var(--sp-3) var(--sp-4)",
        border: `1px solid ${border}`,
        borderRadius: "var(--r-lg)",
        background: bg,
        marginBottom: "var(--sp-4)",
        flexWrap: "wrap",
      }}
    >
      <p className="t-body" style={{ margin: 0, color, maxWidth: "60ch" }}>{children}</p>
      {action}
    </div>
  );
}

/**
 * The table's empty state.
 *
 * It says which of the two empties this is — nothing to show, or nothing
 * matching the filter — because they call for different actions and look
 * identical otherwise.
 */
export function EmptyRows({
  filtered, what,
}: {
  filtered: boolean;
  /** Plural noun, e.g. "events". */
  what: string;
}) {
  return (
    <p
      className="t-body"
      data-testid="empty-rows"
      style={{
        margin: 0,
        padding: "var(--sp-6)",
        textAlign: "center",
        color: "var(--dim)",
      }}
    >
      {filtered
        ? `No ${what} match the filter.`
        : `No ${what} yet.`}
    </p>
  );
}
