// connection-health behaviour 2 — the `backoff_schedule` test `tech.md` names
// (type: unit).
//
// Asserting only "the delay is between 0.8 and 1.2 times something" would be
// satisfied by a function that ignores the attempt number. So the schedule is
// asserted term by term with the jitter pinned, and the jitter is asserted
// separately with the schedule pinned.

import { describe, it, expect } from "vitest";
import {
  backoffDelayMs,
  backoffStepMs,
  BACKOFF_STEPS_MS,
  JITTER_FRACTION,
} from "./backoff";

/** rand() === 0.5 is the midpoint, so the jitter factor is exactly 1. */
const NO_JITTER = () => 0.5;

describe("backoff_schedule", () => {
  it("is 1, 2, 4, 8, 16, 30 seconds", () => {
    const seconds = [1, 2, 3, 4, 5, 6].map((n) => backoffDelayMs(n, NO_JITTER) / 1000);
    expect(seconds).toEqual([1, 2, 4, 8, 16, 30]);
    // Not a doubling: the sixth term is 30, not 32. A `2 ** n` with a cap
    // would give 32 here and the mistake would never surface in a UI.
    expect(backoffStepMs(6)).toBe(30_000);
    expect(backoffStepMs(6)).not.toBe(32_000);
  });

  it("holds at the 30 s cap and never grows past it", () => {
    for (const attempt of [7, 8, 20, 500]) {
      expect(backoffDelayMs(attempt, NO_JITTER)).toBe(30_000);
    }
    // Jitter can still take a capped delay above 30 s by up to 20%, which is
    // intended — the cap is on the schedule, not on the jitter.
    expect(backoffDelayMs(99, () => 0)).toBe(24_000);
    expect(backoffDelayMs(99, () => 1)).toBe(36_000);
  });

  it("starts at the first step, never at zero", () => {
    // A zero-delay first retry is a reconnect loop pinned to the event loop.
    expect(backoffStepMs(1)).toBe(1_000);
    expect(backoffStepMs(0)).toBe(1_000);
    expect(backoffStepMs(-5)).toBe(1_000);
    expect(BACKOFF_STEPS_MS[0]).toBe(1_000);
  });

  it("applies ±20% jitter, in both directions", () => {
    expect(JITTER_FRACTION).toBe(0.2);
    // rand() 0 → low end, 1 → high end, 0.5 → exactly the step.
    expect(backoffDelayMs(3, () => 0)).toBe(3_200);
    expect(backoffDelayMs(3, () => 1)).toBe(4_800);
    expect(backoffDelayMs(3, NO_JITTER)).toBe(4_000);
  });

  it("actually varies the delay, rather than returning the step", () => {
    // The negative half of the jitter test. A `backoffDelayMs` that dropped
    // the jitter entirely would pass every assertion above that used
    // NO_JITTER, so one case must prove the value moves.
    const spread = new Set([0, 0.25, 0.75, 1].map((r) => backoffDelayMs(4, () => r)));
    expect(spread.size).toBe(4);
    for (const d of spread) {
      expect(d).toBeGreaterThanOrEqual(8_000 * 0.8);
      expect(d).toBeLessThanOrEqual(8_000 * 1.2);
    }
  });
});
