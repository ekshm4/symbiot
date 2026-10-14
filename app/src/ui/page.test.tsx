// The page kit every screen is built from.
//
// These are about the parts a shared component gets wrong once and then gets
// wrong on nine screens: a tablist that is really nine buttons, a filter
// whose only label is a placeholder, an empty state that cannot tell "nothing
// here" from "nothing matches".

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  EmptyRows, FilterChips, FilterInput, Notice, PageHeader, PageTabs, StatRow,
  StatusChip,
} from "./page";

describe("PageHeader", () => {
  it("renders the title, the description and the aside", () => {
    render(
      <PageHeader
        title="Audit log"
        description="Every action, append-only."
        chip={<StatusChip tone="ok">hash chain verified</StatusChip>}
        aside={<button type="button">Filter</button>}
      />,
    );
    expect(screen.getByRole("heading", { name: /Audit log/ })).toBeInTheDocument();
    expect(screen.getByText("Every action, append-only.")).toBeInTheDocument();
    expect(screen.getByText("hash chain verified")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Filter" })).toBeInTheDocument();
  });

  it("the status chip carries a WORD, not only a colour", () => {
    // A state told only by hue is a state some readers never receive.
    render(<StatusChip tone="hot">chain broken at a7</StatusChip>);
    expect(screen.getByText("chain broken at a7")).toBeInTheDocument();
  });
});

describe("PageTabs", () => {
  const TABS = [
    { id: "all", label: "All", count: 8 },
    { id: "conf", label: "Confirmations", count: 2 },
    { id: "ai", label: "AI calls", count: 0 },
  ];

  it("is a real tablist, so a screen reader can say which of how many", () => {
    render(<PageTabs tabs={TABS} activeId="all" onSelect={vi.fn()} />);
    expect(screen.getByRole("tablist")).toBeInTheDocument();
    expect(screen.getAllByRole("tab")).toHaveLength(3);
    expect(screen.getByRole("tab", { selected: true }).textContent).toContain("All");
  });

  it("shows a count of ZERO, unlike the sidebar's badge", () => {
    // On a filter row "AI calls 0" is the answer to a question the user
    // asked. Hiding it reads as the filter being missing rather than empty.
    render(<PageTabs tabs={TABS} activeId="all" onSelect={vi.fn()} />);
    expect(screen.getByTestId("tab-ai").textContent).toContain("0");
  });

  it("only the active tab is in the tab order", () => {
    // The tablist pattern: arrow keys reach the rest. Otherwise a row of nine
    // filters costs nine Tab presses to get past.
    render(<PageTabs tabs={TABS} activeId="conf" onSelect={vi.fn()} />);
    expect(screen.getByTestId("tab-conf")).toHaveAttribute("tabindex", "0");
    expect(screen.getByTestId("tab-all")).toHaveAttribute("tabindex", "-1");
  });

  it("arrow keys move, and wrap", async () => {
    const onSelect = vi.fn();
    render(<PageTabs tabs={TABS} activeId="ai" onSelect={onSelect} />);
    screen.getByTestId("tab-ai").focus();
    await userEvent.keyboard("{ArrowRight}");
    expect(onSelect).toHaveBeenCalledWith("all");
    await userEvent.keyboard("{ArrowLeft}");
    expect(onSelect).toHaveBeenCalledWith("conf");
  });

  it("selects on click", async () => {
    const onSelect = vi.fn();
    render(<PageTabs tabs={TABS} activeId="all" onSelect={onSelect} />);
    await userEvent.click(screen.getByTestId("tab-conf"));
    expect(onSelect).toHaveBeenCalledWith("conf");
  });
});

describe("FilterChips", () => {
  const CHIPS = [{ id: "you", label: "You" }, { id: "rules", label: "Rules" }];

  it("are toggles, and say whether they are pressed", async () => {
    // `aria-pressed`, not a link: they change what the table shows and
    // navigate nowhere.
    const onToggle = vi.fn();
    render(
      <FilterChips label="Actor" chips={CHIPS} active={new Set(["you"])}
                   onToggle={onToggle} />,
    );
    expect(screen.getByTestId("chip-you")).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("chip-rules")).toHaveAttribute("aria-pressed", "false");
    await userEvent.click(screen.getByTestId("chip-rules"));
    expect(onToggle).toHaveBeenCalledWith("rules");
  });
});

describe("FilterInput", () => {
  it("has a real name, not just a placeholder", async () => {
    // A placeholder disappears the moment someone types and may never be
    // announced at all.
    const onChange = vi.fn();
    render(<FilterInput value="" onChange={onChange} label="Filter audit rows" />);
    const input = screen.getByRole("searchbox", { name: "Filter audit rows" });
    await userEvent.type(input, "x");
    expect(onChange).toHaveBeenCalledWith("x");
  });
});

describe("EmptyRows", () => {
  it("tells the two empties apart", () => {
    // "Nothing here" and "nothing matches your filter" call for different
    // actions and look identical otherwise.
    const { rerender } = render(<EmptyRows filtered={false} what="entries" />);
    expect(screen.getByTestId("empty-rows").textContent).toBe("No entries yet.");
    rerender(<EmptyRows filtered what="entries" />);
    expect(screen.getByTestId("empty-rows").textContent).toBe(
      "No entries match the filter.",
    );
  });
});

describe("StatRow", () => {
  it("pairs each number with its word", () => {
    render(<StatRow stats={[{ value: 11, label: "processes" }, { value: 1, label: "watch" }]} />);
    expect(screen.getByText("11")).toBeInTheDocument();
    expect(screen.getByText("processes")).toBeInTheDocument();
  });
});

describe("Notice", () => {
  it("is a note, with its action beside it", () => {
    render(
      <Notice action={<button type="button">Open settings</button>}>
        TLS interception is off.
      </Notice>,
    );
    expect(screen.getByRole("note")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Open settings" })).toBeInTheDocument();
  });
});
