// window-and-titlebar (1-4, 6), navigation-and-tabs (1, 6).

import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { TitleBar, ResizeBorders } from "./TitleBar";
import { createFakeWindowApi, restoreWindowState, clampSize, WINDOW_DEFAULTS } from "./windowApi";
import { createViewRegistry } from "./views";
import { Tabs, ViewHost } from "./Tabs";

describe("window geometry (behaviour 1)", () => {
  it("defaults to 1280x800 when nothing is saved", () => {
    expect(restoreWindowState(null).size).toEqual({ width: 1280, height: 800 });
  });

  it("restores the last saved size and position", () => {
    const r = restoreWindowState({ size: { width: 1400, height: 900 }, position: { x: 10, y: 20 } });
    expect(r.size).toEqual({ width: 1400, height: 900 });
    expect(r.position).toEqual({ x: 10, y: 20 });
  });

  it("clamps a saved size below the minimum rather than honouring it", () => {
    // Restoring a window too small to use is worse than ignoring what was saved.
    expect(clampSize({ width: 400, height: 300 })).toEqual({
      width: WINDOW_DEFAULTS.minWidth, height: WINDOW_DEFAULTS.minHeight,
    });
  });
});

describe("title bar (behaviours 2, 3, 6)", () => {
  it("is a drag region and 38 px tall, and double-click toggles maximize", async () => {
    const api = createFakeWindowApi();
    render(<TitleBar api={api} closeToTray={false} />);
    const bar = screen.getByTestId("titlebar");
    expect(bar).toHaveAttribute("data-tauri-drag-region");
    expect(bar).toHaveStyle({ height: "var(--titlebar-h)" });
    await userEvent.dblClick(bar);
    expect(api.calls).toContain("toggleMaximize");
  });

  it("gives every window button an accessible label (behaviour 3)", async () => {
    const api = createFakeWindowApi();
    render(<TitleBar api={api} closeToTray={false} />);
    await userEvent.click(screen.getByRole("button", { name: "Minimize" }));
    await userEvent.click(screen.getByRole("button", { name: "Maximize or restore" }));
    expect(api.calls).toEqual(["minimize", "toggleMaximize"]);
  });

  it("shows the wordmark and fills the slots (behaviour 6)", () => {
    const api = createFakeWindowApi();
    render(
      <TitleBar api={api} closeToTray={false}
                projectSlot={<span>PROJ</span>}
                tabsSlot={<span>TABS</span>}
                statusSlot={<span>STAT</span>} />,
    );
    expect(screen.getByText("SYMBIOT")).toBeInTheDocument();
    for (const t of ["PROJ", "TABS", "STAT"]) {
      expect(screen.getByText(t)).toBeInTheDocument();
    }
  });
});

describe("close to tray or quit (behaviour 5)", () => {
  it("hides to the tray when ui.close_to_tray is true", async () => {
    const api = createFakeWindowApi();
    render(<TitleBar api={api} closeToTray />);
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(api.calls).toEqual(["hide-to-tray"]);
  });

  it("quits when it is false", async () => {
    const api = createFakeWindowApi();
    render(<TitleBar api={api} closeToTray={false} />);
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(api.calls).toEqual(["quit"]);
  });
});

describe("resize borders (behaviour 4)", () => {
  it("offers all eight edges and corners, and starts native resizing", () => {
    const api = createFakeWindowApi();
    render(<ResizeBorders api={api} />);
    for (const edge of ["North","South","East","West",
                        "NorthEast","NorthWest","SouthEast","SouthWest"]) {
      const el = screen.getByTestId(`resize-${edge}`);
      expect(el).toBeInTheDocument();
      el.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    }
    expect(api.calls).toHaveLength(8);
    expect(api.calls).toContain("resize:SouthEast");
  });
});

describe("tabs and views (navigation behaviours 1, 6)", () => {
  const reg = () => {
    const r = createViewRegistry();
    r.register({ id: "stream", title: "STREAM", area: "main", order: 2,
                 render: () => <p>stream view</p> });
    r.register({ id: "overview", title: "OVERVIEW", area: "main", order: 1,
                 render: () => <p>overview view</p> });
    r.register({ id: "ai", title: "AI", area: "main", order: 3,
                 requires: ["model"], render: () => <p>ai view</p> });
    return r;
  };

  it("sorts main tabs by order and hides views whose requirements are unmet", () => {
    const views = reg().visible("main", new Set());
    expect(views.map((v) => v.id)).toEqual(["overview", "stream"]);
  });

  it("shows a gated view once its capability is present", () => {
    const views = reg().visible("main", new Set(["model"]));
    expect(views.map((v) => v.id)).toEqual(["overview", "stream", "ai"]);
  });

  it("marks the active tab and reports selections", async () => {
    const onSelect = vi.fn();
    render(<Tabs views={reg().visible("main", new Set())} activeId="stream" onSelect={onSelect} />);
    expect(screen.getByRole("tab", { name: "STREAM" })).toHaveAttribute("aria-selected", "true");
    await userEvent.click(screen.getByRole("tab", { name: "OVERVIEW" }));
    expect(onSelect).toHaveBeenCalledWith("overview");
  });

  it("renders the active view", () => {
    render(<ViewHost registry={reg()} activeId="stream" onSelect={() => {}} />);
    expect(screen.getByText("stream view")).toBeInTheDocument();
  });

  it("shows an empty state with a way back for an unknown id, never a crash", async () => {
    const onSelect = vi.fn();
    render(<ViewHost registry={reg()} activeId="does-not-exist" onSelect={onSelect} fallbackId="overview" />);
    expect(screen.getByRole("status")).toBeInTheDocument();
    expect(screen.getByText(/no view called "does-not-exist"/)).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: /Go to OVERVIEW/ }));
    expect(onSelect).toHaveBeenCalledWith("overview");
  });

  it("refuses to register the same view id twice", () => {
    const r = reg();
    expect(() => r.register({ id: "stream", title: "X", area: "main", order: 9,
                              render: () => null })).toThrow(/already registered/);
  });
});
