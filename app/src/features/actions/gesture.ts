// The human gesture a confirmation is made of (P3, P2).
//
// WHY a token type rather than a boolean argument: `actions.confirm` is the
// one call in the whole App that turns a proposal into a change on the
// machine. P3 says AI proposes and humans confirm, and D-030 says no model
// output is ever executed directly. Both reduce to one requirement — nothing
// may reach `actions.confirm` except as the direct consequence of a person
// acting in the UI.
//
// A `confirm(..., { byHuman: true })` flag satisfies nothing: whoever is
// calling can pass `true`. So the confirm path takes a `UserGesture`, a value
// that can only be minted from a DOM event whose type is in the list below.
// A timer, a subscription callback, an AI tool handler and a plan-state
// reducer have no event to mint one from, so they cannot form a confirm call
// at all — the type system refuses it, and `confirmStep` refuses it again at
// runtime for callers that reach this through untyped JavaScript.
//
// The consequence of getting this wrong is the failure mode the whole product
// is built to prevent: an AI, or a bug, deleting something on a real machine
// that nobody agreed to delete.

/** Event types a person can only produce by acting on an input device. */
export const USER_GESTURE_TYPES = [
  "click", "pointerdown", "mousedown", "keydown", "keyup", "submit",
] as const;

export type UserGestureType = (typeof USER_GESTURE_TYPES)[number];

/**
 * Gesture types that count as DELIBERATE for a destructive step (P2).
 *
 * `SECTION.md`: "Every destructive confirm requires a deliberate click (no
 * Enter-to-confirm on destructive)". Keyboard activation is deliberately NOT
 * here: a person holding Enter through a queue of safe confirms must not be
 * able to delete something by arriving at a destructive one. Keyboard-only use
 * still works, because a destructive confirm button is Tab-reachable and Space
 * on a focused button produces a `click`.
 */
export const DELIBERATE_GESTURE_TYPES: readonly UserGestureType[] = [
  "click", "pointerdown", "mousedown",
];

declare const USER_GESTURE_BRAND: unique symbol;

/**
 * Proof that a person did something. Branded so it cannot be written as an
 * object literal: `{ type: "click", at: 0 }` is not assignable, and
 * `userGesture` is the only way to make one.
 */
export interface UserGesture {
  readonly type: UserGestureType;
  readonly at: number;
  readonly [USER_GESTURE_BRAND]: true;
}

export class NotAUserGestureError extends Error {
  constructor(readonly got: string) {
    super(
      `"${got}" is not a user gesture; only a person acting in the UI may ` +
      `confirm a step (P3)`,
    );
    this.name = "NotAUserGestureError";
  }
}

/**
 * Mint a gesture from an event, or throw.
 *
 * Takes the structural minimum of a DOM/React event so it can be called with
 * either, and so this module needs no React import. `isTrusted` is NOT checked
 * — React's synthetic events and every test renderer report it false, so a
 * check on it would either be always-false (nothing could ever confirm) or
 * have to be waived in tests, which is the same as not having it.
 */
export function userGesture(
  event: { type: string }, now: number = Date.now(),
): UserGesture {
  const type = event.type as UserGestureType;
  if (!USER_GESTURE_TYPES.includes(type)) {
    throw new NotAUserGestureError(event.type);
  }
  return { type, at: now } as UserGesture;
}

/** Whether this gesture is deliberate enough for a destructive step (P2). */
export function isDeliberate(gesture: UserGesture): boolean {
  return DELIBERATE_GESTURE_TYPES.includes(gesture.type);
}
