// Reconnect backoff — connection-health behaviour 2: "exponential backoff 1, 2,
// 4, 8, 16, 30 s (cap) with jitter ±20%".
//
// The schedule is a written-out list rather than `2 ** attempt`, because the
// sequence the spec gives is not a pure doubling: it stops at 30, not 32. A
// formula with a `Math.min` would be one off at the cap and nobody would
// notice until a machine that had been down for an hour was being retried
// every 32 seconds instead of every 30.
//
// Jitter takes an injected random source. Without that, this is untestable:
// the only assertion you can make about a jittered delay from outside is that
// it is in range, and "in range" is satisfied by a function that ignores the
// attempt number entirely and always returns 24 s.

/** Behaviour 2's exact schedule, in milliseconds. The last entry is the cap. */
export const BACKOFF_STEPS_MS: readonly number[] = [
  1_000, 2_000, 4_000, 8_000, 16_000, 30_000,
];

/** ±20%. One number so the two directions cannot drift apart. */
export const JITTER_FRACTION = 0.2;

/**
 * The nominal delay before reconnect attempt `attempt`, before jitter.
 * `attempt` is 1-based: the first retry waits 1 s. Attempts past the end of
 * the schedule all wait the cap.
 */
export function backoffStepMs(attempt: number): number {
  if (attempt < 1) return BACKOFF_STEPS_MS[0];
  const i = Math.min(attempt, BACKOFF_STEPS_MS.length) - 1;
  return BACKOFF_STEPS_MS[i];
}

/**
 * The delay actually waited: the step with ±20% jitter applied.
 *
 * `rand` returns [0, 1) like `Math.random`. 0 gives the low end (-20%), 0.5
 * gives the step exactly, and values approaching 1 give the high end (+20%).
 *
 * Jitter exists so that a hundred Agents dropped by one router outage do not
 * all retry in the same millisecond and knock over whatever just came back.
 * Rounding is to whole milliseconds because that is the resolution a timer has.
 */
export function backoffDelayMs(attempt: number, rand: () => number = Math.random): number {
  const step = backoffStepMs(attempt);
  const factor = 1 + (rand() * 2 - 1) * JITTER_FRACTION;
  return Math.round(step * factor);
}
