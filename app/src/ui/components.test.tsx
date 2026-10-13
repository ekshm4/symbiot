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
import { Button, Chip, IconButton, Pill } from "./components";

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

// The apple-design pass. Each of these is a rule that is only decidable by
// reading the stylesheet — a rendered component in jsdom has no computed
// backdrop-filter and no `:active` state, so asserting on a render here would
// pass whatever the CSS said.
describe("fluid-interface rules", () => {
  it("tracking is size-specific, not one value for the whole scale", () => {
    // The failure this guards: a single `letter-spacing` on the scale. It is
    // wrong at one end whichever value is picked — loose headings or illegible
    // small caps. Large sizes must tighten, the 11 px uppercase label must not.
    const tracking = new Map<string, string>();
    for (const m of tokensCss.matchAll(
      /\.(t-[a-z0-9-]+)\s*\{[^}]*letter-spacing:\s*(-?[\d.]+)em/g,
    )) {
      tracking.set(m[1], m[2]);
    }

    expect(Number(tracking.get("t-hero")), "32 px hero must track negative")
      .toBeLessThan(0);
    expect(Number(tracking.get("t-h2")), "20 px heading must track negative")
      .toBeLessThan(0);
    expect(Number(tracking.get("t-label")), "11 px uppercase must track positive")
      .toBeGreaterThan(0);
    // The hero is the biggest, so it must be the tightest of the headings.
    expect(Number(tracking.get("t-hero"))).toBeLessThan(Number(tracking.get("t-h2")));
    expect(new Set(tracking.values()).size, "one value for every size is the bug")
      .toBeGreaterThan(3);
    // `em`, not `px`: tracking has to scale with the user's text size, or a
    // larger setting leaves every heading loose.
    expect(tokensCss).not.toMatch(/\.t-[a-z0-9-]+\s*\{[^}]*letter-spacing:\s*[\d.]+px/);
  });

  it("the chrome is a translucent material and both bars are made of it", () => {
    const chrome = tokensCss.match(/\.chrome\s*\{[^}]*\}/)?.[0] ?? "";
    expect(chrome, "tokens.css must define a .chrome material").toBeTruthy();
    expect(chrome).toMatch(/backdrop-filter:\s*blur\(/);
    // WebKitGTK is the webview this App ships in on Linux, so the prefixed
    // property is load-bearing, not legacy padding.
    expect(chrome).toMatch(/-webkit-backdrop-filter:\s*blur\(/);

    for (const file of ["shell/TitleBar.tsx", "features/status-bar/StatusBar.tsx"]) {
      const text = readFileSync(join(SRC, file), "utf8");
      expect(text, `${file} must use the material, not an opaque strip`)
        .toMatch(/className="chrome chrome-(top|bottom)"/);
      expect(text, `${file} must not set its own background inline — a media
        query cannot reach an inline style, so the reduced-transparency and
        high-contrast fallbacks below would never apply to it`)
        .not.toMatch(/background:\s*"var\(--srf\)"/);
    }
  });

  it("interactive controls give feedback on the press, not on the release", () => {
    // `:active` fires on pointer-down. A `:hover`-only or click-only
    // acknowledgement is the latency this rule exists to kill.
    expect(tokensCss).toMatch(/\.press:active[^{]*\{[^}]*transform:\s*scale\(/);
    const components = readFileSync(join(SRC, "ui", "components.tsx"), "utf8");
    const pressed = components.match(/className="[^"]*\bpress\b/g) ?? [];
    expect(pressed.length, "Button, IconButton and Chip all take a press")
      .toBeGreaterThanOrEqual(3);
  });

  it("the stylesheet answers reduced transparency and high contrast too", () => {
    // These are independent of reduced motion: a user who cannot read text
    // over a blur has not asked for stillness, and the existing
    // prefers-reduced-motion switch does nothing for them.
    const transparency = tokensCss.match(
      /@media\s*\(prefers-reduced-transparency:\s*reduce\)\s*\{[\s\S]*?\n\}/,
    )?.[0];
    expect(transparency, "no answer for prefers-reduced-transparency").toBeTruthy();
    expect(transparency).toMatch(/backdrop-filter:\s*none/);
    expect(transparency).toMatch(/-webkit-backdrop-filter:\s*none/);

    const contrast = tokensCss.match(
      /@media\s*\(prefers-contrast:\s*more\)\s*\{[\s\S]*?\n\}/,
    )?.[0];
    expect(contrast, "no answer for prefers-contrast").toBeTruthy();
    expect(contrast).toMatch(/backdrop-filter:\s*none/);
    // Near-solid is not enough on its own at high contrast: the boundary has
    // to be a real border, because the inner light edge disappears.
    expect(contrast).toMatch(/border-(bottom|top):\s*1px solid var\(--ink\)/);
  });

  it("the spring tokens say out loud that they are not springs", () => {
    // A cubic-bezier cannot be interrupted and re-targeted from its current
    // velocity. Naming these `--ease-*` and writing down the limit is what
    // stops a future gesture surface from reaching for them.
    expect(tokensCss).toMatch(/--ease-settle:\s*cubic-bezier/);
    expect(tokensCss).toMatch(/--ease-momentum:\s*cubic-bezier/);
    expect(tokensCss, "the limit must be recorded beside the tokens")
      .toMatch(/APPROXIMATIONS/);
  });
});
