// design-system-components, the two behaviours increment 1 pulls: 1
// (`all_components_exist`) and 5 (`stories_visual`).
//
// The four cross-cutting RULES are already covered by `components.test.tsx`
// (tokens only, focus ring, required icon labels, reduced motion) and this file
// deliberately does not repeat them. What is missing without these two tests is
// the INVENTORY: whether the set of components the rest of the product is told
// it can use actually exists, and whether each one survives being rendered in
// both themes.

import { describe, expect, it } from "vitest";
import { render } from "@testing-library/react";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { COMPONENTS, LIBRARY, STORIES, type LibraryName } from "./stories";

const UI = __dirname;
const SHELL = join(UI, "..", "shell");

/** Every `export interface <Name>Props { … }` block, by component name. */
function propsBlocks(): Map<string, string> {
  const out = new Map<string, string>();
  const files = [
    ...readdirSync(UI).map((f) => join(UI, f)),
    ...readdirSync(SHELL).map((f) => join(SHELL, f)),
  ].filter((f) => /\.tsx?$/.test(f) && !/\.test\./.test(f));

  for (const file of files) {
    const text = readFileSync(file, "utf8");
    // Non-greedy to the first closing brace at column 0, which is how every
    // interface in this codebase ends.
    const re = /export interface (\w+)Props(?:<[^>]*>)? \{([\s\S]*?)\n\}/g;
    for (let m = re.exec(text); m; m = re.exec(text)) {
      out.set(m[1]!, m[2]!);
    }
  }
  return out;
}

const BLOCKS = propsBlocks();

/**
 * The key props `design/component-library.md` names for each component. Two
 * entries diverge from the table on purpose, and both divergences are the point
 * of a spec rather than a shortcut:
 *
 *   - `TitleBar`: the table says `tabs`, `status`. The built component takes
 *     `tabsSlot`, `statusSlot`, because window-and-titlebar behaviour 6 makes
 *     them SLOTS filled by other specs, and increment 0 already ships that
 *     name. Renaming would break a passing contract for a cosmetic match.
 *   - `LocalBadge`: the table says `mode: local|cloud`. status-bar behaviour 3
 *     requires the badge to reflect reality, so it takes the facts
 *     (`cloudModels`, `remoteAgents`) and derives the mode. A `mode` prop is
 *     exactly the hole that lets a badge promise "nothing leaves this machine"
 *     while a cloud model is enabled.
 */
const TABLE_PROPS: Record<LibraryName, readonly string[]> = {
  TitleBar: ["tabsSlot", "statusSlot"],
  ProjectSwitcher: ["projects", "active"],
  StatusPill: ["state", "latencyMs"],
  LocalBadge: ["cloudModels", "remoteAgents"],
  RiskBadge: ["level"],
  LabelChip: ["label", "selectable"],
  Button: ["variant", "tone", "disabled"],
  IconButton: ["icon", "label"],
  Toggle: ["checked", "label"],
  Slider: ["min", "max", "step", "unit"],
  Segmented: ["options"],
  Tabs: ["views", "activeId"],
  CommandPalette: ["commands"],
  Panel: ["title", "actions"],
  DataTable: ["columns", "rows", "selectable"],
  KeyValueList: ["items"],
  EventRow: ["event"],
  AlertCard: ["alert"],
  PlanView: ["plan"],
  ConfirmDialog: ["title", "what", "reversible", "onConfirm"],
  TerminalBlock: ["block"],
  TerminalInput: ["placeholder"],
  RedactedValue: ["reason"],
  DiffView: ["changeSet"],
  CanvasNode: ["node"],
  CanvasEdge: ["active"],
  Modal: ["title", "onClose"],
  Toast: ["kind"],
  EmptyState: ["title"],
  ModelBadge: ["model", "locality"],
  ProgressSteps: ["steps"],
  AgentHealthStrip: ["state", "reason"],
  HopChain: ["route"],
  ProcessRollupRow: ["rollup"],
  DestinationRow: ["destination"],
  HistoryBadge: ["record"],
  OutboundBadge: ["kind"],
  ConsentPanel: ["items", "ackText", "onConfirm"],
  NotebookCell: ["cell"],
  CachedLabel: ["at"],
};

/** Does `<Name>Props` declare a prop called `prop`? */
function hasProp(name: string, prop: string): boolean {
  const block = BLOCKS.get(name);
  if (block === undefined) return false;
  // Match the declaration, not a mention in a doc comment: a prop line is
  // `name:` or `name?:` at the start of its own line.
  return new RegExp(`^\\s*${prop}\\??:`, "m").test(block);
}

describe("all_components_exist (behaviour 1)", () => {
  it("every component named in component-library.md is implemented", () => {
    const missing = LIBRARY.filter((n) => typeof COMPONENTS[n] !== "function");
    expect(missing).toEqual([]);
  });

  it("and nothing is implemented that the table does not name", () => {
    // Checked in both directions so the inventory stays the table's inventory.
    // Without this, a component could be added here and silently become
    // something other sections depend on without the library ever listing it.
    expect(Object.keys(COMPONENTS).sort()).toEqual([...LIBRARY].sort());
    expect(LIBRARY).toHaveLength(40);
    expect(new Set(LIBRARY).size).toBe(LIBRARY.length);
  });

  it("every component declares typed props for the keys the table names", () => {
    const gaps: string[] = [];
    for (const name of LIBRARY) {
      for (const prop of TABLE_PROPS[name]) {
        if (!hasProp(name, prop)) gaps.push(`${name}Props is missing "${prop}"`);
      }
    }
    expect(gaps).toEqual([]);
  });

  it("and the props check can fail, so a green result means something", () => {
    // Three ways this check has to be able to go wrong, because a props check
    // that cannot fail is the kind of test this project has been bitten by.
    expect(hasProp("Button", "children")).toBe(true);
    expect(hasProp("Button", "thisPropDoesNotExist")).toBe(false);
    expect(hasProp("NotAComponent", "title")).toBe(false);
    // A prop named only in a doc comment must NOT count: LocalBadge's comment
    // discusses the table's `mode` prop at length and does not declare it.
    expect(BLOCKS.get("LocalBadge")).toBeDefined();
    expect(hasProp("LocalBadge", "mode")).toBe(false);
    // And the block scraper must have found a real population, not two files.
    expect(BLOCKS.size).toBeGreaterThanOrEqual(40);
  });
});

