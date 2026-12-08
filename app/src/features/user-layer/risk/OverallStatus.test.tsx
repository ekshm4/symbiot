// risk-levels behaviours 2, 3 and 4.

import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { LiveOverallStatus, OverallStatus, countsOf } from "./OverallStatus";
import { RiskBadge } from "../../../ui/primitives";
import { RISK_LEVELS, ZERO_COUNTS } from "./risk";
import { mkAlert } from "../fixtures";
import { controllableAgent } from "../testAgent";

describe("overall_line", () => {
  it("reads All clear with nothing open, and shows no counts", () => {
    render(<OverallStatus counts={ZERO_COUNTS} />);
    expect(screen.getByTestId("overall-line").textContent).toBe("All clear");
    // A zero next to "All clear" says the same thing twice and buries the one
    // number that matters.
    for (const level of RISK_LEVELS) {
      expect(screen.queryByTestId(`count-${level}`)).toBeNull();
    }
  });

  it("counts the things to watch and shows only that level", () => {
    render(<OverallStatus counts={{ ...ZERO_COUNTS, WATCH: 3 }} />);
    expect(screen.getByTestId("overall-line").textContent).toBe("3 things to watch");
    expect(screen.getByTestId("count-WATCH").textContent).toContain("3");
    expect(screen.queryByTestId("count-ACT NOW")).toBeNull();
    expect(screen.queryByTestId("count-FYI")).toBeNull();
  });

  it("leads with what needs a decision now", () => {
    render(<OverallStatus counts={{ FYI: 2, WATCH: 3, "ACT NOW": 1 }} />);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 needs you now");
    // The milder levels are still counted — they are just not the headline.
    expect(screen.getByTestId("count-WATCH").textContent).toContain("3");
    expect(screen.getByTestId("count-FYI").textContent).toContain("2");
  });

  it("ignores alerts that are no longer open", () => {
    const alerts = [
      mkAlert("a", { severity: 5, status: "false_positive" }),
      mkAlert("b", { severity: 2 }),
    ];
    render(<OverallStatus counts={countsOf(alerts)} />);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 thing to watch");
  });
});

describe("text_always_present", () => {
  it("gives every level a readable label, not just a colour", () => {
    for (const level of RISK_LEVELS) {
      const { unmount } = render(<RiskBadge level={level} />);
      const badge = screen.getByTestId("risk-badge");
      // The label must be the badge's own text: a `title` or an `aria-label`
      // is invisible to someone who cannot tell amber from pink on a
      // screenshot, which is the case behaviour 3 exists for.
      expect(badge.textContent).toBe(level);
      for (const other of RISK_LEVELS.filter((l) => l !== level)) {
        expect(badge.textContent).not.toContain(other);
      }
      unmount();
    }
  });

  it("labels every badge the status line shows", () => {
    render(<OverallStatus counts={{ FYI: 1, WATCH: 1, "ACT NOW": 1 }} />);
    const badges = screen.getAllByTestId("risk-badge");
    expect(badges).toHaveLength(3);
    expect(badges.map((b) => b.textContent)).toEqual(["ACT NOW", "WATCH", "FYI"]);
  });

  it("marks the level in a way that does not depend on the colour", () => {
    render(<RiskBadge level="ACT NOW" />);
    expect(screen.getByTestId("risk-badge")).toHaveAttribute("data-level", "ACT NOW");
  });
});

describe("live_counts", () => {
  it("follows the alert subscription without a re-render from above", () => {
    const agent = controllableAgent();
    render(<LiveOverallStatus agent={agent} />);
    expect(screen.getByTestId("overall-line").textContent).toBe("All clear");

    agent.pushAlerts([mkAlert("w1", { severity: 2 })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 thing to watch");
    expect(screen.getByTestId("count-WATCH").textContent).toContain("1");

    agent.pushAlerts([mkAlert("w2", { severity: 3 })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("2 things to watch");

    agent.pushAlerts([mkAlert("a1", { severity: 5 })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 needs you now");
    expect(screen.getByTestId("count-WATCH").textContent).toContain("2");
  });

  it("does not count a re-sent alert twice", () => {
    const agent = controllableAgent();
    render(<LiveOverallStatus agent={agent} />);
    // A `group.count` bump arrives as the same `alert.id` (alert-schema §2.3).
    agent.pushAlerts([mkAlert("dup", { severity: 5, groupCount: 1 })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 needs you now");
    agent.pushAlerts([mkAlert("dup", { severity: 5, groupCount: 2 })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 needs you now");
  });

  it("drops a count when the Agent closes the alert", () => {
    const agent = controllableAgent();
    render(<LiveOverallStatus agent={agent} />);
    agent.pushAlerts([mkAlert("x", { severity: 5 })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("1 needs you now");
    agent.pushAlerts([mkAlert("x", { severity: 5, status: "false_positive" })]);
    expect(screen.getByTestId("overall-line").textContent).toBe("All clear");
  });
});
