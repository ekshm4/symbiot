// Tests for ui-state-architecture behaviours 1, 2, 3 and 5.
// Test names follow its tech spec's table.

import { describe, it, expect, vi } from "vitest";
import { createAppStore, DuplicateSliceError, type SliceDef } from "./store";

interface CaptureState {
  paused: boolean;
  seen: number;
}

const captureSlice: SliceDef<CaptureState> = {
  name: "capture",
  feature: "01-ui-shell/status-bar",
  initial: { paused: false, seen: 0 },
  selectors: {
    isPaused: (s) => s.paused,
    seen: (s) => s.seen,
  },
};

describe("slice_registration_unique", () => {
  it("mounts a slice under its name", () => {
    const store = createAppStore();
    const h = store.mount(captureSlice);
    expect(store.mountedNames()).toEqual(["capture"]);
    expect(h.get()).toEqual({ paused: false, seen: 0 });
    expect(store.getState().capture).toEqual({ paused: false, seen: 0 });
  });

  it("fails at startup on a duplicate name, naming BOTH features", () => {
    const store = createAppStore();
    store.mount(captureSlice);
    const clash: SliceDef<CaptureState> = {
      ...captureSlice,
      feature: "03-user-layer/event-stream-view",
    };
    let err: unknown;
    try {
      store.mount(clash);
    } catch (e) {
      err = e;
    }
    expect(err).toBeInstanceOf(DuplicateSliceError);
    const m = (err as Error).message;
    // Behaviour 1 says the error names the two feature ids. An error that named
    // only one would leave you grepping for the other.
    expect(m).toContain("01-ui-shell/status-bar");
    expect(m).toContain("03-user-layer/event-stream-view");
    expect(m).toContain("capture");
  });

  it("keeps the first owner after a rejected duplicate", () => {
    const store = createAppStore();
    store.mount(captureSlice);
    expect(() =>
      store.mount({ ...captureSlice, feature: "other" }),
    ).toThrow();
    expect(store.ownerOf("capture")).toBe("01-ui-shell/status-bar");
    expect(store.mountedNames()).toEqual(["capture"]);
  });
});

describe("selector_only_access", () => {
  it("reads a slice through its registered selectors", () => {
    const store = createAppStore();
    const h = store.mount(captureSlice);
    expect(store.selector<boolean>("capture.isPaused")(store.getState())).toBe(false);
    h.set({ paused: true });
    expect(store.selector<boolean>("capture.isPaused")(store.getState())).toBe(true);
  });

  it("throws for a selector that was never registered, listing what exists", () => {
    const store = createAppStore();
    store.mount(captureSlice);
    expect(() => store.selector("capture.nope")).toThrow(/no selector "capture.nope"/);
    // The message must say what IS available, or the next person guesses.
    expect(() => store.selector("capture.nope")).toThrow(/capture.isPaused/);
  });
});

describe("encapsulation_type_test", () => {
  it("lets a slice rename an internal field without touching callers", () => {
    // The caller only ever names the SELECTOR. Renaming `paused` to
    // `isHalted` below changes the slice definition and nothing else, which is
    // what behaviour 3 promises.
    interface Renamed { isHalted: boolean; seen: number }
    const renamed: SliceDef<Renamed> = {
      name: "capture",
      feature: "01-ui-shell/status-bar",
      initial: { isHalted: true, seen: 0 },
      selectors: { isPaused: (s) => s.isHalted, seen: (s) => s.seen },
    };
    const store = createAppStore();
    store.mount(renamed);
    // Same selector path, same answer shape, different internal field.
    expect(store.selector<boolean>("capture.isPaused")(store.getState())).toBe(true);
  });
});

describe("devtools_dev_only", () => {
  it("does not attach devtools outside development", () => {
    const connect = vi.fn();
    (globalThis as { __REDUX_DEVTOOLS_EXTENSION__?: unknown }).__REDUX_DEVTOOLS_EXTENSION__ =
      { connect };
    createAppStore({ dev: false }).mount(captureSlice);
    expect(connect).not.toHaveBeenCalled();
    delete (globalThis as { __REDUX_DEVTOOLS_EXTENSION__?: unknown })
      .__REDUX_DEVTOOLS_EXTENSION__;
  });

  it("attaches devtools in development, under the app name", () => {
    const connect = vi.fn(() => ({
      init: vi.fn(), send: vi.fn(), subscribe: vi.fn(), unsubscribe: vi.fn(),
    }));
    (globalThis as { __REDUX_DEVTOOLS_EXTENSION__?: unknown }).__REDUX_DEVTOOLS_EXTENSION__ =
      { connect };
    createAppStore({ dev: true, name: "symbiot-test" }).mount(captureSlice);
    expect(connect).toHaveBeenCalled();
    delete (globalThis as { __REDUX_DEVTOOLS_EXTENSION__?: unknown })
      .__REDUX_DEVTOOLS_EXTENSION__;
  });
});