describe("stories_visual (behaviour 5)", () => {
  // No Storybook and no Playwright in this project, so these are DOM renders
  // under each theme rather than screenshot compares. See the note at the top
  // of stories.tsx: this catches a component that throws or renders nothing in
  // one theme, and does not catch a changed pixel.
  const THEMES = ["dark", "light"] as const;

  it("every library component has at least one story", () => {
    const covered = new Set(STORIES.map((s) => s.component));
    const uncovered = LIBRARY.filter((n) => !covered.has(n));
    expect(uncovered).toEqual([]);
    expect(STORIES.length).toBeGreaterThanOrEqual(LIBRARY.length);
  });

  it("every story names a real component and a distinct state", () => {
    const seen = new Set<string>();
    for (const s of STORIES) {
      expect(LIBRARY, `${s.component} is not a library component`).toContain(s.component);
      const key = `${s.component}/${s.name}`;
      expect(seen.has(key), `two stories called ${key}`).toBe(false);
      seen.add(key);
    }
  });

  it("every story renders visible content in dark AND in light", () => {
    const root = document.documentElement;
    const previous = root.getAttribute("data-theme");
    const failures: string[] = [];
    try {
      for (const theme of THEMES) {
        root.setAttribute("data-theme", theme);
        for (const story of STORIES) {
          let text = "";
          let elements = 0;
          try {
            const { container, unmount } = render(<>{story.render()}</>);
            text = (container.textContent ?? "").trim();
            elements = container.querySelectorAll("*").length;
            unmount();
          } catch (e) {
            failures.push(`${story.component}/${story.name} [${theme}] threw: ${String(e)}`);
            continue;
          }
          // An empty render is the failure a screenshot would catch as a blank
          // frame. CanvasEdge is the one component whose whole output is an
          // <svg> with no text, so it is allowed to have none as long as it
          // produced elements.
          if (elements === 0) {
            failures.push(`${story.component}/${story.name} [${theme}] rendered nothing`);
          } else if (text === "" && story.component !== "CanvasEdge") {
            failures.push(`${story.component}/${story.name} [${theme}] has no visible text`);
          }
        }
      }
    } finally {
      if (previous === null) root.removeAttribute("data-theme");
      else root.setAttribute("data-theme", previous);
    }
    expect(failures).toEqual([]);
  });

  it("and the two themes are genuinely different, so rendering twice is not theatre", () => {
    // If tokens.css had no light overrides the loop above would be the same
    // render twice. This asserts the light theme actually redefines what the
    // stories render with.
    //
    // It used to look for `--ink`, `--ok` and `--hot` by name in the light
    // block. The redesign has TWO layers — a raw scale (`--gray-1…12`, the
    // brand, the semantic triplets) and the aliases the components use
    // (`--ink: var(--gray-12)`) — so the light theme restates the SCALE and
    // every alias follows. Asserting the alias names would now force the
    // light block to repeat itself for no gain, and would fail the moment
    // another alias was derived rather than restated.
    //
    // What has to be true either way: the light theme redefines the scale the
    // aliases are built from, and it genuinely changes the values.
    const css = readFileSync(join(UI, "tokens.css"), "utf8");
    const light = css.match(/:root\[data-theme="light"\]\s*\{([\s\S]*?)\n\}/);
    expect(light, "tokens.css must define a light theme").toBeTruthy();
    for (const token of ["--gray-1", "--gray-12", "--page", "--brand", "--error-text"]) {
      expect(light![1], `the light theme must redefine ${token}`).toContain(token);
    }

    // And the values differ. A light block that restated the dark ones would
    // satisfy every name check above and change nothing on screen.
    const dark = css.match(/:root\s*\{([\s\S]*?)\n\}/);
    const valueOf = (block: string, name: string) =>
      block.match(new RegExp(`${name}:\\s*([^;]+);`))?.[1]?.trim();
    for (const token of ["--gray-1", "--gray-12", "--page"]) {
      expect(valueOf(light![1], token), `${token} must differ between the themes`)
        .not.toBe(valueOf(dark![1], token));
    }
  });

  it("and no story's content is turned into markup by the component it exercises", () => {
    // Several stories feed components a hostile string (see SPIKY in
    // stories.tsx). A library component that ever reaches for innerHTML would
    // turn it into a real <img> with an onerror handler. P5: data is never
    // instructions, and that applies to every shell, not only the AI panel.
    const root = document.documentElement;
    for (const story of STORIES) {
      const { container, unmount } = render(<>{story.render()}</>);
      expect(container.querySelector("img"), `${story.component} built an <img>`).toBeNull();
      expect(container.querySelector("script"), `${story.component} built a <script>`).toBeNull();
      unmount();
    }
    expect(root).toBeTruthy();
  });
});
