// Design-system components — `01-frontend/01-ui-shell/design-system-components`,
// behaviours 2, 3, 4 and 6 (the subset increment 0's screens use).
//
// Behaviour 2: no colour, size or font here is a literal; everything is a token
//   from tokens.css. The only values written inline are layout numbers the
//   tokens do not cover, and those reference a token where one exists.
// Behaviour 3: every interactive component is a real <button>/<a>/<input>, so
//   it is Tab-reachable, and tokens.css gives it the 2 px --hot focus ring.
// Behaviour 4: an icon-only control CANNOT be constructed without an accessible
//   label — it is a required prop, enforced by the type, not by review.
// Behaviour 6: the pulsing dot stops via tokens.css, which covers both the
//   ui.motion setting and the OS reduce-motion preference.

import type { CSSProperties, ReactNode } from "react";

export type Tone = "ok" | "hot" | "warn" | "info" | "neutral";

const TONE_FG: Record<Tone, string> = {
  ok: "var(--ok)", hot: "var(--hot)", warn: "var(--warn)",
  info: "var(--info)", neutral: "var(--mut)",
};
const TONE_BG: Record<Tone, string> = {
  ok: "var(--ok-bg)", hot: "var(--hot-bg)", warn: "var(--warn-bg)",
  info: "var(--info-bg)", neutral: "var(--neutral-bg)",
};

// ---------------------------------------------------------------- Pill
export interface PillProps {
  tone: Tone;
  children: ReactNode;
  /** A live indicator pulses (--anim-pulse); stops per behaviour 6. */
  pulsing?: boolean;
  onClick?: () => void;
  /** Required when there is no readable text, e.g. a dot-only pill. */
  label?: string;
  title?: string;
}

export function Pill({ tone, children, pulsing, onClick, label, title }: PillProps) {
  const style: CSSProperties = {
    display: "inline-flex",
    alignItems: "center",
    gap: "var(--sp-2)",
    padding: "0 var(--sp-3)",
    minHeight: "var(--hit-min)",
    borderRadius: "var(--r-pill)",
    background: TONE_BG[tone],
    color: TONE_FG[tone],
    border: "1px solid var(--ln)",
    cursor: onClick ? "pointer" : "default",
  };
  const dot = (
    <span
      aria-hidden="true"
      style={{
        width: 8, height: 8, borderRadius: "var(--r-round)",
        background: TONE_FG[tone],
        animation: pulsing ? "ckPulse 1.1s infinite" : undefined,
      }}
    />
  );
  if (onClick) {
    return (
      <button type="button" className="t-label" style={style} onClick={onClick}
              aria-label={label} title={title}>
        {dot}
        {children}
      </button>
    );
  }
  return (
    <span className="t-label" style={style} aria-label={label} title={title}>
      {dot}
      {children}
    </span>
  );
}

// ---------------------------------------------------------------- Button
export interface ButtonProps {
  children: ReactNode;
  onClick?: () => void;
  tone?: Tone;
  variant?: "filled" | "ghost";
  disabled?: boolean;
  type?: "button" | "submit";
}

export function Button({
  children, onClick, tone = "ok", variant = "ghost", disabled, type = "button",
}: ButtonProps) {
  const filled = variant === "filled";
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={disabled}
      // `press`: the scale-down lands on pointer-down, not on click.
      className="t-label press"
      style={{
        minHeight: "var(--hit-min)",
        padding: "0 var(--sp-4)",
        borderRadius: "var(--r-md)",
        border: `1px solid ${filled ? "transparent" : "var(--ln)"}`,
        background: filled ? TONE_FG[tone] : "transparent",
        color: filled ? "var(--on-accent)" : TONE_FG[tone],
        cursor: disabled ? "not-allowed" : "pointer",
        opacity: disabled ? 0.5 : 1,
      }}
    >
      {children}
    </button>
  );
}

// ---------------------------------------------------------------- IconButton
/**
 * Behaviour 4: "Every icon-only control requires an accessible label
 * (TypeScript-enforced prop)." `label` is required and non-optional, so an
 * icon-only control without one does not compile.
 */
export interface IconButtonProps {
  label: string;
  icon: ReactNode;
  onClick?: () => void;
  tone?: Tone;
}

export function IconButton({ label, icon, onClick, tone = "neutral" }: IconButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      // `press`: the scale-down lands on pointer-down, not on click.
      className="press"
      style={{
        width: "var(--hit-min)",
        height: "var(--hit-min)",
        display: "grid",
        placeItems: "center",
        borderRadius: "var(--r-md)",
        border: "1px solid transparent",
        background: "transparent",
        color: TONE_FG[tone],
        cursor: "pointer",
      }}
    >
      <span aria-hidden="true">{icon}</span>
    </button>
  );
}

// ---------------------------------------------------------------- Chip
export interface ChipProps {
  children: ReactNode;
  selected?: boolean;
  onToggle?: () => void;
}

export function Chip({ children, selected, onToggle }: ChipProps) {
  return (
    <button
      type="button"
      onClick={onToggle}
      aria-pressed={selected ?? false}
      // `press`: the scale-down lands on pointer-down, not on click.
      className="t-label press"
      style={{
        minHeight: "var(--hit-min)",
        padding: "0 var(--sp-3)",
        borderRadius: "var(--r-sm)",
        border: `1px solid ${selected ? "var(--ok)" : "var(--ln)"}`,
        background: selected ? "var(--ok-bg)" : "transparent",
        color: selected ? "var(--ok)" : "var(--mut)",
        cursor: "pointer",
      }}
    >
      {children}
    </button>
  );
}

// ---------------------------------------------------------------- EmptyState
export interface EmptyStateProps {
  title: string;
  children?: ReactNode;
}

export function EmptyState({ title, children }: EmptyStateProps) {
  return (
    <div
      role="status"
      style={{
        display: "grid", gap: "var(--sp-3)", placeItems: "center",
        padding: "var(--sp-6)", color: "var(--mut)", textAlign: "center",
      }}
    >
      <div className="t-h3" style={{ color: "var(--ink)" }}>{title}</div>
      {children}
    </div>
  );
}
