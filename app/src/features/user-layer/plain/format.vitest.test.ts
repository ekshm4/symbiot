// plain-summaries behaviour 5 — "helpers are pure functions with unit tests
// covering every alert category".

import { describe, it, expect } from "vitest";
import { ALERT_CATEGORIES } from "../types";
import {
  exactTime, fillUnknowns, friendlyDestination, friendlyProcessName,
  orUnknown, plainCategory, relativeTime, technicalDestination,
  technicalProcess, unknownThing,
} from "./format";

const T0 = Date.parse("2026-10-05T12:00:00.000000Z");

describe("helpers_pure", () => {
  it("has plain wording for every category alert-schema freezes", () => {
    expect(ALERT_CATEGORIES).toHaveLength(14);
    for (const category of ALERT_CATEGORIES) {
      const plain = plainCategory(category);
      // A phrase, not a relabelled enum: every one of the 14 must be rewritten
      // into something a non-coder reads, so none may come back as its own key
      // and none may be a single bare word.
      expect(plain).not.toBe(category);
      expect(plain.split(" ").length).toBeGreaterThan(2);
    }
  });

  it("uses the guide's own word swaps for the jargon it names", () => {
    // `plain-language-guide.md` "Word swaps" is the source for these four; if
    // the table and this helper drift apart the guide stops being the contract.
    expect(plainCategory("exfiltration")).toBe("sending your data out");
    expect(plainCategory("c2")).toBe("checking in with a remote controller");
    expect(plainCategory("persistence")).toBe("set itself up to run again later");
    expect(plainCategory("privilege")).toBe("tried to get admin powers");
  });

  it("refuses a category it has no wording for instead of echoing jargon", () => {
    // A silent fall-through to the raw value is the failure this guards: it
    // would put "beaconing" in front of the person the spec exists to protect.
    expect(() => plainCategory("beaconing")).toThrow(/no plain wording/);
  });

  it("returns the same answer for the same input, with no hidden clock", () => {
    // `relativeTime` takes `nowMs`, so a fixed pair must give a fixed answer
    // however long the suite has been running. If it ever read Date.now(),
    // these two calls would disagree with the asserted value.
    const iso = "2026-10-05T11:58:00.000000Z";
    expect(relativeTime(iso, T0)).toBe("2 min ago");
    expect(relativeTime(iso, T0)).toBe("2 min ago");
    // A `now` decades from the real clock still has to be honoured.
    expect(relativeTime(iso, Date.parse("2056-10-05T12:00:00Z"))).toBe("10958 days ago");
  });

  it("does not mutate the objects it is given", () => {
    const dest = { ip: "91.207.4.18", port: 4242, geo: { city_name: "Sofia", country_iso_code: "BG" } };
    const before = JSON.stringify(dest);
    friendlyDestination(dest);
    technicalDestination(dest);
    expect(JSON.stringify(dest)).toBe(before);

    const apps = { chrome: "Chrome" };
    friendlyProcessName("firefox", apps);
    expect(Object.keys(apps)).toEqual(["chrome"]);
  });
});

describe("relativeTime (behaviour 3)", () => {
  const at = (iso: string) => relativeTime(iso, T0);

  it("names each bucket", () => {
    expect(at("2026-10-05T11:59:40.000000Z")).toBe("just now");
    expect(at("2026-10-05T11:58:50.000000Z")).toBe("1 min ago");
    expect(at("2026-10-05T11:30:00.000000Z")).toBe("30 min ago");
    expect(at("2026-10-05T10:30:00.000000Z")).toBe("1 hour ago");
    expect(at("2026-10-05T04:00:00.000000Z")).toBe("8 hours ago");
    expect(at("2026-10-04T10:00:00.000000Z")).toBe("yesterday");
    expect(at("2026-10-01T10:00:00.000000Z")).toBe("4 days ago");
  });

  it("reads a skewed future timestamp as 'just now', never 'in 3 minutes'", () => {
    expect(at("2026-10-05T12:03:00.000000Z")).toBe("just now");
  });

  it("falls back to behaviour 4's wording for an unparseable timestamp", () => {
    expect(at("not-a-time")).toBe("an unknown time");
    expect(exactTime("not-a-time")).toBe("an unknown time");
  });
});

describe("exactTime (behaviour 3)", () => {
  it("shows UTC, labelled, so it agrees with the Agent's own logs", () => {
    expect(exactTime("2026-10-05T08:15:42.123456Z")).toBe("2026-10-05 08:15:42 UTC");
  });
});

