// model-settings-ui, all four of its tests: `presets`, `test_connection`,
// `role_rows` and `remove_last_model`.

import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  ModelSettings, NO_MODELS_TEXT, PLAIN_LANGUAGE_NOTE,
  type ProviderDraft, type ProviderProbe,
} from "./ModelSettings";
import {
  PROVIDER_PRESETS, localityForBaseUrl, presetLocality,
} from "./presets";
import { CLOUD_MODEL, LOCAL_MODEL, createFakeAiService } from "../testing/fakeAiService";
import type { ModelInfo, ProviderConfig, RouteConfig } from "../types";

const OLLAMA: ProviderConfig = {
  id: "ollama-home", kind: "openai_compatible",
  base_url: "http://127.0.0.1:11434/v1", locality: "local", enabled: true,
};
const ANTHROPIC: ProviderConfig = {
  id: "anthropic-main", kind: "anthropic",
  base_url: "https://api.anthropic.com", locality: "cloud",
  api_key_ref: "keyring:symbiot/anthropic", enabled: true,
};

function probeThat(result: {
  healthOk?: boolean; latency?: number; error?: string;
  models?: ModelInfo[]; throws?: unknown;
}): ProviderProbe & { healthCalls: ProviderDraft[]; listCalls: ProviderDraft[] } {
  const healthCalls: ProviderDraft[] = [];
  const listCalls: ProviderDraft[] = [];
  return {
    healthCalls,
    listCalls,
    async health(draft) {
      healthCalls.push(draft);
      if (result.throws) throw result.throws;
      return {
        ok: result.healthOk ?? true,
        latency_ms: result.latency ?? 12,
        error: result.error,
      };
    },
    async listModels(draft) {
      listCalls.push(draft);
      return result.models ?? [LOCAL_MODEL, CLOUD_MODEL, { ...LOCAL_MODEL, model: "qwen" }];
    },
  };
}

const view = (over: Partial<Parameters<typeof ModelSettings>[0]> = {}) => {
  const props = {
    providers: [] as readonly ProviderConfig[],
    models: [] as readonly ModelInfo[],
    routes: [] as readonly RouteConfig[],
    probe: probeThat({}),
    onAdd: vi.fn(),
    onRemove: vi.fn(),
    ...over,
  };
  return { props, ...render(<ModelSettings {...props} />) };
};

