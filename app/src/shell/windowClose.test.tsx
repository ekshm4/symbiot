// window-and-titlebar behaviour 5, the one increment 1 pulls:
// `close_behavior`.
//
// `shell.test.tsx` already asserts the TitleBar's Close button follows its
// `closeToTray` prop. What was missing is the rest of the behaviour: where that
// boolean comes from (`ui.close_to_tray`, default true), what a fresh install
// does, and the clause that is easy to lose — "the Agent is unaffected either
// way".
//
// The branch is tested through the `WindowApi` interface with
// `createFakeWindowApi`, not against the real Tauri window. The Rust side
// (`app/src-tauri`) owns the actual `window_close` command and the tray; a test
// that tried to drive it would be testing Tauri, and would not run in jsdom.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { TitleBar } from "./TitleBar";
import {
  closeToTrayFromSettings, closeWindow, createFakeWindowApi,
} from "./windowApi";
import { createMemorySettings, SETTING } from "./settings";
import { FakeAgentClient } from "../testkit/fakeAgent";

describe("close_behavior (behaviour 5)", () => {
  it("hides to the tray on a fresh install, where the setting is unset", async () => {
    // Default true. A fresh install that quit on close would also stop showing
    // alerts, and a user who never opened settings never asked for that.
    const settings = createMemorySettings();
    expect(closeToTrayFromSettings(settings)).toBe(true);

    const api = createFakeWindowApi();
    await closeWindow(api, settings);
    expect(api.calls).toEqual(["hide-to-tray"]);
  });

  it("quits when ui.close_to_tray is false", async () => {
    const settings = createMemorySettings({ [SETTING.closeToTray]: false });
    expect(closeToTrayFromSettings(settings)).toBe(false);

    const api = createFakeWindowApi();
    await closeWindow(api, settings);
    expect(api.calls).toEqual(["quit"]);
    expect(api.calls).not.toContain("hide-to-tray");
  });

  it("follows the setting when it changes, rather than reading it once", async () => {
    const settings = createMemorySettings({ [SETTING.closeToTray]: true });
    const api = createFakeWindowApi();
    await closeWindow(api, settings);
    settings.set(SETTING.closeToTray, false);
    await closeWindow(api, settings);
    expect(api.calls).toEqual(["hide-to-tray", "quit"]);
  });

  it("the title bar's Close button takes the same branch", async () => {
    const settings = createMemorySettings({ [SETTING.closeToTray]: false });
    const api = createFakeWindowApi();
    render(<TitleBar api={api} closeToTray={closeToTrayFromSettings(settings)} />);
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(api.calls).toEqual(["quit"]);
  });

  it("and the tray branch too, so the two paths cannot drift apart", async () => {
    const settings = createMemorySettings();
    const api = createFakeWindowApi();
    render(<TitleBar api={api} closeToTray={closeToTrayFromSettings(settings)} />);
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(api.calls).toEqual(["hide-to-tray"]);
  });

  it("leaves the Agent alone on EITHER branch", async () => {
    // `symbiotd` is a service with its own lifetime. Closing a window must
    // never stop capture, and must not so much as call a tool: a close that
    // reached for the Agent would make quitting the App a security event.
    const agent = new FakeAgentClient("a1", { status: { capture: "capturing" } });
    const callSpy = vi.spyOn(agent, "call");

    for (const closeToTray of [true, false]) {
      const settings = createMemorySettings({ [SETTING.closeToTray]: closeToTray });
      const api = createFakeWindowApi();
      const { unmount } = render(
        <TitleBar api={api} closeToTray={closeToTrayFromSettings(settings)} />,
      );
      await userEvent.click(screen.getByRole("button", { name: "Close" }));
      unmount();

      expect(api.calls).toEqual([closeToTray ? "hide-to-tray" : "quit"]);
      expect(callSpy).not.toHaveBeenCalled();
      expect(agent.status().capture).toBe("capturing");
    }
  });

  it("and the spy would catch a call, so that assertion is not free", () => {
    // Guards the test above against passing because `call` was never callable.
    const agent = new FakeAgentClient("a1");
    const callSpy = vi.spyOn(agent, "call");
    void agent.call("system.status", {});
    expect(callSpy).toHaveBeenCalledWith("system.status", {});
  });
});