describe("friendlyProcessName (behaviour 1)", () => {
  it("uses the desktop-entry name when there is one", () => {
    expect(friendlyProcessName("chrome", { chrome: "Chrome" })).toBe("Chrome");
    expect(friendlyProcessName("/usr/lib/chromium/chrome", { chrome: "Chrome" })).toBe("Chrome");
  });

  it("keeps an unknown name exactly as captured", () => {
    // ".Sysupd" would read as something the user installed on purpose.
    expect(friendlyProcessName(".sysupd", { chrome: "Chrome" })).toBe(".sysupd");
  });

  it("falls back to behaviour 4's wording when there is no name at all", () => {
    expect(friendlyProcessName(undefined)).toBe("an unknown program");
    expect(friendlyProcessName("")).toBe("an unknown program");
    expect(friendlyProcessName("unknown")).toBe("an unknown program");
  });
});

describe("technicalProcess (behaviour 1, Pro)", () => {
  it("states the executable and pid exactly", () => {
    expect(technicalProcess({ executable: "/tmp/.sysupd", pid: 3990 })).toBe("/tmp/.sysupd (pid 3990)");
    expect(technicalProcess({ name: "cron" })).toBe("cron");
    expect(technicalProcess()).toBe("");
  });
});

describe("friendlyDestination (behaviour 2)", () => {
  it("names the city and country when geo is present", () => {
    expect(
      friendlyDestination({ ip: "91.207.4.18", geo: { city_name: "Sofia", country_iso_code: "BG" } }),
    ).toBe("a server in Sofia, Bulgaria");
  });

  it("drops the part it does not have", () => {
    expect(friendlyDestination({ geo: { country_iso_code: "BG" } })).toBe("a server in Bulgaria");
    expect(friendlyDestination({ geo: { city_name: "Sofia" } })).toBe("a server in Sofia");
  });

  it("says 'an unknown server' rather than inventing a place", () => {
    expect(friendlyDestination({ ip: "91.207.4.18" })).toBe("an unknown server");
    expect(friendlyDestination()).toBe("an unknown server");
    // An ISO code the runtime does not know must not be shown as a country.
    expect(friendlyDestination({ geo: { country_iso_code: "ZZ" } })).toBe("an unknown server");
  });

  it("never puts the IP in the plain wording (guide rule 3)", () => {
    const plain = friendlyDestination({
      ip: "91.207.4.18", port: 4242, geo: { city_name: "Sofia", country_iso_code: "BG" },
    });
    expect(plain).not.toContain("91.207.4.18");
    expect(technicalDestination({ ip: "91.207.4.18", port: 4242 })).toBe("91.207.4.18:4242");
  });
});

describe("fillUnknowns and orUnknown (behaviour 4)", () => {
  it("turns a bare template token into a grammatical phrase", () => {
    expect(fillUnknowns("unknown sent data to a server in Bulgaria.")).toBe(
      "An unknown program sent data to a server in Bulgaria.",
    );
    expect(fillUnknowns("Chrome connected to unknown.", "server")).toBe(
      "Chrome connected to an unknown server.",
    );
  });

  it("leaves wording the rule author already spelled out alone", () => {
    expect(fillUnknowns("An unknown program ran.")).toBe("An unknown program ran.");
    expect(fillUnknowns("the unknown program ran.")).toBe("the unknown program ran.");
  });

  it("does not say the noun twice", () => {
    expect(fillUnknowns("unknown program ran.")).toBe("An unknown program ran.");
  });

  it("capitalises only at a sentence start", () => {
    expect(fillUnknowns("It ran. unknown then exited.")).toBe(
      "It ran. An unknown program then exited.",
    );
    expect(fillUnknowns("A file called unknown was opened.", "file")).toBe(
      "A file called an unknown file was opened.",
    );
  });

  it("leaves a sentence with no token untouched", () => {
    const clean = "Chrome connected to a server in Sofia, Bulgaria.";
    expect(fillUnknowns(clean)).toBe(clean);
  });

  it("treats a present value as present and absence as behaviour 4", () => {
    expect(orUnknown("cron", "program")).toBe("cron");
    expect(orUnknown("  ", "program")).toBe("an unknown program");
    expect(orUnknown(null, "device")).toBe("an unknown device");
    expect(unknownThing("destination")).toBe("an unknown destination");
  });
});
