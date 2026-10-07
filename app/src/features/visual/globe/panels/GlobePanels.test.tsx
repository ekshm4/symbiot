// globe-panels behaviours 1, 2, 3 and 4. The test names are the contract in
// `09-visual-views/globe-panels/tech.md`.
//
// Behaviours 5, 6 and 7 (`detail_actions`, `hop_chain_only_if_measured`,
// `route_off_line`) are not covered here because the panel does not implement
// them: they need ActionUI, AiService and `routes.get`.
//
// Each test asserts the absence case as well as the presence case. A row test
// that only checks "the text appears somewhere" passes on a panel that renders
// every destination regardless of the filter, which is the single most likely
// way this panel can be wrong.

import { describe, it, expect, vi } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { GlobePanels } from "./GlobePanels";
import { FLAGGED_NEW, PRIVATE, ROLLUPS, SEEN_BEFORE, WATCHED, dest } from "../../fixtures";

const ALL = [SEEN_BEFORE, WATCHED, FLAGGED_NEW, PRIVATE];

const rowTexts = () =>
  screen.queryAllByTestId("endpoint-row-main").map((e) => e.textContent);
const rowIds = () =>
  screen.queryAllByTestId("endpoint-row").map((e) => e.getAttribute("data-dest"));

// ---------------------------------------------------------------- behaviour 1
describe("tabs_follow_filter", () => {
  it("has ENDPOINTS and PROCESSES tabs and shows one panel at a time", async () => {
    render(<GlobePanels destinations={ALL} rollups={ROLLUPS} />);

    expect(screen.getByRole("tab", { name: "ENDPOINTS" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    expect(screen.getByRole("tab", { name: "PROCESSES" })).toHaveAttribute(
      "aria-selected",
      "false",
    );
    expect(screen.getByTestId("endpoints-panel")).toBeInTheDocument();
    expect(screen.queryByTestId("processes-panel")).toBeNull();

    await userEvent.click(screen.getByRole("tab", { name: "PROCESSES" }));
    expect(screen.getByTestId("processes-panel")).toBeInTheDocument();
    expect(screen.queryByTestId("endpoints-panel")).toBeNull();
  });

  it("follows the Globe's filter: only the filtered program's endpoints", () => {
    // Unfiltered first, so the filtered count below is a real reduction and
    // not a panel that happens to render one row whatever it is given.
    const { unmount } = render(<GlobePanels destinations={ALL} rollups={ROLLUPS} />);
    expect(rowIds()).toHaveLength(4);
    expect(rowIds()).toContain("d-cdn");
    unmount();

    render(<GlobePanels destinations={ALL} rollups={ROLLUPS} programFilter="node" />);
    // d-exfil and d-watch are node's; chrome's and NetworkManager's are gone.
    expect(rowIds().sort()).toEqual(["d-exfil", "d-watch"]);
    expect(rowIds()).not.toContain("d-cdn");
    expect(screen.getByTestId("active-filter").textContent).toContain("node");
  });

  it("follows the Globe's selection: the selected row is marked and detailed", () => {
    const { unmount } = render(<GlobePanels destinations={ALL} rollups={ROLLUPS} />);
    // Nothing selected: no detail at all, so the assertions below cannot pass
    // on a panel that always shows the first destination.
    expect(screen.queryByTestId("endpoint-detail")).toBeNull();
    expect(
      screen.getAllByTestId("endpoint-row").map((r) => r.getAttribute("aria-pressed")),
    ).toEqual(["false", "false", "false", "false"]);
    unmount();

    render(<GlobePanels destinations={ALL} rollups={ROLLUPS} selectedId="d-exfil" />);
    expect(screen.getByTestId("endpoint-detail").getAttribute("data-dest")).toBe("d-exfil");
    const pressed = screen
      .getAllByTestId("endpoint-row")
      .filter((r) => r.getAttribute("aria-pressed") === "true")
      .map((r) => r.getAttribute("data-dest"));
    expect(pressed).toEqual(["d-exfil"]);
  });

  it("keeps the filter when the tab changes", async () => {
    // behaviour 1 says the PANEL follows the filter, not one tab of it.
    render(<GlobePanels destinations={ALL} rollups={ROLLUPS} programFilter="node" />);
    await userEvent.click(screen.getByRole("tab", { name: "PROCESSES" }));
    expect(screen.getByTestId("active-filter").textContent).toContain("node");
    await userEvent.click(screen.getByRole("tab", { name: "ENDPOINTS" }));
    expect(rowIds().sort()).toEqual(["d-exfil", "d-watch"]);
  });
});

// ---------------------------------------------------------------- behaviour 2
describe("endpoint_rows_format", () => {
  it("formats a row as 'Sofia · FLAGGED · node (pid 3990) · 91.207.4.18'", () => {
    render(<GlobePanels destinations={[FLAGGED_NEW]} rollups={ROLLUPS} />);
    // The spec gives this string verbatim, so it is asserted as one string:
    // built field by field, a missing separator is indistinguishable from a
    // missing field.
    expect(screen.getByTestId("endpoint-row-main").textContent).toBe(
      "Sofia · FLAGGED · node (pid 3990) · 91.207.4.18",
    );
  });

  it("shows the domain, the connection count and a RiskBadge", () => {
    render(<GlobePanels destinations={[SEEN_BEFORE]} rollups={ROLLUPS} />);
    expect(screen.getByTestId("endpoint-row-meta").textContent).toBe(
      "cdn.example.net · 45 connections",
    );
    expect(screen.getByText("OK")).toBeInTheDocument();
    expect(screen.queryByText("FLAGGED")).toBeNull();
  });

  it("says 'raw IP · no domain seen' only when no domain was seen", () => {
    const { unmount } = render(<GlobePanels destinations={[FLAGGED_NEW]} rollups={[]} />);
    expect(screen.getByTestId("endpoint-row-meta").textContent).toContain(
      "raw IP · no domain seen",
    );
    unmount();
    render(<GlobePanels destinations={[SEEN_BEFORE]} rollups={[]} />);
    expect(screen.queryByText(/raw IP · no domain seen/)).toBeNull();
  });

  it("shows the history badge: first seen today, or seen <n> times · last <t> ago", () => {
    render(<GlobePanels destinations={[SEEN_BEFORE, FLAGGED_NEW]} rollups={[]} />);
    const badge = (id: string) =>
      screen
        .getAllByTestId("history-badge")
        .find((b) => b.getAttribute("data-dest") === id)!.textContent;
    // This pair IS the view's reason to exist: the one-off next to the routine.
    expect(badge("d-exfil")).toBe("first seen today");
    expect(badge("d-cdn")).toBe("seen 214 times · last 2 h ago");
  });

  it("sorts by risk, program or country, and the order really changes", async () => {
    render(<GlobePanels destinations={ALL} rollups={[]} />);
    // Risk is the default: worst first.
    expect(rowIds()[0]).toBe("d-exfil");

    const byRisk = rowIds();

    // The private router has no country, so it sorts before BG, GB, IN.
    await userEvent.click(screen.getByRole("button", { name: "country" }));
    const byCountry = rowIds();
    expect(byCountry).toEqual(["d-router", "d-exfil", "d-cdn", "d-watch"]);

    // chrome, NetworkManager, node, node.
    await userEvent.click(screen.getByRole("button", { name: "program" }));
    const byProgram = rowIds();
    expect(byProgram).toEqual(["d-cdn", "d-router", "d-exfil", "d-watch"]);

    // All three orders are genuinely different, and none of them loses a row —
    // a sort that silently dropped the unsortable row would be worse than one
    // that ordered it oddly.
    expect(new Set([byRisk.join(), byCountry.join(), byProgram.join()]).size).toBe(3);
    for (const order of [byRisk, byCountry, byProgram]) {
      expect([...order].sort()).toEqual(["d-cdn", "d-exfil", "d-router", "d-watch"]);
    }
  });

  it("searches, and a search that matches nothing shows no rows", async () => {
    render(<GlobePanels destinations={ALL} rollups={[]} />);
    const box = screen.getByLabelText("Search endpoints");
    await userEvent.type(box, "sofia");
    expect(rowIds()).toEqual(["d-exfil"]);

    await userEvent.clear(box);
    await userEvent.type(box, "nothing-matches-this");
    expect(rowIds()).toEqual([]);
    expect(screen.getByText("No endpoints yet")).toBeInTheDocument();
  });

  it("renders a hostile hostname as TEXT and never as markup (P5)", () => {
    // A domain comes from a DNS answer, so it is attacker-controlled input
    // arriving over the network, and this panel is where a human first sees
    // it. If it could become markup, a destination could rewrite the cockpit
    // that is supposed to be watching it.
    const hostile = dest("d-evil", "198.51.100.66", {
      domain: '<img src=x onerror="document.title=\'pwned\'">evil.example',
      program: '<script>alert(1)</script>',
      pid: 13,
      geo: { lat: 10, lon: 10, city: "<b>Nowhere</b>", country: "XX" },
      verdict: "flagged",
      whyFlagged: "<iframe src=javascript:alert(1)></iframe> unusual port",
    });
    const { container } = render(
      <GlobePanels destinations={[hostile]} rollups={[]} selectedId="d-evil" />,
    );

    // The text is shown, in full, as text.
    expect(screen.getByTestId("endpoint-row-meta").textContent).toContain(
      '<img src=x onerror="document.title=\'pwned\'">evil.example',
    );
    expect(screen.getByTestId("why-flagged").textContent).toContain("<iframe");

    // And none of it became an element.
    expect(container.querySelectorAll("img, script, iframe, b")).toHaveLength(0);
    expect(document.title).not.toBe("pwned");
    // The panel really did render the hostile row, so this is not passing on
    // an empty panel.
    expect(screen.getAllByTestId("endpoint-row")).toHaveLength(1);
  });
});

// ---------------------------------------------------------------- behaviour 3
describe("processes_filter", () => {
  it("shows program, connection count, a verdict bar and the verdict line", async () => {
    render(<GlobePanels destinations={ALL} rollups={ROLLUPS} initialTab="processes" />);

    const line = (program: string) =>
      screen
        .getAllByTestId("verdict-line")
        .find((e) => e.getAttribute("data-program") === program)!.textContent;
    // The spec's own example wording.
    expect(line("chrome")).toBe("45 connections · all clean");
    expect(line("node")).toBe("4 connections · 1 flagged");

    const bar = screen
      .getAllByTestId("verdict-bar")
      .find((b) => b.closest("[data-program]")?.getAttribute("data-program") === "node")!;
    expect(bar.getAttribute("data-ok")).toBe("0");
    expect(bar.getAttribute("data-watch")).toBe("3");
    expect(bar.getAttribute("data-flagged")).toBe("1");
    // A segment exists only for a verdict that occurs, so an all-clean program
    // shows no flagged sliver.
    expect(screen.queryAllByTestId("verdict-bar-flagged")).toHaveLength(1);
  });

  it("reports the picked program upward so the Globe and endpoints both filter", async () => {
    // The panel must NOT filter on its own: if it did, the Globe would keep
    // showing every arc while the list showed one program, and the two halves
    // of the view would be telling a human different things.
    const onSelectProgram = vi.fn();
    render(
      <GlobePanels
        destinations={ALL}
        rollups={ROLLUPS}
        initialTab="processes"
        onSelectProgram={onSelectProgram}
      />,
    );
    await userEvent.click(
      screen.getAllByTestId("process-row").find((r) => r.getAttribute("data-program") === "node")!,
    );
    expect(onSelectProgram).toHaveBeenCalledTimes(1);
    expect(onSelectProgram).toHaveBeenCalledWith("node");
  });

  it("narrows the endpoints to that program once the filter comes back", async () => {
    // The round trip: with the filter applied, only that program's
    // destinations remain. Compared against the unfiltered list, so it cannot
    // pass on a panel that shows nothing.
    const { unmount } = render(<GlobePanels destinations={ALL} rollups={ROLLUPS} />);
    expect(rowIds()).toHaveLength(4);
    unmount();

    render(<GlobePanels destinations={ALL} rollups={ROLLUPS} programFilter="chrome" />);
    expect(rowIds()).toEqual(["d-cdn"]);
    expect(rowTexts().join()).not.toContain("Sofia");
  });

  it("clears the filter when the filter chip is dismissed", async () => {
    const onSelectProgram = vi.fn();
    render(
      <GlobePanels
        destinations={ALL}
        rollups={ROLLUPS}
        programFilter="node"
        onSelectProgram={onSelectProgram}
      />,
    );
    await userEvent.click(screen.getByRole("button", { name: /filtered to node/ }));
    expect(onSelectProgram).toHaveBeenCalledWith(null);
  });

  it("says so when no program has connections", () => {
    render(<GlobePanels destinations={[]} rollups={[]} initialTab="processes" />);
    expect(screen.queryAllByTestId("process-row")).toHaveLength(0);
    expect(screen.getByText("No programs with connections yet")).toBeInTheDocument();
  });
});

// ---------------------------------------------------------------- behaviour 4
describe("why_flagged_sentence", () => {
  it("states in one plain sentence why the destination is flagged", () => {
    render(<GlobePanels destinations={ALL} rollups={[]} selectedId="d-exfil" />);
    expect(screen.getByText("WHY FLAGGED")).toBeInTheDocument();
    expect(screen.getByTestId("why-flagged").textContent).toBe(
      "update-helper doesn't usually talk to servers in this region, and it's using an uncommon port (4444).",
    );
  });

  it("shows no WHY FLAGGED block when the verdict carries no reason", () => {
    // An empty "WHY FLAGGED" heading would imply a judgement nobody made, and
    // without this assertion the test above would pass on a panel that always
    // rendered the heading.
    render(<GlobePanels destinations={ALL} rollups={[]} selectedId="d-cdn" />);
    expect(screen.getByTestId("endpoint-detail")).toBeInTheDocument();
    expect(screen.queryByText("WHY FLAGGED")).toBeNull();
    expect(screen.queryByTestId("why-flagged")).toBeNull();
  });

  it("shows domain, IP, ASN with owner, country and city, and a RiskBadge", () => {
    render(<GlobePanels destinations={ALL} rollups={[]} selectedId="d-exfil" />);
    expect(screen.getByTestId("detail-domain").textContent).toBe("raw IP · no domain seen");
    expect(screen.getByTestId("detail-asn").textContent).toBe("AS203727 · Lenwell");
    expect(screen.getByTestId("detail-where").textContent).toBe("Sofia · BG");
    expect(screen.getByTestId("endpoint-detail").textContent).toContain("FLAGGED");
  });

  it("keeps the raw fields behind the details toggle", async () => {
    render(<GlobePanels destinations={ALL} rollups={[]} selectedId="d-exfil" />);
    expect(screen.queryByTestId("detail-raw")).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "SHOW RAW FIELDS" }));
    expect(screen.getByTestId("detail-raw").textContent).toContain("port=4444");
    fireEvent.click(screen.getByRole("button", { name: "HIDE RAW FIELDS" }));
    expect(screen.queryByTestId("detail-raw")).toBeNull();
  });
});
