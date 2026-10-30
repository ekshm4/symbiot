// The navigation rail.
//
// What matters here is that it is DRIVEN BY THE REGISTRY: a feature that
// registers a view appears without this file knowing it exists. The rest is
// the things a nav gets wrong — a count rendered as "0", a collapsed rail
// that drops its labels from the accessibility tree too, an active item
// marked only by a background colour.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Sidebar, groupBySection } from "./Sidebar";
import type { ViewDef } from "./views";

function view(id: string, title: string, section?: string, order = 0): ViewDef {
  return { id, title, area: "main", order, section, render: () => null };
}

const VIEWS = [
  view("home", "Home", "Overview"),
  view("globe", "Globe", "See", 10),
  view("services", "Services tree", "See", 20),
  view("alerts", "Alerts", "Act", 50),
];

describe("groupBySection", () => {
  it("keeps the registry's order inside a group and first-seen order across", () => {
    const groups = groupBySection(VIEWS);
    expect(groups.map((g) => g.section)).toEqual(["Overview", "See", "Act"]);
    expect(groups[1].views.map((v) => v.id)).toEqual(["globe", "services"]);
  });

  it("puts an unsectioned view last rather than hiding it", () => {
    // A view that forgot its section should be visibly mis-filed. Hidden, the
    // screen is simply unreachable, which is the failure its own tests cannot
    // see — and putting it first would push the named groups down for the
    // sake of a mistake.
    const groups = groupBySection([view("orphan", "Orphan"), ...VIEWS]);
    expect(groups[groups.length - 1].section).toBeNull();
    expect(groups[groups.length - 1].views[0].id).toBe("orphan");
    expect(groups.map((g) => g.section).slice(0, 3)).toEqual(["Overview", "See", "Act"]);
  });
});

describe("Sidebar", () => {
  it("renders every registered view under its heading", () => {
    render(<Sidebar views={VIEWS} activeId="home" onSelect={vi.fn()} />);
    for (const v of VIEWS) {
      expect(screen.getByTestId(`nav-${v.id}`).textContent).toContain(v.title);
    }
    for (const s of ["Overview", "See", "Act"]) {
      expect(screen.getByText(s)).toBeInTheDocument();
    }
  });

  it("marks the active view as the current page, not as a pressed toggle", () => {
    // `aria-current="page"` is what a screen reader announces as "current".
    // `aria-pressed` would describe it as a switch the user turns on and off,
    // which is not what navigating is.
    render(<Sidebar views={VIEWS} activeId="globe" onSelect={vi.fn()} />);
    expect(screen.getByTestId("nav-globe")).toHaveAttribute("aria-current", "page");
    expect(screen.getByTestId("nav-home")).not.toHaveAttribute("aria-current");
    expect(screen.getByTestId("nav-globe")).not.toHaveAttribute("aria-pressed");
  });

  it("selects by id", async () => {
    const onSelect = vi.fn();
    render(<Sidebar views={VIEWS} activeId="home" onSelect={onSelect} />);
    await userEvent.click(screen.getByTestId("nav-services"));
    expect(onSelect).toHaveBeenCalledWith("services");
  });

  it("badges a count and renders NOTHING for zero", () => {
    // A "0" chip is a thing that looks like it needs attention and does not.
    render(
      <Sidebar views={VIEWS} activeId="home" onSelect={vi.fn()}
               badges={{ alerts: 4, globe: 0 }} />,
    );
    expect(screen.getByTestId("nav-alerts").textContent).toContain("4");
    expect(screen.getByTestId("nav-globe").textContent).not.toContain("0");
  });

  it("collapsed, the labels leave the SCREEN but not the accessibility tree", () => {
    // The rail narrows to icons. A sighted user has the icon; a screen-reader
    // user would have nothing at all if the label went with the text, so it
    // moves to `aria-label` — and `title` gives a pointer user the same name.
    render(<Sidebar views={VIEWS} activeId="home" onSelect={vi.fn()} collapsed />);
    const globe = screen.getByTestId("nav-globe");
    expect(globe.textContent).not.toContain("Globe");
    expect(globe).toHaveAttribute("aria-label", "Globe");
    expect(globe).toHaveAttribute("title", "Globe");
    // And it is still findable BY that name, which is what a user actually
    // does rather than reading an attribute.
    expect(screen.getByRole("button", { name: "Globe" })).toBe(globe);
  });

  it("collapsed, a count becomes a dot rather than a cut-off number", () => {
    // "1" where there are 12 is wrong, not terse.
    render(
      <Sidebar views={VIEWS} activeId="home" onSelect={vi.fn()} collapsed
               badges={{ alerts: 12 }} />,
    );
    expect(screen.getByTestId("nav-alerts").textContent).not.toContain("12");
    expect(screen.getByTestId("nav-alerts").textContent).not.toContain("1");
  });

  it("the collapse control says what the next press does", async () => {
    const onToggle = vi.fn();
    const { rerender } = render(
      <Sidebar views={VIEWS} activeId="home" onSelect={vi.fn()}
               onToggleCollapse={onToggle} />,
    );
    const btn = screen.getByTestId("collapse-sidebar");
    expect(btn).toHaveAttribute("aria-label", "Collapse sidebar");
    expect(btn).toHaveAttribute("aria-expanded", "true");
    await userEvent.click(btn);
    expect(onToggle).toHaveBeenCalled();

    rerender(
      <Sidebar views={VIEWS} activeId="home" onSelect={vi.fn()} collapsed
               onToggleCollapse={onToggle} />,
    );
    expect(screen.getByTestId("collapse-sidebar"))
      .toHaveAttribute("aria-label", "Expand sidebar");
    expect(screen.getByTestId("collapse-sidebar"))
      .toHaveAttribute("aria-expanded", "false");
  });

  it("an empty registry renders a rail, not a crash", () => {
    render(<Sidebar views={[]} activeId="" onSelect={vi.fn()} />);
    expect(screen.getByTestId("sidebar")).toBeInTheDocument();
  });
});
