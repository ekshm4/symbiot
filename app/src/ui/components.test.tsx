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

/**
 * `src/design/` is the design's own React app, moved in whole. It carries its
 * own design system (`styles/design-system/`) with its own tokens, so these
 * lints — which are about THIS directory's tokens.css — do not apply to it and
 * would otherwise fail on every literal in a file we did not write.
 */
const NOT_OURS = ["design"];

function walk(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (NOT_OURS.includes(name) && dir === SRC) continue;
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
    // Distinct values, not a count for its own sake: the bug this guards is
    // ONE value across the scale, which is wrong at one end whichever is
    // picked. Three or more distinct values means the scale genuinely varies.
    expect(new Set(tracking.values()).size, "one value for every size is the bug")
      .toBeGreaterThanOrEqual(3);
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

  it("there is one UI curve, and no ease-IN anywhere", () => {
    // The redesign replaced the two bezier "springs" with the design
    // system's single `--ease-out`. The rule that matters is the one it
    // states as an imperative: never ease-in for UI motion. An element that
    // accelerates away from the user reads as lag, which is the one thing
    // motion must never add.
    expect(tokensCss).toMatch(/--ease-out:\s*cubic-bezier\(0\.23, 1, 0\.32, 1\)/);
    expect(tokensCss).toMatch(/--ease:\s*cubic-bezier\(0\.23, 1, 0\.32, 1\)/);

    // No `ease-in` as a bare curve. `ease-in-out` is a different thing and is
    // allowed; the check is for a token whose curve accelerates from rest.
    const bare = tokensCss.match(/--ease[a-z-]*:\s*ease-in\s*;/g) ?? [];
    expect(bare, "no token may be a bare ease-in").toEqual([]);
    // A cubic-bezier whose first control point has x>0 and y=0 accelerates.
    // `--ease-settle-rev` is the deliberate exception: it is the EXIT curve,
    // mirrored from the entrance so a surface leaves the way it came.
    for (const m of tokensCss.matchAll(/--(ease[a-z-]*):\s*cubic-bezier\(([^)]+)\)/g)) {
      if (m[1] === "ease-settle-rev" || m[1] === "ease-in-out") continue;
      const y1 = Number(m[2].split(",")[1]);
      expect(y1, `--${m[1]} accelerates from rest, which reads as lag`)
        .toBeGreaterThan(0);
    }
  });
});

