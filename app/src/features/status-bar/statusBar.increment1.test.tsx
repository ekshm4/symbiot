// status-bar, the three behaviours increment 1 pulls: 3
// (`local_badge_truthful`), 5 (`paused_banner`) and 6
// (`theme_and_mode_toggles`).
//
// Behaviours 1, 2 and 7 are covered by `StatusBar.test.tsx` and nothing here
// changes them. This is a separate file because the increment-0 tests are a
// passing contract and merging into them would make a regression there harder
// to read.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StatusBar } from "./StatusBar";
import { PausedBanner, PAUSED_BANNER_TEXT } from "./PausedBanner";
import { LOCAL_ONLY_TEXT, LocalBadge, localBadgeMode } from "../../ui/primitives";
import { createThemeService, THEME_CYCLE } from "../../shell/ThemeService";
import { createMemorySettings, SETTING } from "../../shell/settings";
import type { AgentStatus } from "../../contracts/types";

const base: AgentStatus = {
  capture: "capturing",
  latency: { net_ms: 3, proc_ms: 1 },
  modules: [],
  dropped: 0,
  kill_switch: "off",
  active_profile: "balanced",
  version: "0.1.0",
  remote_operator_enabled: false,
  cloud_sources_enabled: false,
  deep_inspection: { enabled: false, apps: 0 },
  route_probes_enabled: false,
};

// ---------------------------------------------------------------------------
describe("local_badge_truthful (behaviour 3)", () => {
  it("promises nothing leaves the machine only when nothing does", () => {
    render(<LocalBadge cloudModels={[]} remoteAgents={[]} />);
    expect(screen.getByText(LOCAL_ONLY_TEXT)).toBeInTheDocument();
    expect(screen.getByTestId("local-badge")).toHaveAttribute("data-mode", "local");
  });

  it("STOPS promising it as soon as a cloud model is enabled", () => {
    // This is the assertion the whole behaviour exists for. A badge that keeps
    // reading "nothing leaves this machine" while a cloud model is configured
    // is worse than no badge: it is a false assurance about the one thing a
    // user cannot verify for themselves.
    render(<LocalBadge cloudModels={["claude-sonnet"]} remoteAgents={[]} />);
    expect(screen.queryByText(LOCAL_ONLY_TEXT)).toBeNull();
    const badge = screen.getByTestId("local-badge");
    expect(badge).toHaveAttribute("data-mode", "cloud");
    // And it names WHAT is on, so the user knows what to turn off.
    expect(badge.textContent).toContain("CLOUD AI");
    expect(badge.textContent).toContain("claude-sonnet");
  });

  it("stops promising it when a remote Agent is connected", () => {
    render(<LocalBadge cloudModels={[]} remoteAgents={["ek-server"]} />);
    expect(screen.queryByText(LOCAL_ONLY_TEXT)).toBeNull();
    expect(screen.getByTestId("local-badge").textContent).toContain("REMOTE AGENT");
    expect(screen.getByTestId("local-badge").textContent).toContain("ek-server");
  });

  it("names both when both are active, rather than only the first", () => {
    render(<LocalBadge cloudModels={["gpt-4o"]} remoteAgents={["ek-server"]} />);
    const text = screen.getByTestId("local-badge").textContent ?? "";
    expect(text).toContain("gpt-4o");
    expect(text).toContain("ek-server");
  });

  it("warns in amber, not in the reassuring colour", () => {
    const local = render(<LocalBadge cloudModels={[]} remoteAgents={[]} />);
    expect(local.getByTestId("local-badge").style.color).toBe("var(--ok)");
    local.unmount();

    const cloud = render(<LocalBadge cloudModels={["gpt-4o"]} remoteAgents={[]} />);
    expect(cloud.getByTestId("local-badge").style.color).toBe("var(--warn)");
  });

  it("derives the mode from the facts, with no way to pass a mode in", () => {
    expect(localBadgeMode({ cloudModels: [], remoteAgents: [] })).toBe("local");
    expect(localBadgeMode({ cloudModels: ["x"], remoteAgents: [] })).toBe("cloud");
    expect(localBadgeMode({ cloudModels: [], remoteAgents: ["y"] })).toBe("cloud");
  });

  it("in the bar, the badge follows the facts it is given", () => {
    const { rerender } = render(
      <StatusBar status={base} outbound={{ cloudModels: [], remoteAgents: [] }} />,
    );
    expect(screen.getByText(LOCAL_ONLY_TEXT)).toBeInTheDocument();

    // The same bar, one fact different. A constant would survive this.
    rerender(
      <StatusBar status={base}
                 outbound={{ cloudModels: ["claude-sonnet"], remoteAgents: [] }} />,
    );
    expect(screen.queryByText(LOCAL_ONLY_TEXT)).toBeNull();
    expect(screen.getByTestId("local-badge")).toHaveAttribute("data-mode", "cloud");
  });

  it("and draws NO badge at all when the facts were never wired", () => {
    // Absent facts must not default to "local". No badge is honest; a badge
    // that defaults to the reassuring answer is not.
    render(<StatusBar status={base} />);
    expect(screen.queryByTestId("local-badge")).toBeNull();
    expect(screen.queryByText(LOCAL_ONLY_TEXT)).toBeNull();
  });
});