// ---------------------------------------------------------------------------
describe("presets (behaviour 1)", () => {
  it("prefills Ollama's address, and it is the first choice", () => {
    view();
    expect(PROVIDER_PRESETS[0]!.id).toBe("ollama");
    expect(screen.getByLabelText("Address")).toHaveValue("http://127.0.0.1:11434/v1");
  });

  it("prefills LM Studio's address when it is chosen", async () => {
    view();
    await userEvent.selectOptions(
      screen.getByLabelText("Where the model runs"), "lmstudio",
    );
    expect(screen.getByLabelText("Address")).toHaveValue("http://127.0.0.1:1234/v1");
  });

  it("prefills nothing for 'another OpenAI-compatible address'", async () => {
    // Guessing here would either be wrong or send a user's questions
    // somewhere they did not choose.
    view();
    await userEvent.selectOptions(
      screen.getByLabelText("Where the model runs"), "openai_compatible",
    );
    expect(screen.getByLabelText("Address")).toHaveValue("");
  });

  it("marks the two on-this-machine presets local and the hosted ones cloud", async () => {
    view();
    const badge = () => within(screen.getByTestId("draft-locality")).getByTestId("model-badge");
    expect(badge()).toHaveAttribute("data-locality", "local");

    await userEvent.selectOptions(
      screen.getByLabelText("Where the model runs"), "lmstudio",
    );
    expect(badge()).toHaveAttribute("data-locality", "local");

    await userEvent.selectOptions(
      screen.getByLabelText("Where the model runs"), "anthropic",
    );
    expect(badge()).toHaveAttribute("data-locality", "cloud");
    expect(screen.getByLabelText("Address")).toHaveValue("https://api.anthropic.com");

    await userEvent.selectOptions(
      screen.getByLabelText("Where the model runs"), "google",
    );
    expect(badge()).toHaveAttribute("data-locality", "cloud");
  });

  it("works out locality from the address for the open-ended preset", async () => {
    view();
    await userEvent.selectOptions(
      screen.getByLabelText("Where the model runs"), "openai_compatible",
    );
    const badge = () => within(screen.getByTestId("draft-locality")).getByTestId("model-badge");

    await userEvent.type(screen.getByLabelText("Address"), "http://127.0.0.1:8080/v1");
    expect(badge()).toHaveAttribute("data-locality", "local");

    await userEvent.clear(screen.getByLabelText("Address"));
    await userEvent.type(screen.getByLabelText("Address"), "https://api.openai.com/v1");
    expect(badge()).toHaveAttribute("data-locality", "cloud");
  });

  it("treats loopback and the private ranges as local, and everything else as cloud", () => {
    for (const url of ["http://127.0.0.1:11434/v1", "http://localhost:1234/v1",
                       "http://[::1]:8080", "http://192.168.1.9:11434",
                       "http://10.0.0.5:1234", "http://172.16.4.4:1234",
                       "http://ek-desktop.local:11434"]) {
      expect(localityForBaseUrl(url), url).toBe("local");
    }
    for (const url of ["https://api.openai.com/v1", "https://api.anthropic.com",
                       "http://203.0.113.9:11434", "http://172.32.0.1:1234"]) {
      expect(localityForBaseUrl(url), url).toBe("cloud");
    }
  });

  it("calls anything it cannot parse CLOUD, not local", () => {
    // The failure modes are not symmetric: a cloud endpoint labelled "local"
    // tells the user nothing leaves their machine while it does.
    for (const url of ["", "not a url", "11434", "/v1"]) {
      expect(localityForBaseUrl(url), JSON.stringify(url)).toBe("cloud");
    }
  });

  it("will not let a cloud preset be talked down to local by its address", () => {
    const anthropic = PROVIDER_PRESETS.find((p) => p.id === "anthropic")!;
    expect(presetLocality(anthropic, "http://127.0.0.1:11434/v1")).toBe("cloud");
    const ollama = PROVIDER_PRESETS.find((p) => p.id === "ollama")!;
    expect(presetLocality(ollama, "https://api.openai.com")).toBe("local");
  });

  it("says, in plain words, what local and cloud mean", () => {
    view();
    expect(screen.getByText(PLAIN_LANGUAGE_NOTE)).toBeInTheDocument();
  });
});

