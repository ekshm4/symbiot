// onboarding behaviours 1, 2, 3, 5 and 6.
//
// (Behaviour 4's `step_first_checks` needs `config_check.get_score` and
// `secret_scan.list_findings`, which no module provides yet.)

import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  HERO_SUBTITLE, HERO_TITLE, NO_MODEL_TEXT, Onboarding,
  SETTINGS_KEY_COMPLETED, SETTINGS_KEY_MODE, shouldShowOnboarding,
  type AgentPresence,
} from "./Onboarding";
import type { AgentStatus } from "../../../contracts/types";
import type { SettingsLike } from "../types";

function fakeSettings(initial: Record<string, unknown> = {}) {
  const values = { ...initial };
  const store: SettingsLike & { values: Record<string, unknown> } = {
    values,
    get: <T,>(key: string) => values[key] as T | undefined,
    set: (key, value) => {
      values[key] = value;
    },
  };
  return store;
}

const STATUS: AgentStatus = {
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

const PROTECTING: AgentPresence = { kind: "protecting", status: STATUS };

describe("step_agent_status", () => {
  it("says the machine is protected when the Agent answered", () => {
    render(<Onboarding presence={PROTECTING} settings={fakeSettings()} />);
    expect(screen.getByTestId("step-agent").textContent).toContain("PROTECTING THIS MACHINE");
    expect(screen.getByTestId("agent-detail").textContent).toContain("0.1.0");
    expect(screen.getByTestId("agent-detail").textContent).toContain("capturing");
    // And it must not be telling the user to install something they have.
    expect(screen.queryByTestId("install-command")).toBeNull();
    expect(screen.queryByTestId("permission-command")).toBeNull();
  });

  it("gives the install command when the Agent is not installed", () => {
    render(<Onboarding presence={{ kind: "not-installed" }} settings={fakeSettings()} />);
    const step = screen.getByTestId("step-agent");
    expect(step.textContent).toContain("NOT INSTALLED");
    // "Install the agent" is not an instruction; a command is.
    expect(screen.getByTestId("install-command").textContent).toContain("apt install");
    expect(step.textContent).not.toContain("PROTECTING THIS MACHINE");
  });

  it("gives the permission fix, and says what failed", () => {
    render(
      <Onboarding
        presence={{ kind: "permission-denied", detail: "socket /run/symbiot.sock: EACCES" }}
        settings={fakeSettings()}
      />,
    );
    expect(screen.getByTestId("step-agent").textContent).toContain("PERMISSION NEEDED");
    // D-071 / local-socket-server behaviour 2: group membership is the fix.
    expect(screen.getByTestId("permission-command").textContent).toContain("usermod -aG symbiot");
    expect(screen.getByTestId("permission-detail").textContent).toContain("EACCES");
    expect(screen.queryByTestId("install-command")).toBeNull();
  });

  it("never blocks: the flow moves on whatever the Agent said", async () => {
    render(<Onboarding presence={{ kind: "not-installed" }} settings={fakeSettings()} />);
    // P12: zero setup required. A missing Agent must not be a dead end.
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    expect(screen.getByTestId("step-mode")).toBeInTheDocument();
  });
});

describe("step_mode", () => {
  async function toModeStep(settings: SettingsLike) {
    render(<Onboarding presence={PROTECTING} settings={settings} />);
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  }

  it("offers Simple and Pro, each with one sentence", async () => {
    await toModeStep(fakeSettings());
    expect(screen.getByTestId("mode-simple").textContent).toContain("Simple");
    expect(screen.getByTestId("mode-simple").textContent).toContain(
      "Plain summaries and one safe button per alert.",
    );
    expect(screen.getByTestId("mode-pro").textContent).toContain("Pro");
    expect(screen.getByTestId("mode-pro").textContent).toContain("raw fields, pids and exact times");
  });

  it("defaults to Simple", async () => {
    await toModeStep(fakeSettings());
    expect(screen.getByTestId("mode-simple")).toHaveAttribute("aria-checked", "true");
    expect(screen.getByTestId("mode-pro")).toHaveAttribute("aria-checked", "false");
  });

  it("records the mode the user picked, and only on completion", async () => {
    const settings = fakeSettings();
    await toModeStep(settings);
    await userEvent.click(screen.getByTestId("mode-pro"));
    expect(screen.getByTestId("mode-pro")).toHaveAttribute("aria-checked", "true");
    expect(screen.getByTestId("mode-simple")).toHaveAttribute("aria-checked", "false");
    // Not written yet: a half-finished flow must not change how the App looks.
    expect(settings.values[SETTINGS_KEY_MODE]).toBeUndefined();

    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    await userEvent.click(screen.getByRole("button", { name: "Done" }));
    expect(settings.values[SETTINGS_KEY_MODE]).toBe("pro");
  });

  it("starts from the mode already in settings", async () => {
    await toModeStep(fakeSettings({ [SETTINGS_KEY_MODE]: "pro" }));
    expect(screen.getByTestId("mode-pro")).toHaveAttribute("aria-checked", "true");
  });
});

describe("step_ai_optional", () => {
  async function toAiStep(onOpenModelSettings?: () => void) {
    render(
      <Onboarding
        presence={PROTECTING}
        settings={fakeSettings()}
        onOpenModelSettings={onOpenModelSettings}
      />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  }

  it("offers a model and a way out of it", async () => {
    await toAiStep(() => {});
    expect(screen.getByTestId("ai-offer").textContent).toContain("works without");
    expect(screen.getByRole("button", { name: "Add a model" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Skip for now" })).toBeInTheDocument();
  });

  it("opens model settings rather than adding a model here", async () => {
    const onOpenModelSettings = vi.fn();
    await toAiStep(onOpenModelSettings);
    await userEvent.click(screen.getByRole("button", { name: "Add a model" }));
    // Webview code never holds a key (app-feature-interface §6.3), so this
    // step can only navigate.
    expect(onOpenModelSettings).toHaveBeenCalledTimes(1);
  });

  it("says what skipping costs, in the shell's own words", async () => {
    await toAiStep();
    expect(screen.queryByTestId("ai-skipped")).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Skip for now" }));

    expect(screen.getByTestId("ai-skipped").textContent).toContain(NO_MODEL_TEXT);
    expect(NO_MODEL_TEXT).toBe(
      "No AI model added yet. Symbiot works without one — add a model anytime in Settings → AI.",
    );
    expect(screen.queryByTestId("ai-offer")).toBeNull();
  });

  it("still completes after skipping the model (D-013)", async () => {
    const settings = fakeSettings();
    render(<Onboarding presence={PROTECTING} settings={settings} />);
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    await userEvent.click(screen.getByRole("button", { name: "Skip for now" }));
    await userEvent.click(screen.getByRole("button", { name: "Done" }));
    expect(settings.values[SETTINGS_KEY_COMPLETED]).toBe(true);
  });
});

describe("skippable_once", () => {
  it("offers Skip setup on every step", async () => {
    render(<Onboarding presence={PROTECTING} settings={fakeSettings()} />);
    for (const step of ["agent", "mode"]) {
      expect(screen.getByTestId("onboarding")).toHaveAttribute("data-step", step);
      expect(screen.getByRole("button", { name: "Skip setup" })).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    }
    expect(screen.getByTestId("onboarding")).toHaveAttribute("data-step", "ai");
    expect(screen.getByRole("button", { name: "Skip setup" })).toBeInTheDocument();
  });

  it("sets onboarding.completed when skipped from the first step", async () => {
    const settings = fakeSettings();
    const onDone = vi.fn();
    render(<Onboarding presence={PROTECTING} settings={settings} onDone={onDone} />);
    expect(settings.values[SETTINGS_KEY_COMPLETED]).toBeUndefined();

    await userEvent.click(screen.getByRole("button", { name: "Skip setup" }));
    // If skipping did not set the flag, the flow would come back next launch —
    // which is exactly what "skipped" means it must not do.
    expect(settings.values[SETTINGS_KEY_COMPLETED]).toBe(true);
    expect(onDone).toHaveBeenCalledTimes(1);
  });

  it("is not shown again once completed", () => {
    expect(shouldShowOnboarding(fakeSettings())).toBe(true);
    expect(shouldShowOnboarding(fakeSettings({ [SETTINGS_KEY_COMPLETED]: true }))).toBe(false);
    // A reset from settings brings it back.
    expect(shouldShowOnboarding(fakeSettings({ [SETTINGS_KEY_COMPLETED]: false }))).toBe(true);
  });

  it("decides before rendering, not with an effect afterwards", () => {
    // A flow that flashes once and then hides itself has still been shown.
    const settings = fakeSettings({ [SETTINGS_KEY_COMPLETED]: true });
    if (shouldShowOnboarding(settings)) {
      render(<Onboarding presence={PROTECTING} settings={settings} />);
    }
    expect(screen.queryByTestId("onboarding")).toBeNull();
  });
});

describe("hero_copy", () => {
  it("reads exactly what the spec and the vision say", () => {
    render(<Onboarding presence={PROTECTING} settings={fakeSettings()} />);
    expect(screen.getByTestId("hero-title").textContent).toBe("See everything. Share nothing.");
    expect(screen.getByTestId("hero-subtitle").textContent).toBe(
      "every event captured, labeled and learned — without leaving this machine.",
    );
    expect(HERO_TITLE).toBe("See everything. Share nothing.");
    expect(HERO_SUBTITLE).toBe(
      "every event captured, labeled and learned — without leaving this machine.",
    );
  });

  it("keeps the hero on every step", async () => {
    render(<Onboarding presence={PROTECTING} settings={fakeSettings()} />);
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    expect(screen.getByTestId("hero-title").textContent).toBe(HERO_TITLE);
    await userEvent.click(screen.getByRole("button", { name: "Continue" }));
    expect(screen.getByTestId("hero-title").textContent).toBe(HERO_TITLE);
  });
});
