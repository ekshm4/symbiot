// Settings — the screen that decides whether anything leaves this machine.
//
// Most of these are about one promise each: a key that is never written down,
// an address that cannot be plain HTTP off this machine, an import that cannot
// smuggle a field in, and a switch whose consequence is stated before it is
// flipped.

import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { SettingsView } from "./SettingsView";
import {
  aiDefaults, assistantLabel, clearCredentials, exportAi, getCredential,
  isLocalHost, loadAi, normalizeUrl, saveAi, setCredential, staysOnThisMachine,
  validateAi,
} from "./ai";
import type { AiSettings } from "./ai";
import { createMemorySettings } from "../../shell/settings";

const HOSTED: AiSettings = {
  version: 1, enabled: true, endpointId: "h", model: "claude-opus-5",
  includeContext: false, timeoutSec: 60,
  endpoints: [{ id: "h", name: "Anthropic", kind: "anthropic",
                url: "https://api.anthropic.com/v1", models: [] }],
};

beforeEach(() => clearCredentials());

describe("addresses", () => {
  it("knows this machine and a private LAN from the rest of the internet", () => {
    for (const h of ["127.0.0.1", "localhost", "192.168.1.23", "10.0.0.5",
                     "172.16.3.4", "169.254.1.1", "::1", "fd00::1", "nas.local"]) {
      expect(isLocalHost(h), h).toBe(true);
    }
    for (const h of ["api.openai.com", "8.8.8.8", "172.32.0.1", "2606:4700::1"]) {
      expect(isLocalHost(h), h).toBe(false);
    }
  });

  it("refuses plain HTTP to anywhere but this machine or its LAN", () => {
    // The question, the context and the API key would all be readable on the
    // way there.
    expect(() => normalizeUrl("http://api.openai.com/v1")).toThrow(/must be HTTPS/);
    expect(normalizeUrl("http://192.168.1.23:11434")).toBe("http://192.168.1.23:11434");
    expect(normalizeUrl("192.168.1.23:11434")).toBe("http://192.168.1.23:11434");
  });

  it("refuses an address carrying credentials or a query", () => {
    expect(() => normalizeUrl("https://user:pw@example.com")).toThrow(/credentials/);
    expect(() => normalizeUrl("https://example.com/v1?key=abc")).toThrow(/query/);
  });
});

describe("API keys", () => {
  it("are held for the session and never written to the store", () => {
    const store = createMemorySettings();
    setCredential("h", "sk-secret");
    saveAi(store, HOSTED);
    expect(getCredential("h")).toBe("sk-secret");
    expect(JSON.stringify(store.writes)).not.toContain("sk-secret");
  });

  it("are not in an export", () => {
    // An export is a file people mail to themselves.
    setCredential("h", "sk-secret");
    expect(exportAi(HOSTED)).not.toContain("sk-secret");
  });
});

describe("validateAi", () => {
  it("drops anything the type does not name", () => {
    // An imported file is untrusted input (P5). Spreading it would store
    // whatever it carried, including an `apiKey`.
    const out = validateAi({ ...aiDefaults(), apiKey: "sk-leak", nonsense: 1 } as never);
    expect(JSON.stringify(out)).not.toContain("sk-leak");
  });

  it("refuses to be enabled with no model chosen", () => {
    expect(() => validateAi({ ...aiDefaults(), enabled: true })).toThrow(/before turning/);
  });

  it("a damaged stored blob falls back to the defaults rather than throwing", () => {
    const store = createMemorySettings({ "ai.assistant": { version: 9 } });
    expect(loadAi(store)).toEqual(aiDefaults());
  });
});

describe("what the status bar may claim", () => {
  it("a hosted model makes 'nothing leaves this machine' false", () => {
    expect(staysOnThisMachine(HOSTED)).toBe(false);
    expect(assistantLabel(HOSTED)).toBe("HOSTED · claude-opus-5");
  });

  it("a model on this machine does not", () => {
    const local: AiSettings = {
      ...aiDefaults(), enabled: true, model: "llama3.1",
    };
    expect(staysOnThisMachine(local)).toBe(true);
    expect(assistantLabel(local)).toBe("LOCAL · llama3.1");
  });

  it("off is always local, whatever is configured", () => {
    expect(staysOnThisMachine({ ...HOSTED, enabled: false })).toBe(true);
  });
});

describe("SettingsView", () => {
  const view = (ai: AiSettings, onAi = vi.fn(() => true)) => {
    render(
      <SettingsView
        ai={ai}
        onAi={onAi}
        appearance={{ theme: "dark", viewMode: "simple", motion: true }}
        onAppearance={vi.fn()}
        discover={async () => ["llama3.1", "qwen2.5"]}
      />,
    );
    return onAi;
  };

  it("states the consequence of a hosted model next to the switch", async () => {
    view(HOSTED);
    await userEvent.click(screen.getByTestId("settings-tab-model"));
    expect(screen.getByTestId("assistant-consequence").textContent)
      .toMatch(/NOT this machine/);
  });

  it("says nothing is sent while the assistant is off", async () => {
    view({ ...HOSTED, enabled: false });
    await userEvent.click(screen.getByTestId("settings-tab-model"));
    expect(screen.getByTestId("assistant-consequence").textContent)
      .toMatch(/Nothing is sent anywhere/);
  });

  it("marks a hosted endpoint as leaving the machine", async () => {
    view(HOSTED);
    await userEvent.click(screen.getByTestId("settings-tab-endpoints"));
    expect(screen.getByTestId("endpoint-where-h").textContent)
      .toMatch(/questions would leave this machine/);
  });

  it("reports a refused address instead of saving it", async () => {
    view(aiDefaults());
    await userEvent.click(screen.getByTestId("settings-tab-endpoints"));
    await userEvent.click(screen.getByText("Add an endpoint"));
    await userEvent.type(screen.getByTestId("endpoint-name"), "Somewhere");
    await userEvent.type(screen.getByTestId("endpoint-url"), "http://api.example.com");
    await userEvent.click(screen.getByText("Save endpoint"));
    expect(screen.getByTestId("settings-error").textContent).toMatch(/must be HTTPS/);
  });

  it("finding models asks the endpoint and keeps what it answered", async () => {
    const onAi = view(aiDefaults());
    await userEvent.click(screen.getByTestId("settings-tab-endpoints"));
    await userEvent.click(screen.getByText("Find models"));
    expect(await screen.findByTestId("check-ollama-local")).toHaveTextContent("2 models");
    expect(onAi).toHaveBeenCalledWith(expect.objectContaining({
      endpoints: [expect.objectContaining({ models: ["llama3.1", "qwen2.5"] })],
    }));
  });

  it("removing the endpoint in use turns the assistant off", async () => {
    const onAi = view({ ...HOSTED });
    await userEvent.click(screen.getByTestId("settings-tab-endpoints"));
    await userEvent.click(screen.getByText("Remove"));
    await userEvent.click(screen.getByText("Remove it"));
    expect(onAi).toHaveBeenCalledWith(expect.objectContaining({
      enabled: false, endpoints: [],
    }));
  });
});