// ---------------------------------------------------------------------------
describe("test_connection (behaviour 2)", () => {
  it("runs health AND listModels, then shows the latency and the model count", async () => {
    const probe = probeThat({ latency: 12 });
    view({ probe });

    expect(screen.getByTestId("test-result").textContent).toBe("Not tested yet.");
    await userEvent.click(screen.getByRole("button", { name: "Test" }));

    await waitFor(() => {
      expect(screen.getByTestId("test-result").textContent)
        .toBe("Answered in 12 ms · 3 models available");
    });
    // Both calls, because an endpoint that answers a health check but serves
    // no model cannot answer a question either.
    expect(probe.healthCalls).toHaveLength(1);
    expect(probe.listCalls).toHaveLength(1);
    expect(probe.healthCalls[0]!.base_url).toBe("http://127.0.0.1:11434/v1");
  });

  it("counts one model without the plural", async () => {
    const probe = probeThat({ models: [LOCAL_MODEL] });
    view({ probe });
    await userEvent.click(screen.getByRole("button", { name: "Test" }));
    await waitFor(() => {
      expect(screen.getByTestId("test-result").textContent)
        .toBe("Answered in 12 ms · 1 model available");
    });
  });

  it("shows a plain error and does NOT claim a latency or a model count", async () => {
    const probe = probeThat({ healthOk: false, error: "connect ECONNREFUSED 127.0.0.1:11434" });
    view({ probe });
    await userEvent.click(screen.getByRole("button", { name: "Test" }));

    await waitFor(() => {
      expect(screen.getByTestId("test-result").textContent)
        .toBe("Nothing answered at that address. Is the model running?");
    });
    // No raw error text in the user's face, and no success wording.
    expect(screen.getByTestId("test-result").textContent).not.toContain("ECONNREFUSED");
    expect(screen.getByTestId("test-result").textContent).not.toContain("Answered in");
    // And it stopped at health: listing models from a dead endpoint is noise.
    expect(probe.listCalls).toHaveLength(0);
  });

  it("survives a probe that throws, rather than leaving 'Testing…' on screen", async () => {
    const probe = probeThat({ throws: new Error("fetch failed") });
    view({ probe });
    await userEvent.click(screen.getByRole("button", { name: "Test" }));
    await waitFor(() => {
      expect(screen.getByTestId("test-result").textContent)
        .toBe("Nothing answered at that address. Is the model running?");
    });
  });

  it("tells a refused key from a dead address", async () => {
    const probe = probeThat({ healthOk: false, error: "401 Unauthorized" });
    view({ probe });
    await userEvent.click(screen.getByRole("button", { name: "Test" }));
    await waitFor(() => {
      expect(screen.getByTestId("test-result").textContent)
        .toBe("That address answered, but refused the key.");
    });
  });

  it("will not add a model that has not answered", async () => {
    const probe = probeThat({});
    const { props } = view({ probe });
    // Adding an untested address is how a user ends up with a model that
    // silently never works.
    expect(screen.getByRole("button", { name: "Add" })).toBeDisabled();

    await userEvent.click(screen.getByRole("button", { name: "Test" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Add" })).toBeEnabled();
    });
    await userEvent.click(screen.getByRole("button", { name: "Add" }));
    expect(props.onAdd).toHaveBeenCalledWith(
      expect.objectContaining({
        kind: "openai_compatible",
        base_url: "http://127.0.0.1:11434/v1",
        locality: "local",
      }),
    );
  });

  it("forgets a passing result as soon as the address changes", async () => {
    view({ probe: probeThat({}) });
    await userEvent.click(screen.getByRole("button", { name: "Test" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Add" })).toBeEnabled();
    });

    // The result belonged to the old address. Keeping it would let a user add
    // an address that was never reached.
    await userEvent.type(screen.getByLabelText("Address"), "9");
    expect(screen.getByTestId("test-result").textContent).toBe("Not tested yet.");
    expect(screen.getByRole("button", { name: "Add" })).toBeDisabled();
  });
});

// ---------------------------------------------------------------------------
describe("role_rows (behaviour 3)", () => {
  const routes: RouteConfig[] = [
    { role: "explain", mode: "single",
      models: [{ provider_id: "ollama-home", model: "llama3.1:8b" }],
      allow_cloud: false },
    { role: "copilot", mode: "fallback",
      models: [{ provider_id: "ollama-home", model: "llama3.1:8b" },
               { provider_id: "anthropic-main", model: "claude-sonnet" }],
      allow_cloud: true },
    { role: "coding", mode: "single", models: [], allow_cloud: false },
  ];
  const models: ModelInfo[] = [
    { ...LOCAL_MODEL, provider_id: "ollama-home" },
    { ...CLOUD_MODEL, provider_id: "anthropic-main" },
  ];

  it("shows each role with its mode and its models", () => {
    view({ routes, models, providers: [OLLAMA, ANTHROPIC] });

    const explain = screen.getByTestId("role-explain");
    expect(explain.textContent).toContain("explain");
    expect(screen.getByTestId("mode-explain").textContent).toBe("single");
    expect(explain.textContent).toContain("llama3.1:8b");

    const copilot = screen.getByTestId("role-copilot");
    expect(screen.getByTestId("mode-copilot").textContent).toBe("fallback");
    // Fallback order matters, so it is numbered.
    expect(copilot.textContent).toContain("1.");
    expect(copilot.textContent).toContain("2.");
    expect(copilot.textContent).toContain("claude-sonnet");
  });

  it("tags a cloud model CLOUD in amber", () => {
    view({ routes, models, providers: [OLLAMA, ANTHROPIC] });
    const badges = within(screen.getByTestId("role-copilot")).getAllByTestId("model-badge");
    const cloud = badges.find((b) => b.getAttribute("data-locality") === "cloud")!;
    expect(cloud.textContent).toContain("CLOUD");
    expect(cloud.textContent).toContain("anthropic-main");
    expect(cloud.style.color).toBe("var(--warn)");
  });

  it("and a local-only row carries no CLOUD tag at all", () => {
    view({ routes, models, providers: [OLLAMA, ANTHROPIC] });
    const explain = screen.getByTestId("role-explain");
    expect(explain.textContent).not.toContain("CLOUD");
    expect(within(explain).getByTestId("model-badge"))
      .toHaveAttribute("data-locality", "local");
  });

  it("says so when a role has no model, rather than showing an empty row", () => {
    view({ routes, models, providers: [OLLAMA, ANTHROPIC] });
    expect(screen.getByTestId("role-coding").textContent).toContain("no model assigned");
  });

  it("says LOCALITY UNKNOWN rather than guessing local", () => {
    // A model from a provider that is no longer configured. Showing "LOCAL"
    // here would be a false promise about where the question goes.
    view({ routes, models: [], providers: [] });
    expect(screen.getByTestId("unknown-claude-sonnet").textContent)
      .toContain("LOCALITY UNKNOWN");
    expect(screen.getByTestId("role-explain").textContent).not.toContain("LOCAL ");
  });

  it("falls back to the provider's locality when the model list is empty", () => {
    view({ routes, models: [], providers: [OLLAMA, ANTHROPIC] });
    expect(within(screen.getByTestId("role-explain")).getByTestId("model-badge"))
      .toHaveAttribute("data-locality", "local");
    const copilotBadges =
      within(screen.getByTestId("role-copilot")).getAllByTestId("model-badge");
    expect(copilotBadges.map((b) => b.getAttribute("data-locality")))
      .toEqual(["local", "cloud"]);
  });

  it("shows nothing assigned when there are no routes", () => {
    view();
    expect(screen.getByText("Nothing is assigned yet.")).toBeInTheDocument();
  });
});

// ---------------------------------------------------------------------------
describe("remove_last_model (behaviour 4)", () => {
  it("warns that it is the last one before removing it", async () => {
    const { props } = view({ providers: [OLLAMA] });
    await userEvent.click(screen.getByRole("button", { name: "Remove ollama-home" }));

    const dialog = screen.getByRole("dialog", { name: "Remove ollama-home" });
    expect(dialog.textContent).toContain("This is the last model");
    // Opening the dialog must not be the thing that removes it.
    expect(props.onRemove).not.toHaveBeenCalled();

    await userEvent.click(
      within(dialog).getByRole("button", { name: "Remove ollama-home" }),
    );
    expect(props.onRemove).toHaveBeenCalledWith("ollama-home");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not warn about the last one when others remain", async () => {
    view({ providers: [OLLAMA, ANTHROPIC] });
    await userEvent.click(screen.getByRole("button", { name: "Remove anthropic-main" }));
    const dialog = screen.getByRole("dialog", { name: "Remove anthropic-main" });
    expect(dialog.textContent).not.toContain("This is the last model");
    expect(dialog.textContent).toContain("will no longer be used for any job");
  });

  it("cancelling removes nothing", async () => {
    const { props } = view({ providers: [OLLAMA] });
    await userEvent.click(screen.getByRole("button", { name: "Remove ollama-home" }));
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(props.onRemove).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByTestId("provider-ollama-home")).toBeInTheDocument();
  });

  it("with the last one gone, the view says AI is unavailable and logs nothing", () => {
    const errors = vi.spyOn(console, "error").mockImplementation(() => {});
    const warns = vi.spyOn(console, "warn").mockImplementation(() => {});

    const { rerender } = render(
      <ModelSettings providers={[OLLAMA]} models={[LOCAL_MODEL]} routes={[]}
                     probe={probeThat({})} onAdd={vi.fn()} onRemove={vi.fn()} />,
    );
    expect(screen.queryByText(NO_MODELS_TEXT)).toBeNull();

    rerender(
      <ModelSettings providers={[]} models={[]} routes={[]}
                     probe={probeThat({})} onAdd={vi.fn()} onRemove={vi.fn()} />,
    );
    expect(screen.getByText(NO_MODELS_TEXT)).toBeInTheDocument();
    expect(screen.queryByTestId("provider-ollama-home")).toBeNull();
    // Behaviour 4: "without errors".
    expect(errors).not.toHaveBeenCalled();
    expect(warns).not.toHaveBeenCalled();
    errors.mockRestore();
    warns.mockRestore();
  });

  it("and the AI service reports itself unavailable, not broken", () => {
    const ai = createFakeAiService({ models: [LOCAL_MODEL] });
    expect(ai.available()).toBe(true);
    ai.setModels([]);
    expect(ai.available()).toBe(false);
    // D-013: AI is optional. Unavailable is a state, not a failure.
    expect(() => ai.available("copilot")).not.toThrow();
  });

  it("the view is still usable with nothing configured", () => {
    view({ providers: [] });
    expect(screen.getByTestId("model-settings")).toBeInTheDocument();
    // Adding one is still offered — the empty state is not a dead end.
    expect(screen.getByLabelText("Where the model runs")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Test" })).toBeEnabled();
  });
});
