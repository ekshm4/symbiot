// services-tree behaviours 1, 5 and 6. The test names are the contract in
// `09-visual-views/services-tree/tech.md`.
//
// `flags`, `quarantine_action`, `footer_text` and `row_menu_actions` are the
// other four names in that table; the component does not implement those
// behaviours because every one of their actions goes through ActionUI, which
// does not exist yet, so there is nothing here to test and nothing is stubbed.

import { describe, it, expect, vi, afterEach } from "vitest";
import { render, screen, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ServicesTree } from "./ServicesTree";
import { TREE } from "../fixtures";
import type { ProcessNode } from "../types";

afterEach(() => vi.useRealTimers());

const rows = () =>
  screen.queryAllByTestId("tree-row").map((r) => Number(r.getAttribute("data-pid")));
const mainText = (pid: number) =>
  screen
    .getAllByTestId("tree-row-main")
    .find((e) => e.closest("[data-pid]")?.getAttribute("data-pid") === String(pid))!
    .textContent;

// ---------------------------------------------------------------- behaviour 1
describe("tree_content", () => {
  it("shows name, sub-description, pid and CPU% for each process", () => {
    render(<ServicesTree tree={TREE} />);

    // The spec's own three examples.
    expect(mainText(1)).toBe("init · session leader");
    expect(mainText(701)).toBe("NetworkManager · dbus · wifi/wg0");
    expect(mainText(910)).toBe("symbiotd · capture daemon · eBPF");

    const pidOf = (pid: number) =>
      screen
        .getAllByTestId("tree-row-pid")
        .find((e) => e.closest("[data-pid]")?.getAttribute("data-pid") === String(pid))!
        .textContent;
    expect(pidOf(910)).toBe("pid 910");
    const cpuOf = (pid: number) =>
      screen
        .getAllByTestId("tree-row-cpu")
        .find((e) => e.closest("[data-pid]")?.getAttribute("data-pid") === String(pid))!
        .textContent;
    expect(cpuOf(910)).toBe("2.7%");
    expect(cpuOf(1)).toBe("0.1%");
  });

  it("nests children under their parent (PARENT → CHILD)", () => {
    render(<ServicesTree tree={TREE} />);
    const levelOf = (pid: number) =>
      screen
        .getAllByTestId("tree-row")
        .find((r) => r.getAttribute("data-pid") === String(pid))!
        .getAttribute("aria-level");
    expect(levelOf(1)).toBe("1");
    expect(levelOf(701)).toBe("2");
    expect(levelOf(910)).toBe("2");
    // A flat list would still show all three names, so the depth is the only
    // assertion that distinguishes a tree from a list.
    expect(rows()).toEqual([1, 701, 910]);
  });

  it("renders no rows, and says so, before the first tree arrives", () => {
    render(<ServicesTree tree={[]} />);
    expect(screen.queryAllByTestId("tree-row")).toHaveLength(0);
    expect(screen.getByTestId("tree-empty")).toBeInTheDocument();
  });

  it("renders a hostile process name as TEXT and never as markup (P5)", () => {
    // A program picks its own argv[0], so a process name is attacker-chosen
    // input that this view puts in front of a human.
    const hostile: ProcessNode[] = [
      {
        pid: 4242,
        name: '<img src=x onerror="document.title=\'pwned\'">',
        description: "<script>alert(1)</script>",
        cpuPercent: 0,
        children: [],
      },
    ];
    const { container } = render(<ServicesTree tree={hostile} />);
    expect(mainText(4242)).toContain("<img src=x onerror=");
    expect(container.querySelectorAll("img, script")).toHaveLength(0);
    expect(document.title).not.toBe("pwned");
    expect(screen.getAllByTestId("tree-row")).toHaveLength(1);
  });
});