// The refinement pass. Each of these had a concrete failure behind it, not a
// preference: a white-on-white scrim in one theme, grey text with no
// guaranteed contrast, a layout that overflows at a larger text size.
describe("materials, vibrancy and dynamic type", () => {
  // The rule whose selector list is EXACTLY this selector. Matching
  // `.scrim {` anywhere also hits the shared theme-transition rule, whose
  // selector list merely contains `.scrim` — and that block has no
  // background, so the first version of this helper reported a missing token
  // that was right there.
  function block(selector: string): string {
    // Comments stripped first, or the selector capture picks up the comment
    // block sitting above the rule and matches nothing.
    const css = tokensCss.replace(/\/\*[\s\S]*?\*\//g, "");
    for (const m of css.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
      if (m[1].trim() === selector) return m[2];
    }
    return "";
  }

  it("the scrim dims in BOTH themes and is not the chrome material", () => {
    // The bug: the modal used `--srf-2`, the chrome material, as its scrim.
    // In light theme that is rgba(255,255,255,0.72) — a white veil with a
    // white dialog card on top. Two stacked light translucent surfaces, which
    // is exactly the case apple-design §12 rules out, and it was invisible in
    // dark mode where the same token happens to be near-black.
    const modal = readFileSync(join(SRC, "ui", "primitives.tsx"), "utf8");
    expect(modal, "the dialog backdrop must not reuse the chrome material")
      .not.toMatch(/background:\s*"var\(--srf-2\)"/);
    // Written as a conditional now that the scrim also has an exit state, so
    // the assertion is that the class is applied, not how it is spelled.
    expect(modal).toMatch(/className=\{[^}]*"scrim/);
    expect(block(".scrim")).toMatch(/background:\s*var\(--scrim\)/);

    // Both themes must define it, and both must be DARK — a scrim dims. The
    // check is on the channel values, because "it is a token" was the state
    // the bug was already in.
    const defs = [...tokensCss.matchAll(/--scrim:\s*rgba\((\d+),\s*(\d+),\s*(\d+),/g)];
    expect(defs.length, "dark and light must each define --scrim").toBe(2);
    for (const d of defs) {
      const [r, g, b] = [Number(d[1]), Number(d[2]), Number(d[3])];
      expect(Math.max(r, g, b), `--scrim rgb(${r},${g},${b}) is not a dim`).toBeLessThan(64);
    }
  });

  it("the dialog is opaque, so it is never a light layer on a light layer", () => {
    const modal = readFileSync(join(SRC, "ui", "primitives.tsx"), "utf8");
    // The card's own background is the OPAQUE surface token. `--srf` is a hex
    // colour in both themes; `--srf-2` is the translucent one.
    expect(modal).toMatch(/background:\s*"var\(--srf\)"/);
  });

  it("text on the chrome gets contrast and weight, not a flat grey", () => {
    // A translucent bar has no fixed backdrop — whatever scrolls under it is
    // the background — so `--mut` at 52% alpha has no guaranteed contrast
    // against anything. Weight and tracking survive a changing backdrop.
    const vibrant = block(".vibrant");
    expect(vibrant).toMatch(/color:\s*var\(--ink-chrome\)/);
    expect(vibrant).toMatch(/font-weight:\s*5\d\d/);
    expect(vibrant).toMatch(/letter-spacing:\s*0\.0\d+em/);

    for (const file of ["shell/TitleBar.tsx", "features/status-bar/StatusBar.tsx"]) {
      const text = readFileSync(join(SRC, file), "utf8");
      expect(text, `${file} sits on the material, so its text must be vibrant`)
        .toMatch(/className="[^"]*\bvibrant(-mut)?\b/);
      expect(text, `${file} must not put flat --mut on the translucent layer`)
        .not.toMatch(/color:\s*"var\(--mut\)"/);
    }
    // `--mut-chrome` is defined and is not simply `--mut`. The redesign's
    // greys are opaque steps rather than alphas, so "more opaque" is no
    // longer the measurable property — being a DIFFERENT, higher-contrast
    // step is.
    const chrome = tokensCss.match(/--mut-chrome:\s*([^;]+);/)?.[1]?.trim();
    const mut = tokensCss.match(/--mut:\s*([^;]+);/)?.[1]?.trim();
    expect(chrome, "--mut-chrome must be defined").toBeTruthy();
    expect(chrome).not.toBe(mut);
  });

  it("a glass surface materializes — blur, scale and opacity together", () => {
    const kf = tokensCss.match(/@keyframes ckMaterialize\s*\{[\s\S]*?\n\}/)?.[0] ?? "";
    expect(kf, "no ckMaterialize keyframes").toBeTruthy();
    expect(kf).toMatch(/filter:\s*blur\(/);
    expect(kf).toMatch(/transform:\s*scale\(/);
    expect(kf).toMatch(/opacity:\s*0/);

    // The static rule must NOT set opacity or transform. tokens.css kills
    // animation outright under reduced motion, so a `.materialize` that was
    // statically transparent would HIDE the dialog from the user who asked
    // for calm instead of simply not animating it. globe.css keeps the same
    // rule for the same reason.
    const mat = block(".materialize");
    expect(mat).not.toMatch(/opacity:/);
    expect(mat).not.toMatch(/transform:/);
    expect(mat).toMatch(/animation:\s*ckMaterialize/);
    // The design's single out-curve. A dialog did not arrive on a flick, so
    // it must not overshoot.
    expect(mat).toMatch(/--ease-out/);
    expect(mat, "filter is not a free property — hint it").toMatch(/will-change:/);
  });

  it("spacing and type are in rem, so a larger text size scales the layout", () => {
    // Dynamic Type (§15). With px spacing, a user at 125% text gets bigger
    // glyphs in the same 38px bar and the tabs overflow it. The radii stay in
    // px deliberately: a corner radius is a shape, not a measure of text.
    const root = tokensCss.match(/:root\s*\{[\s\S]*?\n\}/)?.[0] ?? "";
    for (const name of ["--sp-1", "--sp-4", "--sp-6", "--titlebar-h", "--statusbar-h",
                        "--hit-min", "--assistant-w"]) {
      const v = root.match(new RegExp(`${name}:\\s*([^;]+);`))?.[1]?.trim();
      expect(v, `${name} must be in rem, got ${v}`).toMatch(/rem$/);
    }
    for (const name of ["--r-sm", "--r-md", "--r-lg"]) {
      expect(root.match(new RegExp(`${name}:\\s*([^;]+);`))?.[1]?.trim())
        .toMatch(/px$/);
    }
    // The type scale too — a px font-size ignores the user's setting outright.
    const sizes = [...tokensCss.matchAll(/\.t-[a-z0-9-]+\s*\{?\s*font:\s*\d+\s+([^/]+)\//g)];
    expect(sizes.length, "the type scale must be found at all").toBeGreaterThan(5);
    for (const m of sizes) {
      expect(m[1].trim(), "a px font-size ignores the user's text size").toMatch(/rem$/);
    }
  });
});

// §7 spatial consistency. "If something disappears one way, we expect it to
// emerge from where it came" — the half this codebase was missing was the
// disappearing.
describe("a surface leaves the way it came", () => {
  it("the exit mirrors the entrance, on the mirrored curve", () => {
    const inKf = tokensCss.match(/@keyframes ckMaterialize\s*\{[\s\S]*?\n\}/)?.[0] ?? "";
    const outKf = tokensCss.match(/@keyframes ckDematerialize\s*\{[\s\S]*?\n\}/)?.[0] ?? "";
    expect(outKf, "no exit keyframes: the dialog just ceased to exist").toBeTruthy();

    // Same three properties, same values, opposite ends. An exit that fades
    // but does not unscale is not the same path travelled backwards.
    for (const v of ["scale(var(--scale-modal))", "blur(4px)", "opacity: 0"]) {
      expect(inKf, `entrance must use ${v}`).toContain(v);
      expect(outKf, `exit must mirror ${v}`).toContain(v);
    }
    const out = tokensCss.match(/\.dematerialize\s*\{[^}]*\}/)?.[0] ?? "";
    expect(out, "the return path uses the mirrored curve").toMatch(/--ease-settle-rev/);
    expect(tokensCss).toMatch(/--ease-settle-rev:\s*cubic-bezier/);
  });

  it("the exit timer and the stylesheet are the same number", () => {
    // One value in two languages. A timer shorter than the animation cuts the
    // exit off mid-flight — a flicker that reads as a render bug and cannot
    // be diagnosed from either file alone.
    const css = Number(tokensCss.match(/--dur-exit:\s*(\d+)ms/)?.[1]);
    const ts = Number(
      readFileSync(join(SRC, "ui", "motion.ts"), "utf8")
        .match(/EXIT_MS\s*=\s*(\d+)/)?.[1],
    );
    expect(css, "--dur-exit must be declared").toBeGreaterThan(0);
    expect(ts).toBe(css);
  });

  it("with motion off the surface closes at once instead of never", () => {
    // The trap this exists for: an `animationend` listener. tokens.css kills
    // animation outright under reduced motion, and an animation that never
    // runs never ends — the dialog would stay on screen forever for exactly
    // the users least able to work around it.
    const src = readFileSync(join(SRC, "ui", "motion.ts"), "utf8");
    // The comment in motion.ts names `animationend` to explain why it is not
    // used, so the check is for a LISTENER, not for the word.
    expect(src, "do not wait on an event that reduced motion prevents")
      .not.toMatch(/addEventListener\(\s*["']animationend|onAnimationEnd/);
    expect(src).toMatch(/data-motion/);
    expect(src).toMatch(/prefers-reduced-motion/);
  });

  it("the theme swap is eased, not an abrupt brightness jump", () => {
    // Flipping data-theme changes every token in one frame: the window went
    // from #0c0b0e to #f2ede4 instantly. Custom properties cannot be
    // transitioned, so the transition has to sit on the properties that read
    // them — and on the structural surfaces only, since a blanket rule would
    // lag every hover and every verdict colour too.
    const themed = tokensCss.match(/:root,[\s\S]*?\{[^}]*\}/)?.[0] ?? "";
    expect(themed).toMatch(/transition:[\s\S]*background-color var\(--dur-theme\)/);
    expect(themed).toMatch(/\bbody\b/);
    expect(tokensCss).toMatch(/--dur-theme:\s*\d+ms/);
    // Not a blanket `* { transition: ... }`.
    expect(tokensCss).not.toMatch(/^\*\s*\{[^}]*transition:/m);
  });

  it("the modal is the deepest surface, because it is the biggest", () => {
    // §12: bigger surfaces read as thicker. The modal is opaque, so it cannot
    // get there with a stronger blur the way glass would — depth is all it
    // has, and it is the only surface that takes --shadow-lg.
    expect(tokensCss.match(/--shadow-lg:/g)?.length, "both themes define it").toBe(2);
    const modal = readFileSync(join(SRC, "ui", "primitives.tsx"), "utf8");
    expect(modal).toMatch(/boxShadow:\s*"var\(--shadow-lg\)"/);
  });
});
