// navigation-and-tabs, the three behaviours increment 1 pulls: 2
// (`keyboard_switching`), 4 (`jump_menu`) and 5 (`navigator_history`).
//
// Behaviours 1 and 6 are already covered by `shell.test.tsx` and nothing here
// changes them.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createViewRegistry, type ViewDef } from "./views";
import { Tabs } from "./Tabs";
import { JumpMenu } from "./JumpMenu";
import { createNavigator } from "./Navigator";
import { nextTabIndex, useNavigatorShortcuts, useTabShortcuts } from "./shortcuts";

const view = (id: string, order: number, extra: Partial<ViewDef> = {}): ViewDef => ({
  id, title: id.toUpperCase(), area: "main", order, render: () => <p>{id} view</p>,
  ...extra,
});

// ---------------------------------------------------------------------------
describe("keyboard_switching (behaviour 2)", () => {
  /** The shell as far as the shortcuts are concerned: a tab strip plus a hook. */
  function Host({ ids, onSelect, enabled = true }: {
    ids: string[]; onSelect: (id: string) => void; enabled?: boolean;
  }) {
    const views = ids.map((id, i) => view(id, i + 1));
    const [activeId, setActiveId] = [ids[0]!, onSelect];
    useTabShortcuts({ ids, activeId, onSelect: setActiveId, enabled });
    return <Tabs views={views} activeId={activeId} onSelect={onSelect} />;
  }

  it("Ctrl+1 to Ctrl+9 switch to the Nth tab", async () => {
    const onSelect = vi.fn();
    render(<Host ids={["pipeline", "globe", "traffic"]} onSelect={onSelect} />);
    await userEvent.keyboard("{Control>}2{/Control}");
    expect(onSelect).toHaveBeenCalledWith("globe");
    await userEvent.keyboard("{Control>}3{/Control}");
    expect(onSelect).toHaveBeenLastCalledWith("traffic");
  });

  it("does nothing for a number past the last tab", async () => {
    // Clamping to the last tab would move the user somewhere they did not ask
    // for, which is worse than ignoring the key.
    const onSelect = vi.fn();
    render(<Host ids={["pipeline", "globe", "traffic"]} onSelect={onSelect} />);
    await userEvent.keyboard("{Control>}5{/Control}");
    await userEvent.keyboard("{Control>}9{/Control}");
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("needs Ctrl: a bare number types instead of navigating", async () => {
    const onSelect = vi.fn();
    render(<Host ids={["pipeline", "globe"]} onSelect={onSelect} />);
    await userEvent.keyboard("2");
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("Ctrl+Tab and Ctrl+Shift+Tab cycle, wrapping at both ends", async () => {
    const onSelect = vi.fn();
    render(<Host ids={["pipeline", "globe", "traffic"]} onSelect={onSelect} />);
    await userEvent.keyboard("{Control>}{Tab}{/Control}");
    expect(onSelect).toHaveBeenLastCalledWith("globe");
    // From the FIRST tab, Ctrl+Shift+Tab wraps round to the last one.
    await userEvent.keyboard("{Control>}{Shift>}{Tab}{/Shift}{/Control}");
    expect(onSelect).toHaveBeenLastCalledWith("traffic");
  });

  it("stays quiet while something else owns the keyboard", async () => {
    // A modal or the command palette sets enabled: false. Without this, Ctrl+1
    // would navigate away underneath an open dialog.
    const onSelect = vi.fn();
    render(<Host ids={["pipeline", "globe"]} onSelect={onSelect} enabled={false} />);
    await userEvent.keyboard("{Control>}2{/Control}");
    await userEvent.keyboard("{Control>}{Tab}{/Control}");
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("the cycling arithmetic wraps and copes with no tabs at all", () => {
    expect(nextTabIndex(2, 3, 1)).toBe(0);
    expect(nextTabIndex(0, 3, -1)).toBe(2);
    expect(nextTabIndex(0, 0, 1)).toBe(-1);
  });
});

// ---------------------------------------------------------------------------
describe("jump_menu (behaviour 4)", () => {
  const registry = () => {
    const r = createViewRegistry();
    r.registerAll([
      view("globe", 1, { section: "Network" }),
      view("traffic", 2, { section: "Network" }),
      view("ai-settings", 3, { area: "settings" }),
      view("ai-activity", 4, { requires: ["model"] }),
    ]);
    r.registerSection({ id: "globe-moscow", title: "Moscow", viewId: "globe",
                        params: { city: "Moscow" } });
    r.registerSection({ id: "orphan", title: "Nowhere", viewId: "not-registered" });
    r.registerSection({ id: "gated", title: "AI activity log", viewId: "ai-activity" });
    return r;
  };

  it("lists nothing until it is opened", () => {
    render(<JumpMenu registry={registry()} capabilities={new Set()} onJump={vi.fn()} />);
    expect(screen.queryByRole("menu")).toBeNull();
    expect(screen.queryByRole("menuitem", { name: "GLOBE" })).toBeNull();
  });

  it("lists views from every area, not just the tab strip", async () => {
    render(<JumpMenu registry={registry()} capabilities={new Set()} onJump={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    for (const name of ["GLOBE", "TRAFFIC", "AI-SETTINGS"]) {
      expect(screen.getByRole("menuitem", { name })).toBeInTheDocument();
    }
  });

  it("lists palette-searchable sections alongside the views", async () => {
    render(<JumpMenu registry={registry()} capabilities={new Set()} onJump={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    expect(screen.getByRole("menuitem", { name: "Moscow" })).toBeInTheDocument();
    // A section whose view was never registered is a dead end, so it is not
    // offered at all.
    expect(screen.queryByRole("menuitem", { name: "Nowhere" })).toBeNull();
  });

  it("hides a gated view and its sections until the capability is there", async () => {
    const r = registry();
    const { unmount } = render(
      <JumpMenu registry={r} capabilities={new Set()} onJump={vi.fn()} />,
    );
    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    expect(screen.queryByRole("menuitem", { name: "AI-ACTIVITY" })).toBeNull();
    expect(screen.queryByRole("menuitem", { name: "AI activity log" })).toBeNull();
    unmount();

    render(<JumpMenu registry={r} capabilities={new Set(["model"])} onJump={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    expect(screen.getByRole("menuitem", { name: "AI-ACTIVITY" })).toBeInTheDocument();
    expect(screen.getByRole("menuitem", { name: "AI activity log" })).toBeInTheDocument();
  });

  it("jumps to a view, and to a section with its params", async () => {
    const onJump = vi.fn();
    render(<JumpMenu registry={registry()} capabilities={new Set()} onJump={onJump} />);

    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    await userEvent.click(screen.getByRole("menuitem", { name: "TRAFFIC" }));
    expect(onJump).toHaveBeenCalledWith("traffic", undefined);
    // Choosing closes the menu; leaving it open hides the screen you asked for.
    expect(screen.queryByRole("menu")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    await userEvent.click(screen.getByRole("menuitem", { name: "Moscow" }));
    expect(onJump).toHaveBeenLastCalledWith("globe", { city: "Moscow" });
  });

  it("shows a view registered after the menu was first opened", async () => {
    // Modules can be enabled while the App runs, so the menu reads the
    // registry on each open rather than caching it at mount.
    const r = registry();
    render(<JumpMenu registry={r} capabilities={new Set()} onJump={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    expect(screen.queryByRole("menuitem", { name: "RIVER" })).toBeNull();
    await userEvent.keyboard("{Escape}");

    r.register(view("river", 5));
    await userEvent.click(screen.getByRole("button", { name: "JUMP TO SECTION" }));
    expect(screen.getByRole("menuitem", { name: "RIVER" })).toBeInTheDocument();
  });

  it("closes on Escape and says so when there is nothing to list", async () => {
    render(<JumpMenu registry={createViewRegistry()} capabilities={new Set()}
                     onJump={vi.fn()} />);
    const button = screen.getByRole("button", { name: "JUMP TO SECTION" });
    await userEvent.click(button);
    expect(screen.getByText(/No views are registered yet/)).toBeInTheDocument();
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(button).toHaveFocus();
  });
});

// ---------------------------------------------------------------------------
describe("navigator_history (behaviour 5)", () => {
  it("go records history and reports where it is", () => {
    const nav = createNavigator({ initial: { viewId: "home" } });
    expect(nav.current()).toEqual({ viewId: "home" });
    expect(nav.canBack()).toBe(false);

    nav.go("globe", { ip: "185.220.101.4" });
    expect(nav.current()).toEqual({ viewId: "globe", params: { ip: "185.220.101.4" } });
    expect(nav.entries().map((e) => e.viewId)).toEqual(["home", "globe"]);
    expect(nav.canBack()).toBe(true);
    expect(nav.canForward()).toBe(false);
  });

  it("back and forward walk the history, params and all", () => {
    const nav = createNavigator({ initial: { viewId: "home" } });
    nav.go("globe", { ip: "1.1.1.1" });
    nav.go("traffic");

    nav.back();
    expect(nav.current()).toEqual({ viewId: "globe", params: { ip: "1.1.1.1" } });
    nav.back();
    expect(nav.current().viewId).toBe("home");
    nav.forward();
    expect(nav.current().viewId).toBe("globe");
  });

  it("back at the start and forward at the end do nothing, rather than throwing", () => {
    const nav = createNavigator({ initial: { viewId: "home" } });
    expect(() => nav.back()).not.toThrow();
    expect(nav.current().viewId).toBe("home");
    expect(() => nav.forward()).not.toThrow();
    expect(nav.current().viewId).toBe("home");
    expect(nav.entries()).toHaveLength(1);
  });

  it("navigating after going back drops the forward entries", () => {
    // A browser does this, and keeping them would offer a forward that jumps
    // to a screen the user never came from — which reads as a bug.
    const nav = createNavigator({ initial: { viewId: "home" } });
    nav.go("globe");
    nav.go("traffic");
    nav.back();
    expect(nav.canForward()).toBe(true);

    nav.go("services");
    expect(nav.canForward()).toBe(false);
    expect(nav.entries().map((e) => e.viewId)).toEqual(["home", "globe", "services"]);
  });

  it("tells subscribers where it went, and stops when they unsubscribe", () => {
    const nav = createNavigator({ initial: { viewId: "home" } });
    const seen: string[] = [];
    const off = nav.onChange((t) => seen.push(t.viewId));
    nav.go("globe");
    nav.back();
    off();
    nav.go("traffic");
    expect(seen).toEqual(["globe", "home"]);
  });

  it("forgets the oldest entries rather than growing without limit", () => {
    const nav = createNavigator({ initial: { viewId: "v0" }, limit: 3 });
    nav.go("v1");
    nav.go("v2");
    nav.go("v3");
    expect(nav.entries().map((e) => e.viewId)).toEqual(["v1", "v2", "v3"]);
  });

  it("copies params, so a caller cannot mutate recorded history", () => {
    const nav = createNavigator({ initial: { viewId: "home" } });
    const params = { ip: "1.1.1.1" };
    nav.go("globe", params);
    params.ip = "9.9.9.9";
    expect(nav.current().params).toEqual({ ip: "1.1.1.1" });
  });

  it("Alt+Left and Alt+Right go back and forward", async () => {
    const nav = createNavigator({ initial: { viewId: "home" } });
    nav.go("globe");
    nav.go("traffic");

    function Host() {
      useNavigatorShortcuts({ nav });
      return <p>shell</p>;
    }
    render(<Host />);

    await userEvent.keyboard("{Alt>}{ArrowLeft}{/Alt}");
    expect(nav.current().viewId).toBe("globe");
    await userEvent.keyboard("{Alt>}{ArrowLeft}{/Alt}");
    expect(nav.current().viewId).toBe("home");
    await userEvent.keyboard("{Alt>}{ArrowRight}{/Alt}");
    expect(nav.current().viewId).toBe("globe");
  });

  it("and a bare arrow key does not navigate", async () => {
    // Arrow keys move the caret and the selection. If they also walked the
    // history, scrolling a table would throw the user off the screen.
    const nav = createNavigator({ initial: { viewId: "home" } });
    nav.go("globe");

    function Host() {
      useNavigatorShortcuts({ nav });
      return <p>shell</p>;
    }
    render(<Host />);

    await userEvent.keyboard("{ArrowLeft}");
    expect(nav.current().viewId).toBe("globe");
  });
});