// ---------------------------------------------------------------- behaviour 5
describe("refresh_rate", () => {
  it("applies at most one tree per second, however fast they arrive", () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { rerender } = render(<ServicesTree tree={TREE} refreshIntervalMs={1000} />);
    expect(rows()).toEqual([1, 701, 910]);

    // Three trees inside one second. Only the LAST one may ever be shown, and
    // not before the window opens: re-rendering the whole tree on every
    // kernel event is what makes this view unusable on a busy machine.
    const drop = (pid: number): ProcessNode[] => [
      { ...TREE[0], children: TREE[0].children.filter((c) => c.pid !== pid) },
    ];
    rerender(<ServicesTree tree={drop(701)} refreshIntervalMs={1000} />);
    expect(rows()).toEqual([1, 701, 910]);
    rerender(<ServicesTree tree={drop(910)} refreshIntervalMs={1000} />);
    expect(rows()).toEqual([1, 701, 910]);
    act(() => { vi.advanceTimersByTime(400); });
    expect(rows()).toEqual([1, 701, 910]);

    // Past the window, the newest tree lands — and the intermediate one is
    // never shown, so no frame is wasted on a state that was already stale.
    act(() => { vi.advanceTimersByTime(700); });
    expect(rows()).toEqual([1, 701]);
  });

  it("keeps expansion state across a refresh", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { rerender } = render(<ServicesTree tree={TREE} refreshIntervalMs={1000} />);
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });

    await user.click(screen.getByRole("button", { name: "Collapse init" }));
    expect(rows()).toEqual([1]);

    // A refresh that reset expansion would re-open every subtree a human had
    // deliberately folded away, which is how a 400-process tree becomes
    // unreadable again every second.
    const busier: ProcessNode[] = [
      { ...TREE[0], cpuPercent: 9.9, children: [...TREE[0].children] },
    ];
    rerender(<ServicesTree tree={busier} refreshIntervalMs={1000} />);
    act(() => { vi.advanceTimersByTime(1100); });

    expect(rows()).toEqual([1]);
    // The refresh really did land, so this is not passing on a frozen tree.
    expect(
      screen
        .getAllByTestId("tree-row-cpu")
        .find((e) => e.closest("[data-pid]")?.getAttribute("data-pid") === "1")!.textContent,
    ).toBe("9.9%");

    await user.click(screen.getByRole("button", { name: "Expand init" }));
    expect(rows()).toEqual([1, 701, 910]);
  });
});

// ---------------------------------------------------------------- behaviour 6
describe("network_subline", () => {
  it("shows connection count and a RiskBadge for the worst destination", () => {
    render(<ServicesTree tree={TREE} />);
    const line = screen.getByTestId("network-subline");
    expect(line.getAttribute("data-pid")).toBe("701");
    expect(line.textContent).toBe("12 connections · all clean");
    expect(line.getAttribute("data-verdict")).toBe("ok");
  });

  it("shows no sub-line for a process with no connections", () => {
    // Only ONE of the three fixture processes has a rollup. Without this,
    // the test above would pass on a component that put a sub-line on every
    // row — and "0 connections" on every quiet daemon would bury the handful
    // of processes that are actually talking.
    render(<ServicesTree tree={TREE} />);
    expect(screen.getAllByTestId("network-subline")).toHaveLength(1);
    expect(screen.getAllByTestId("tree-row")).toHaveLength(3);
  });

  it("badges the WORST destination, not the commonest", () => {
    // One flagged destination among twelve must still show FLAGGED. A badge
    // that followed the majority would hide the only endpoint that matters.
    const mixed: ProcessNode[] = [
      {
        pid: 500,
        name: "update-helper",
        description: "packagekit",
        cpuPercent: 0.4,
        children: [],
        rollup: {
          program: "update-helper",
          pid: 500,
          connections: 12,
          byVerdict: { ok: 11, watch: 0, flagged: 1 },
        },
      },
    ];
    render(<ServicesTree tree={mixed} />);
    const line = screen.getByTestId("network-subline");
    expect(line.getAttribute("data-verdict")).toBe("flagged");
    expect(line.textContent).toBe("12 connections · 1 flagged");
    expect(screen.getByText("FLAGGED")).toBeInTheDocument();
    expect(screen.queryByText("OK")).toBeNull();
  });

  it("drops the sub-line when a rollup reports zero connections", () => {
    const quiet: ProcessNode[] = [
      {
        pid: 600,
        name: "cupsd",
        description: "printing",
        cpuPercent: 0,
        children: [],
        rollup: {
          program: "cupsd",
          pid: 600,
          connections: 0,
          byVerdict: { ok: 0, watch: 0, flagged: 0 },
        },
      },
    ];
    render(<ServicesTree tree={quiet} />);
    expect(screen.queryAllByTestId("network-subline")).toHaveLength(0);
    expect(screen.getAllByTestId("tree-row")).toHaveLength(1);
  });
});
