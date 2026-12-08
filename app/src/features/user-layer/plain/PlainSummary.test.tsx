// plain-summaries behaviours 1-4, through the component every view renders
// event text with.

import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { PlainSummary } from "./PlainSummary";
import type { SymbiotEvent } from "../../../contracts/types";

const NOW = Date.parse("2026-10-05T12:00:00.000000Z");

function ev(over: Partial<SymbiotEvent> = {}): SymbiotEvent {
  return {
    schema: { version: "1.0" },
    "@timestamp": "2026-10-05T11:58:00.000000Z",
    event: {
      id: "01J2Z7Q9M3K8X4R2T6V0B5N1CH", ingested: "2026-10-05T11:58:00.002000Z",
      kind: "event", category: "network", type: "connection", action: "connect",
      outcome: "success", module: "capture.network", sequence: 7,
    },
    agent: { id: "a", version: "0.1.0" },
    host: { hostname: "ek-laptop" },
    symbiot: { redactions: [] },
    process: { pid: 3990, name: "chrome", executable: "/usr/lib/chromium/chrome" },
    destination: {
      ip: "91.207.4.18", port: 4242,
      geo: { city_name: "Sofia", country_iso_code: "BG" },
    },
    ...over,
  };
}

describe("friendly_process_names", () => {
  it("shows the desktop-entry name, not the captured one", () => {
    render(<PlainSummary event={ev()} apps={{ chrome: "Chrome" }} nowMs={NOW} />);
    expect(screen.getByTestId("plain-program").textContent).toBe("Chrome");
  });

  it("keeps the raw name out of Simple view and puts it in Pro", () => {
    const { container, unmount } = render(
      <PlainSummary event={ev()} apps={{ chrome: "Chrome" }} nowMs={NOW} />,
    );
    // The executable path is the detail Simple view exists to leave out; if it
    // leaked here, "friendly" would mean nothing.
    expect(container.textContent).not.toContain("/usr/lib/chromium/chrome");
    expect(screen.queryByTestId("plain-technical")).toBeNull();
    unmount();

    render(<PlainSummary event={ev()} apps={{ chrome: "Chrome" }} nowMs={NOW} view="pro" />);
    expect(screen.getByTestId("plain-technical").textContent)
      .toContain("/usr/lib/chromium/chrome (pid 3990)");
  });

  it("shows an unrecognised program exactly as captured", () => {
    render(
      <PlainSummary
        event={ev({ process: { pid: 3990, name: ".sysupd", executable: "/tmp/.sysupd" } })}
        apps={{ chrome: "Chrome" }}
        nowMs={NOW}
      />,
    );
    expect(screen.getByTestId("plain-program").textContent).toBe(".sysupd");
  });
});

describe("friendly_destinations", () => {
  it("names the place and keeps the address out of the plain line", () => {
    const { container } = render(<PlainSummary event={ev()} nowMs={NOW} />);
    expect(screen.getByTestId("plain-destination").textContent)
      .toBe("a server in Sofia, Bulgaria");
    expect(container.textContent).not.toContain("91.207.4.18");
  });

  it("puts the address in the technical line in Pro", () => {
    render(<PlainSummary event={ev()} nowMs={NOW} view="pro" />);
    expect(screen.getByTestId("plain-technical").textContent).toContain("91.207.4.18:4242");
  });

  it("says 'an unknown server' when there is no geo, and names no place", () => {
    const { container } = render(
      <PlainSummary event={ev({ destination: { ip: "91.207.4.18", port: 4242 } })} nowMs={NOW} />,
    );
    expect(screen.getByTestId("plain-destination").textContent).toBe("an unknown server");
    expect(container.textContent).not.toContain("Sofia");
    expect(container.textContent).not.toContain("Bulgaria");
  });

  it("renders no destination at all for an event that has none", () => {
    render(
      <PlainSummary
        event={ev({ destination: undefined, event: { ...ev().event, category: "process" } })}
        nowMs={NOW}
      />,
    );
    // A process start has no destination; inventing "an unknown server" for it
    // would read as a network event that never happened.
    expect(screen.queryByTestId("plain-destination")).toBeNull();
  });
});

describe("relative_times", () => {
  it("shows the relative time, with the exact time on hover", () => {
    render(<PlainSummary event={ev()} nowMs={NOW} />);
    const time = screen.getByTestId("plain-time");
    expect(time.textContent).toBe("2 min ago");
    expect(time).toHaveAttribute("title", "2026-10-05 11:58:00 UTC");
    // The exact time must not be in the Simple line's text, or there would be
    // no reason for the hover.
    expect(time.textContent).not.toContain("11:58:00");
  });

  it("shows the exact time as text in Pro", () => {
    render(<PlainSummary event={ev()} nowMs={NOW} view="pro" />);
    expect(screen.getByTestId("plain-technical").textContent)
      .toContain("2026-10-05 11:58:00 UTC");
  });

  it("moves the relative time as the clock moves", () => {
    const { unmount } = render(<PlainSummary event={ev()} nowMs={NOW} />);
    expect(screen.getByTestId("plain-time").textContent).toBe("2 min ago");
    unmount();
    render(<PlainSummary event={ev()} nowMs={NOW + 3 * 3600_000} />);
    expect(screen.getByTestId("plain-time").textContent).toBe("3 hours ago");
  });
});

describe("unknown_fallbacks", () => {
  it("names an absent program and server rather than leaving a gap", () => {
    render(
      <PlainSummary
        event={ev({ process: undefined, destination: { port: 4242 } })}
        nowMs={NOW}
      />,
    );
    expect(screen.getByTestId("plain-program").textContent).toBe("an unknown program");
    expect(screen.getByTestId("plain-destination").textContent).toBe("an unknown server");
  });

  it("renders a template's `unknown` token as a sentence, not as the token", () => {
    const { container } = render(
      <PlainSummary
        event={ev()}
        nowMs={NOW}
        sentence="unknown is sending data to a server in Bulgaria."
      />,
    );
    expect(screen.getByTestId("plain-sentence").textContent).toBe(
      "An unknown program is sending data to a server in Bulgaria.",
    );
    // rule-format §5 leaves the bare word behind; showing it unqualified is
    // the bug. "an unknown program" is the fix, so only an "unknown" with no
    // article in front of it counts as a failure.
    expect(container.textContent).not.toMatch(/(?<!\b(?:an|the|An|The) )\bunknown\b/);
  });

  it("leaves a sentence that needs no fallback exactly as the rule wrote it", () => {
    render(
      <PlainSummary event={ev()} nowMs={NOW}
                    sentence="Chrome is sending data to a server in Bulgaria." />,
    );
    expect(screen.getByTestId("plain-sentence").textContent).toBe(
      "Chrome is sending data to a server in Bulgaria.",
    );
  });

  it("renders captured content as text, never as markup (P5)", () => {
    const { container } = render(
      <PlainSummary
        event={ev({ process: { pid: 1, name: "<img src=x onerror=alert(1)>" } })}
        nowMs={NOW}
        sentence="<b>unknown</b> ran."
      />,
    );
    // A captured program name is data. If any of it became an element, event
    // content would be executing in the webview.
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("b")).toBeNull();
    expect(screen.getByTestId("plain-program").textContent).toBe("<img src=x onerror=alert(1)>");
  });
});
