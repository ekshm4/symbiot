// Home — the screen the window opens on.
//
// Its whole job is to be believed, so the tests are about the two ways a
// dashboard loses that: leading with reassurance that is not true, and
// printing a zero for a number nobody measured.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HomeView } from "./HomeView";
import { headlineFor, type HomeData } from "./useHomeData";

function data(over: Partial<HomeData> = {}): HomeData {
  const base: HomeData = {
    alerts: [],
    needYou: 0,
    actNow: 0,
    watch: 0,
    destinations: 12,
    flagged: 0,
    programs: 4,
    capture: "capturing",
    badges: {},
    connected: true,
    headline: { text: "This machine is protected", tone: "ok" },
  };
  const next = { ...base, ...over };
  // The headline is derived, so a test that sets the counts gets the matching
  // sentence rather than one it had to remember to update.
  return {
    ...next,
    headline:
      over.headline ??
      headlineFor(next.connected, next.capture, next.actNow, next.watch),
  };
}

describe("headlineFor", () => {
  it("states the WORST thing that is true, in that order", () => {
    // A dashboard that leads with "protected" while four things need the user
    // is one nobody believes twice.
    expect(headlineFor(false, "capturing", 0, 0).text).toBe("Not connected to an Agent");
    expect(headlineFor(true, "offline", 0, 0).text).toBe("Nothing is being recorded");
    expect(headlineFor(true, "paused", 0, 0).text).toBe("Recording is paused");
    expect(headlineFor(true, "capturing", 2, 5).text).toBe("2 things need you now");
    expect(headlineFor(true, "capturing", 0, 3).text).toBe("3 things to watch");
    expect(headlineFor(true, "capturing", 0, 0).text).toBe("This machine is protected");
  });

  it("not connected outranks everything, including a clean count", () => {
    // Zero alerts from an Agent that is not there is not good news.
    expect(headlineFor(false, "capturing", 0, 0).tone).not.toBe("ok");
  });

  it("counts of one read as one", () => {
    expect(headlineFor(true, "capturing", 1, 0).text).toBe("1 thing needs you now");
    expect(headlineFor(true, "capturing", 0, 1).text).toBe("1 thing to watch");
  });

  it("the tone escalates with the finding", () => {
    expect(headlineFor(true, "capturing", 0, 0).tone).toBe("ok");
    expect(headlineFor(true, "capturing", 0, 1).tone).toBe("warn");
    expect(headlineFor(true, "capturing", 1, 0).tone).toBe("hot");
  });
});

describe("HomeView", () => {
  it("shows the headline and the counts", () => {
    render(<HomeView data={data({ needYou: 4, actNow: 2, watch: 2 })} onOpen={vi.fn()} />);
    expect(screen.getByTestId("home-headline").textContent).toContain("2 things need you now");
    // Scoped to the card: "4" also appears as the programs count, and a bare
    // `getByText("4")` matched both — which would have passed for a Home that
    // printed the right number in the wrong place.
    const needYou = screen.getByRole("button", { name: "Open alerts" });
    expect(needYou.textContent).toContain("4");
    expect(needYou.textContent).toContain("2 act now · 2 to watch");
  });

  it("an unknown figure is an em dash, never a zero", () => {
    // "0 places this machine talks to" is a CLAIM, and it cannot be made
    // without an Agent. The two look identical as a number and mean opposite
    // things, and only one of them is reassuring.
    render(
      <HomeView
        data={data({ connected: false, destinations: null, programs: null })}
        onOpen={vi.fn()}
      />,
    );
    expect(screen.getAllByText("—").length).toBeGreaterThanOrEqual(2);
    expect(screen.getAllByText("no Agent connected").length).toBe(2);
  });

  it("every card that has a screen behind it opens that screen", () => {
    // A figure with no way to check it is one people either over-trust or
    // ignore, and both are worse than a number you can click.
    const onOpen = vi.fn();
    render(<HomeView data={data({ needYou: 1, actNow: 1 })} onOpen={onOpen} />);
    return (async () => {
      await userEvent.click(screen.getByRole("button", { name: "Open alerts" }));
      expect(onOpen).toHaveBeenCalledWith("alerts");
      await userEvent.click(screen.getByRole("button", { name: "Open the globe" }));
      expect(onOpen).toHaveBeenCalledWith("globe");
      await userEvent.click(screen.getByRole("button", { name: "Open the services tree" }));
      expect(onOpen).toHaveBeenCalledWith("services");
    })();
  });

  it("a card with no screen behind it is not a button", () => {
    // "Sent off this machine" has nowhere to go. Rendering it as a button
    // would be a control that swallows a click.
    render(<HomeView data={data()} onOpen={vi.fn()} />);
    expect(screen.queryByRole("button", { name: /sent off/i })).toBeNull();
    expect(screen.getByText("127.0.0.1 only · no cloud model configured"))
      .toBeInTheDocument();
  });

  it("says plainly when an Agent is connected but recording nothing", () => {
    render(<HomeView data={data({ capture: "paused" })} onOpen={vi.fn()} />);
    expect(screen.getByTestId("home-headline").textContent).toContain("Recording is paused");
    expect(screen.getByText(/nothing is being recorded right now/i)).toBeInTheDocument();
  });

  it("names the flagged destinations rather than only counting them", () => {
    render(<HomeView data={data({ destinations: 9, flagged: 2 })} onOpen={vi.fn()} />);
    expect(screen.getByText("2 marked worth a look")).toBeInTheDocument();
  });
});
