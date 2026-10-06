// Design system contract — `01-frontend/01-ui-shell/design-system-components`,
// the four behaviours increment 0 pulls.
//
// These are cross-cutting RULES rather than a component inventory (the
// inventory, all_components_exist, belongs to increment 1). A rule like "no
// component uses a literal colour" cannot be checked by looking at one
// component, so two of these read the source and the stylesheet — the only
// place the rule is actually decidable.

import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { Button, Chip, EmptyState, IconButton, Pill } from "./components";

const SRC = join(__dirname, "..");
const TOKENS = join(SRC, "ui", "tokens.css");

function walk(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p, out);
    else out.push(p);
  }
  return out;
}

const ALL = walk(SRC);
const tokensCss = readFileSync(TOKENS, "utf8");

describe("tokens_only_lint (behaviour 2)", () => {
  // A literal colour anywhere but tokens.css breaks theming silently: the
  // component simply keeps one theme's colour when the other is active.
  const COLOUR = /#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\(/g;

  it("no file outside tokens.css contains a literal colour", () => {
    const offenders: string[] = [];
    for (const file of ALL) {
      if (file === TOKENS) continue;
      if (!/\.(tsx?|css)$/.test(file)) continue;
      if (/\.test\.|\.vitest\./.test(file)) continue;
      const text = readFileSync(file, "utf8");
      for (const m of text.match(COLOUR) ?? []) {
        offenders.push(`${file.slice(SRC.length + 1)}: ${m}`);
      }
    }
    expect(offenders).toEqual([]);
  });

  it("and tokens.css is where the literals actually live, so the rule has teeth", () => {
    // Guards the lint above against passing because there are no colours at all.
    expect(tokensCss.match(/#[0-9a-fA-F]{3,8}\b/g)?.length ?? 0).toBeGreaterThan(10);
  });
});

describe("focus_visible (behaviour 3)", () => {
  it("every interactive component renders a natively focusable element", () => {
    const { unmount } = render(
      <>
        <Button onClick={() => {}}>Act</Button>
        <Chip onToggle={() => {}}>Filter</Chip>
        <IconButton label="Close the panel" icon={<svg />} onClick={() => {}} />
        <Pill tone="ok" onClick={() => {}}>Capturing</Pill>
      </>,
    );
    const buttons = screen.getAllByRole("button");
    expect(buttons).toHaveLength(4);
    // A div with onClick would render and look identical while being
    // unreachable by Tab, which is the failure this guards.
    for (const b of buttons) expect(b.tagName).toBe("BUTTON");
    unmount();
  });

  it("the stylesheet gives focus-visible a ring on every interactive element", () => {
    const rule = tokensCss.match(/:where\(([^)]*)\):focus-visible\s*\{([^}]*)\}/);
    expect(rule, "tokens.css must carry a :focus-visible rule").toBeTruthy();
    const [, selectors, body] = rule!;
    for (const el of ["button", "a", "input", "select", "textarea"]) {
      expect(selectors).toContain(el);
    }
    expect(body).toMatch(/outline/);
  });

  it("nothing removes the outline without replacing it", () => {
    // `outline: none` is the usual way focus is lost, and it is invisible to
    // anyone using a mouse.
    for (const file of ALL.filter((f) => /\.(tsx?|css)$/.test(f))) {
      if (/\.test\.|\.vitest\./.test(file)) continue;
      const text = readFileSync(file, "utf8");
      const bad = text.match(/outline\s*:\s*(none|0)\b/g) ?? [];
      expect(bad, `${file} removes the focus outline`).toEqual([]);
    }
  });
});

describe("icon_labels_required (behaviour 4)", () => {
  it("an icon-only control exposes its label to assistive technology", () => {
    const { unmount } = render(
      <IconButton label="Close the panel" icon={<svg data-testid="i" />} />,
    );
    expect(screen.getByRole("button", { name: "Close the panel" })).toBeTruthy();
    // The icon itself must be hidden, or the name is read twice.
    expect(screen.getByTestId("i").parentElement?.getAttribute("aria-hidden")).toBe("true");
    unmount();
  });

  it("the label is a REQUIRED prop, so an unlabelled one cannot be written", () => {
    // Behaviour 4 says TypeScript-enforced. A runtime check would let the
    // mistake reach review; this asserts the type itself refuses it, and
    // `tsc --noEmit` is what fails if the prop is ever made optional.
    // @ts-expect-error label is required
    const bad = <IconButton icon={<svg />} />;
    expect(bad).toBeTruthy();
  });
});

describe("reduced_motion (behaviour 6)", () => {
  it("a live indicator animates only when asked to", () => {
    const { container, unmount } = render(
      <Pill tone="ok" pulsing>Live</Pill>,
    );
    const dot = container.querySelector("[aria-hidden='true']") as HTMLElement;
    expect(dot.style.animation).toContain("ckPulse");
    unmount();

    const still = render(<Pill tone="ok">Idle</Pill>);
    const quiet = still.container.querySelector("[aria-hidden='true']") as HTMLElement;
    expect(quiet.style.animation).toBe("");
    still.unmount();
  });

  it("the stylesheet stops animation for the OS preference AND the setting", () => {
    // Two switches, because the OS preference is not the only way a user asks
    // for stillness — the App has its own ui.motion setting.
    expect(tokensCss).toMatch(/@media\s*\(prefers-reduced-motion:\s*reduce\)/);
    expect(tokensCss).toMatch(/\[data-motion="off"\]/);
    const stops = tokensCss.match(/animation(-duration)?\s*:\s*(none|0)/g) ?? [];
    expect(stops.length, "both switches must actually stop animation").toBeGreaterThanOrEqual(2);
  });
});