// ---------------------------------------------------------------------------
describe("paused_banner (behaviour 5)", () => {
  it("shows the banner, in the spec's words, while capture is paused", () => {
    render(<PausedBanner capture="paused" />);
    expect(screen.getByTestId("paused-banner")).toBeInTheDocument();
    expect(screen.getByText(PAUSED_BANNER_TEXT)).toBeInTheDocument();
  });

  it("shows nothing while capture is running", () => {
    render(<PausedBanner capture="capturing" />);
    expect(screen.queryByTestId("paused-banner")).toBeNull();
    expect(screen.queryByText(PAUSED_BANNER_TEXT)).toBeNull();
  });

  it("shows nothing when the Agent is offline, which is a different problem", () => {
    // Telling a user capture is paused when the Agent is simply not there
    // sends them to a resume control that cannot help.
    render(<PausedBanner capture="offline" />);
    expect(screen.queryByTestId("paused-banner")).toBeNull();
  });

  it("is announced, because a data view can be scrolled past it", () => {
    render(<PausedBanner capture="paused" />);
    expect(screen.getByTestId("paused-banner")).toHaveAttribute("role", "status");
  });
});

// ---------------------------------------------------------------------------
describe("theme_and_mode_toggles (behaviour 6)", () => {
  /** A root stand-in, so a test never leaves the real document mutated. */
  const fakeRoot = () => {
    const attrs = new Map<string, string>();
    return {
      attrs,
      setAttribute: (name: string, value: string) => void attrs.set(name, value),
    };
  };

  it("cycles dark → light → system → dark", () => {
    const settings = createMemorySettings();
    const root = fakeRoot();
    const theme = createThemeService({ settings, root, prefersDark: () => false });

    expect(theme.theme()).toBe("dark");
    expect(theme.cycleTheme()).toBe("light");
    expect(theme.cycleTheme()).toBe("system");
    expect(theme.cycleTheme()).toBe("dark");
    expect(THEME_CYCLE).toEqual(["dark", "light", "system"]);
  });

  it("puts the resolved theme on the root, where tokens.css reads it", () => {
    const settings = createMemorySettings();
    const root = fakeRoot();
    // "system" with a light OS must resolve to light, not stay the word
    // "system" — tokens.css only knows data-theme="light".
    const theme = createThemeService({ settings, root, prefersDark: () => false });
    expect(root.attrs.get("data-theme")).toBe("dark");
    theme.setTheme("system");
    expect(theme.resolved()).toBe("light");
    expect(root.attrs.get("data-theme")).toBe("light");
  });

  it("follows the OS both ways while set to system", () => {
    const dark = createThemeService({
      settings: createMemorySettings({ [SETTING.theme]: "system" }),
      root: fakeRoot(), prefersDark: () => true,
    });
    expect(dark.resolved()).toBe("dark");

    const light = createThemeService({
      settings: createMemorySettings({ [SETTING.theme]: "system" }),
      root: fakeRoot(), prefersDark: () => false,
    });
    expect(light.resolved()).toBe("light");
  });

  it("persists the choice, so it survives a restart", () => {
    const settings = createMemorySettings();
    const theme = createThemeService({ settings, root: fakeRoot() });
    theme.cycleTheme();
    expect(settings.get(SETTING.theme)).toBe("light");
    expect(settings.writes).toEqual([{ key: SETTING.theme, value: "light" }]);
  });

  it("restarts the cycle on a hand-edited app.toml rather than wedging", () => {
    const settings = createMemorySettings({ [SETTING.theme]: "solarized" });
    const theme = createThemeService({ settings, root: fakeRoot() });
    expect(theme.cycleTheme()).toBe("dark");
  });

  it("writes data-motion so both reduce-motion switches can stop animation", () => {
    const settings = createMemorySettings();
    const root = fakeRoot();
    const theme = createThemeService({ settings, root });
    expect(root.attrs.get("data-motion")).toBe("on");
    theme.setMotion(false);
    expect(root.attrs.get("data-motion")).toBe("off");
  });

  it("the Pro toggle switches ui.view_mode", () => {
    const settings = createMemorySettings();
    const theme = createThemeService({ settings, root: fakeRoot() });
    expect(theme.viewMode()).toBe("simple");
    expect(theme.toggleViewMode()).toBe("pro");
    expect(settings.get(SETTING.viewMode)).toBe("pro");
    expect(theme.toggleViewMode()).toBe("simple");
  });

  it("clicking the two toggles in the bar changes each setting and only it", async () => {
    const settings = createMemorySettings();
    const theme = createThemeService({ settings, root: fakeRoot(),
                                       prefersDark: () => true });
    render(<StatusBar status={base} theme={theme} />);

    const themeButton = screen.getByRole("button", { name: "Switch theme to light" });
    await userEvent.click(themeButton);
    expect(theme.theme()).toBe("light");
    // The theme button must not touch the view mode, and the bar must now
    // offer the NEXT step of the cycle rather than repeating itself.
    expect(theme.viewMode()).toBe("simple");
    expect(screen.getByTestId("theme-toggle")).toHaveAttribute("data-theme-pref", "light");
    expect(screen.getByRole("button", {
      name: "Switch theme to follow the system",
    })).toBeInTheDocument();

    const pro = screen.getByRole("switch", { name: "Pro view" });
    expect(pro).toHaveAttribute("aria-checked", "false");
    await userEvent.click(pro);
    expect(theme.viewMode()).toBe("pro");
    expect(screen.getByRole("switch", { name: "Pro view" }))
      .toHaveAttribute("aria-checked", "true");
    // And the Pro toggle must not have moved the theme on.
    expect(theme.theme()).toBe("light");
  });

  it("shows no toggles when the bar has no ThemeService", () => {
    render(<StatusBar status={base} />);
    expect(screen.queryByTestId("toggles")).toBeNull();
    expect(screen.queryByRole("switch", { name: "Pro view" })).toBeNull();
  });

  it("reflects a change made from somewhere else, such as a settings screen", async () => {
    const settings = createMemorySettings();
    const theme = createThemeService({ settings, root: fakeRoot() });
    render(<StatusBar status={base} theme={theme} />);
    expect(screen.getByTestId("theme-toggle")).toHaveAttribute("data-theme-pref", "dark");

    // Nobody clicked the bar; the service changed underneath it.
    await userEvent.click(screen.getByRole("switch", { name: "Pro view" }));
    theme.setTheme("light");
    await vi.waitFor(() => {
      expect(screen.getByTestId("theme-toggle"))
        .toHaveAttribute("data-theme-pref", "light");
    });
  });
});
