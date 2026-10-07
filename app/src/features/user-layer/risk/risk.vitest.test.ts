// risk-levels behaviour 1 — the severity mapping, as a unit test, because the
// mapping is the one thing in this spec that must match alert-schema exactly.

import { describe, it, expect } from "vitest";
import { countsByRisk, openAlerts, overallLine, riskLevel, ZERO_COUNTS } from "./risk";
import { mkAlert } from "../fixtures";

describe("mapping_exact", () => {
  it("maps every severity alert-schema allows", () => {
    // alert-schema §1: "derived: 1→FYI, 2–3→WATCH, 4–5→ACT NOW".
    expect(riskLevel(1)).toBe("FYI");
    expect(riskLevel(2)).toBe("WATCH");
    expect(riskLevel(3)).toBe("WATCH");
    expect(riskLevel(4)).toBe("ACT NOW");
    expect(riskLevel(5)).toBe("ACT NOW");
  });

  it("puts each boundary on the right side", () => {
    // The two places an off-by-one would land: 1 must not be WATCH, and 3 must
    // not be ACT NOW. Both would be invisible in a screenshot.
    expect(riskLevel(1)).not.toBe("WATCH");
    expect(riskLevel(3)).not.toBe("ACT NOW");
    expect(riskLevel(4)).not.toBe("WATCH");
  });

  it("refuses a severity outside 1-5 rather than clamping it", () => {
    for (const bad of [0, 6, -1, 1.5, Number.NaN]) {
      expect(() => riskLevel(bad)).toThrow(/alert.severity must be an integer 1-5/);
    }
  });

  it("derives the label from the severity, not from alert.risk_label", () => {
    // A producer sending a label that disagrees with its severity is a bug
    // somewhere; the number the user acts on should follow the severity.
    const lying = mkAlert("a", { severity: 5 });
    lying.alert.risk_label = "FYI";
    expect(countsByRisk([lying])).toEqual({ ...ZERO_COUNTS, "ACT NOW": 1 });
  });
});

describe("countsByRisk and openAlerts", () => {
  it("counts each level and leaves the others at zero", () => {
    const alerts = [
      mkAlert("a", { severity: 1 }),
      mkAlert("b", { severity: 2 }),
      mkAlert("c", { severity: 3 }),
      mkAlert("d", { severity: 5 }),
    ];
    expect(countsByRisk(alerts)).toEqual({ FYI: 1, WATCH: 2, "ACT NOW": 1 });
  });

  it("counts nothing for an empty list", () => {
    expect(countsByRisk([])).toEqual(ZERO_COUNTS);
  });

  it("keeps a closed alert out of the open set", () => {
    const alerts = [
      mkAlert("a", { severity: 5 }),
      mkAlert("b", { severity: 5, status: "false_positive" }),
      mkAlert("c", { severity: 5, status: "resolved" }),
      mkAlert("d", { severity: 5, status: "acknowledged" }),
    ];
    expect(openAlerts(alerts).map((a) => a.alert.id)).toEqual(["a"]);
  });
});

describe("overallLine (behaviour 2)", () => {
  it("says All clear only when nothing needs watching", () => {
    expect(overallLine(ZERO_COUNTS)).toBe("All clear");
    // Behaviour 2's condition is "no open WATCH/ACT NOW", so an FYI on its own
    // is still all clear — an FYI is explicitly "nothing to do".
    expect(overallLine({ ...ZERO_COUNTS, FYI: 7 })).toBe("All clear");
  });

  it("counts the things to watch", () => {
    expect(overallLine({ ...ZERO_COUNTS, WATCH: 3 })).toBe("3 things to watch");
    expect(overallLine({ ...ZERO_COUNTS, WATCH: 1 })).toBe("1 thing to watch");
  });

  it("counts what needs a decision now", () => {
    expect(overallLine({ ...ZERO_COUNTS, "ACT NOW": 2 })).toBe("2 need you now");
    expect(overallLine({ ...ZERO_COUNTS, "ACT NOW": 1 })).toBe("1 needs you now");
  });

  it("lets ACT NOW win over WATCH", () => {
    // "3 things to watch" while something needs a decision now would be the
    // worst sentence this App could show.
    expect(overallLine({ FYI: 9, WATCH: 3, "ACT NOW": 1 })).toBe("1 needs you now");
  });
});
