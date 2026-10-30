// ui-state-architecture behaviour 4: "Components subscribe with selectors so
// unrelated slice updates cause no re-render (verified by render counting
// test)." This is that test. It is the one that can actually fail if the store
// subscribes components to the whole root state, which is the easy mistake.

import { describe, it, expect } from "vitest";
import { render, screen, act } from "@testing-library/react";
import { createAppStore, type SliceDef } from "./store";
import { makeUseSelector } from "./useSelector";

interface CaptureState { paused: boolean }
interface StreamState { rows: number }

const capture: SliceDef<CaptureState> = {
  name: "capture", feature: "status-bar", initial: { paused: false },
  selectors: { isPaused: (s) => s.paused },
};
const stream: SliceDef<StreamState> = {
  name: "stream", feature: "event-stream-view", initial: { rows: 0 },
  selectors: { rows: (s) => s.rows },
};

describe("no_unrelated_rerenders", () => {
  it("does not re-render a component when a slice it never reads changes", () => {
    const store = createAppStore();
    const captureH = store.mount(capture);
    const streamH = store.mount(stream);
    const useSelector = makeUseSelector(store);

    let captureRenders = 0;
    function PausedPill() {
      captureRenders += 1;
      const paused = useSelector((s) => (s.capture as CaptureState).paused);
      return <span data-testid="pill">{paused ? "PAUSED" : "CAPTURING"}</span>;
    }

    render(<PausedPill />);
    expect(captureRenders).toBe(1);
    expect(screen.getByTestId("pill").textContent).toBe("CAPTURING");

    // Change the OTHER slice, repeatedly.
    act(() => {
      streamH.set({ rows: 1 });
      streamH.set({ rows: 2 });
      streamH.set({ rows: 3 });
    });
    expect(captureRenders).toBe(1);

    // Change the slice it does read: exactly one more render.
    act(() => { captureH.set({ paused: true }); });
    expect(captureRenders).toBe(2);
    expect(screen.getByTestId("pill").textContent).toBe("PAUSED");

    // Setting the same value again must not re-render, because the selector
    // result is identical.
    act(() => { captureH.set({ paused: true }); });
    expect(captureRenders).toBe(2);
  });

  it("re-renders only the component whose slice changed", () => {
    const store = createAppStore();
    const captureH = store.mount(capture);
    store.mount(stream);
    const useSelector = makeUseSelector(store);

    let a = 0, b = 0;
    function A() {
      a += 1;
      const v = useSelector((s) => (s.capture as CaptureState).paused);
      return <i>{String(v)}</i>;
    }
    function B() {
      b += 1;
      const v = useSelector((s) => (s.stream as StreamState).rows);
      return <i>{v}</i>;
    }
    render(<><A /><B /></>);
    expect([a, b]).toEqual([1, 1]);
    act(() => { captureH.set({ paused: true }); });
    expect([a, b]).toEqual([2, 1]);
  });

  it("supports a custom equality for derived objects", () => {
    const store = createAppStore();
    const h = store.mount(stream);
    const useSelector = makeUseSelector(store);
    let renders = 0;
    function Even() {
      renders += 1;
      // A selector returning a fresh object every call would re-render on any
      // change without an equality function; this proves the hook honours one.
      const v = useSelector(
        (s) => ({ even: (s.stream as StreamState).rows % 2 === 0 }),
        (x, y) => x.even === y.even,
      );
      return <i>{String(v.even)}</i>;
    }
    render(<Even />);
    expect(renders).toBe(1);
    act(() => { h.set({ rows: 2 }); });   // still even
    expect(renders).toBe(1);
    act(() => { h.set({ rows: 3 }); });   // now odd
    expect(renders).toBe(2);
  });
});
