// The navigation, against the design's own declaration.
//
// `design/prototype.js` line 106 is the source of truth. These tests exist so
// a screen cannot quietly drift out of the group the design put it in, and so
// a nav entry can never become a dead link.

import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { NAV, NAV_IDS, navItem, orderOf, sectionOf } from "./nav";
import { NotBuilt } from "./NotBuilt";

describe("NAV matches the design", () => {
  it("has the design's seven groups, in its order", () => {
    expect(NAV.map((g) => g.label)).toEqual([
      "Overview", "See", "Act", "Traffic", "Protect", "Learn", "Build",
    ]);
  });

  it("carries every id the prototype declares", () => {
    // Read the prototype's own NAV rather than restating it here: a test that
    // repeats the thing it checks passes when both are wrong together.
    const proto = readFileSync(join(__dirname, "..", "..", "design", "prototype.js"), "utf8");
    const line = /NAV = (\[.*?\]);/s.exec(proto);
    expect(line, "design/prototype.js must still declare NAV").toBeTruthy();

    // `[id, label, icon]` triples.
    const triples = [...line![1].matchAll(/\['([a-z]+)', '([^']+)', '([A-Za-z]+)'\]/g)];
    expect(triples.length).toBe(17);

    for (const [, id, label, icon] of triples) {
      const item = navItem(id);
      expect(item, `${id} is missing from NAV`).toBeDefined();
      expect(item!.title, `${id}'s label`).toBe(label);
      expect(item!.icon, `${id}'s icon`).toBe(icon);
    }
  });

  it("every id is unique", () => {
    expect(new Set(NAV_IDS).size).toBe(NAV_IDS.length);
  });

  it("sectionOf and orderOf agree with the groups", () => {
    expect(sectionOf("globe")).toBe("See");
    expect(sectionOf("audit")).toBe("Act");
    expect(sectionOf("canvas")).toBe("Build");
    // A view the design does not name sorts last rather than first, so a
    // mistake is visible at the bottom instead of pushing the real nav down.
    expect(sectionOf("alerts")).toBeNull();
    expect(orderOf("alerts")).toBe(999);
    expect(orderOf("home")).toBeLessThan(orderOf("globe"));
  });
});

describe("NotBuilt", () => {
  it("says what the screen is for AND what it waits on", () => {
    // The blocker is what makes this honest rather than a shrug: a user
    // reading "needs the kernel probe" knows the gap is real.
    render(
      <NotBuilt
        title="Terminal"
        icon="SquareTerminal"
        purpose="A shell the Agent watches, with every command recorded."
        blockedOn="command capture, which needs the kernel probe."
      />,
    );
    expect(screen.getByRole("heading", { name: "Terminal" })).toBeInTheDocument();
    expect(screen.getByText(/a shell the Agent watches/i)).toBeInTheDocument();
    expect(screen.getByText("This screen is not built yet.")).toBeInTheDocument();
    expect(screen.getByText(/kernel probe/)).toBeInTheDocument();
  });

  it("reads differently when only the screen is missing", () => {
    // "The data is there, the screen is not" is a much smaller gap than
    // "the machine cannot see this", and a user should be able to tell.
    render(
      <NotBuilt title="Plans" icon="ListChecks" purpose="Plan, confirm, execute." />,
    );
    expect(screen.getByText(/Nothing is missing on the machine/)).toBeInTheDocument();
  });
});
