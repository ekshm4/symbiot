// Model settings — `01-frontend/05-ai-ui/model-settings-ui`, all four
// behaviours: presets, Test, role rows and removing the last model.
//
// Nothing here holds a key. `app-feature-interface.md` §6 rule 3: the webview
// never holds API keys or raw secrets, and the LLM HTTP calls happen on the
// Tauri Rust side. The form collects a keyring REFERENCE, and the probe is
// injected, so this component cannot reach a provider even by accident.

import { useState } from "react";
import { Button, EmptyState, IconButton } from "../../../ui/components";
import { ModelBadge, Panel } from "../../../ui/primitives";
import { ConfirmDialog } from "../../../ui/composites";
import type {
  Locality, ModelInfo, ProviderConfig, RouteConfig,
} from "../types";
import {
  PROVIDER_PRESETS, presetLocality, type ProviderPreset,
} from "./presets";

/** `llm-provider-interface.md` §5's empty state, word for word. */
export const NO_MODELS_TEXT =
  "No AI model added yet. Symbiot works without one — add a model anytime in Settings → AI.";

export const PLAIN_LANGUAGE_NOTE =
  "Local models run on this machine — nothing leaves it. Cloud models send your question to the provider.";

/** What a draft provider looks like before it is added. */
export interface ProviderDraft {
  kind: ProviderConfig["kind"];
  base_url: string;
  locality: Locality;
}

/** `llm-provider-interface.md` §1, the two calls behaviour 2 names. */
export interface ProviderProbe {
  health(draft: ProviderDraft): Promise<{ ok: boolean; latency_ms?: number; error?: string }>;
  listModels(draft: ProviderDraft): Promise<ModelInfo[]>;
}

type TestState =
  | { phase: "idle" }
  | { phase: "testing" }
  | { phase: "ok"; latency_ms: number; modelCount: number }
  | { phase: "failed"; message: string };

export interface ModelSettingsProps {
  providers: readonly ProviderConfig[];
  models: readonly ModelInfo[];
  routes: readonly RouteConfig[];
  probe: ProviderProbe;
  onAdd: (draft: ProviderDraft & { id: string }) => void;
  onRemove: (providerId: string) => void;
}

/**
 * The locality to show for a role's model. When neither the model list nor the
 * provider list knows, it says so rather than assuming "local" — see the
 * reasoning in `localityForBaseUrl`.
 */
function localityOf(
  models: readonly ModelInfo[], providers: readonly ProviderConfig[],
  providerId: string, model: string,
): Locality | null {
  const known = models.find((m) => m.provider_id === providerId && m.model === model);
  if (known) return known.locality;
  const provider = providers.find((p) => p.id === providerId);
  return provider ? provider.locality : null;
}

export function ModelSettings({
  providers, models, routes, probe, onAdd, onRemove,
}: ModelSettingsProps) {
  const [presetId, setPresetId] = useState<string>(PROVIDER_PRESETS[0]!.id);
  const [baseUrl, setBaseUrl] = useState<string>(PROVIDER_PRESETS[0]!.base_url);
  const [test, setTest] = useState<TestState>({ phase: "idle" });
  const [removing, setRemoving] = useState<string | null>(null);

  const preset = PROVIDER_PRESETS.find((p) => p.id === presetId)!;
  const locality = presetLocality(preset, baseUrl);
  const draft: ProviderDraft = { kind: preset.kind, base_url: baseUrl, locality };

  const choosePreset = (next: ProviderPreset) => {
    setPresetId(next.id);
    // Behaviour 1: the preset PREFILLS the URL. It also clears the last test
    // result, which belonged to a different address.
    setBaseUrl(next.base_url);
    setTest({ phase: "idle" });
  };

  const runTest = async () => {
    setTest({ phase: "testing" });
    try {
      const health = await probe.health(draft);
      if (!health.ok) {
        setTest({ phase: "failed", message: plainError(health.error) });
        return;
      }
      // Behaviour 2 says health AND listModels: an endpoint that answers a
      // health check but serves no model cannot answer a question either.
      const list = await probe.listModels(draft);
      setTest({
        phase: "ok",
        latency_ms: health.latency_ms ?? 0,
        modelCount: list.length,
      });
    } catch (e) {
      setTest({ phase: "failed", message: plainError(e) });
    }
  };

  const removingProvider = providers.find((p) => p.id === removing) ?? null;
  const isLast = providers.length === 1;

  return (
    <div data-testid="model-settings" style={{ display: "grid", gap: "var(--sp-4)" }}>
      <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
        {PLAIN_LANGUAGE_NOTE}
      </p>

      {/* ---------------------------------------------------- add a provider */}
      <Panel title="Add a model">
        <div style={{ display: "grid", gap: "var(--sp-3)" }}>
          <label className="t-label" style={{ display: "grid", gap: "var(--sp-1)",
                                              color: "var(--mut)" }}>
            Where the model runs
            <select
              aria-label="Where the model runs"
              value={presetId}
              onChange={(e) => {
                const next = PROVIDER_PRESETS.find((p) => p.id === e.target.value);
                if (next) choosePreset(next);
              }}
              className="t-body"
              style={{ minHeight: "var(--hit-min)", background: "transparent",
                       color: "var(--ink)", border: "1px solid var(--ln)",
                       borderRadius: "var(--r-md)", padding: "0 var(--sp-2)" }}
            >
              {PROVIDER_PRESETS.map((p) => (
                <option key={p.id} value={p.id}>{p.label}</option>
              ))}
            </select>
          </label>

          <p className="t-meta" data-testid="preset-hint"
             style={{ margin: 0, color: "var(--mut)" }}>
            {preset.hint}
          </p>

          <label className="t-label" style={{ display: "grid", gap: "var(--sp-1)",
                                              color: "var(--mut)" }}>
            Address
            <input
              type="text"
              aria-label="Address"
              value={baseUrl}
              placeholder="http://127.0.0.1:11434/v1"
              onChange={(e) => {
                setBaseUrl(e.target.value);
                setTest({ phase: "idle" });
              }}
              className="t-code"
              style={{ minHeight: "var(--hit-min)", background: "transparent",
                       color: "var(--ink)", border: "1px solid var(--ln)",
                       borderRadius: "var(--r-md)", padding: "0 var(--sp-2)" }}
            />
          </label>

          <span data-testid="draft-locality">
            <ModelBadge model={preset.label} locality={locality}
                        provider={locality === "cloud" ? preset.label : null} />
          </span>

          <div style={{ display: "flex", gap: "var(--sp-2)" }}>
            <Button tone="info" disabled={test.phase === "testing"}
                    onClick={() => void runTest()}>
              Test
            </Button>
            <Button
              tone="ok"
              variant="filled"
              // Adding an address that has not answered is how a user ends up
              // with a model that silently never works.
              disabled={test.phase !== "ok"}
              onClick={() => onAdd({ ...draft, id: `${preset.id}-${providers.length + 1}` })}
            >
              Add
            </Button>
          </div>

          <p className="t-meta" data-testid="test-result"
             style={{ margin: 0,
                      color: test.phase === "failed" ? "var(--hot)" : "var(--mut)" }}>
            {test.phase === "idle"
              ? "Not tested yet."
              : test.phase === "testing"
                ? "Testing…"
                : test.phase === "ok"
                  ? `Answered in ${test.latency_ms} ms · ${test.modelCount} model${
                      test.modelCount === 1 ? "" : "s"
                    } available`
                  : test.message}
          </p>
        </div>
      </Panel>

      {/* ---------------------------------------------------- what is added */}
      <Panel title="Models">
        {providers.length === 0 ? (
          // Behaviour 4's destination: no models means AI is unavailable, said
          // plainly, with no error anywhere.
          <EmptyState title={NO_MODELS_TEXT} />
        ) : (
          <ul style={{ listStyle: "none", margin: 0, padding: 0,
                       display: "grid", gap: "var(--sp-2)" }}>
            {providers.map((p) => (
              <li key={p.id} data-testid={`provider-${p.id}`}
                  style={{ display: "flex", gap: "var(--sp-3)", alignItems: "center" }}>
                <ModelBadge model={p.id} locality={p.locality}
                            provider={p.locality === "cloud" ? p.kind : null} />
                <span className="t-code" style={{ color: "var(--mut)" }}>{p.base_url}</span>
                <IconButton label={`Remove ${p.id}`} icon="⌫" tone="hot"
                            onClick={() => setRemoving(p.id)} />
              </li>
            ))}
          </ul>
        )}
      </Panel>

      {/* ---------------------------------------------------- role rows */}
      <Panel title="Which model does which job">
        {routes.length === 0 ? (
          <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
            Nothing is assigned yet.
          </p>
        ) : (
          <ul style={{ listStyle: "none", margin: 0, padding: 0,
                       display: "grid", gap: "var(--sp-2)" }}>
            {routes.map((route) => (
              <li key={route.role} data-testid={`role-${route.role}`}
                  style={{ display: "flex", gap: "var(--sp-3)", alignItems: "center",
                           flexWrap: "wrap" }}>
                <span className="t-label" style={{ color: "var(--ink)" }}>
                  {route.role}
                </span>
                <span className="t-meta" data-testid={`mode-${route.role}`}
                      style={{ color: "var(--mut)" }}>
                  {route.mode}
                </span>
                {route.models.length === 0 ? (
                  <span className="t-meta" style={{ color: "var(--warn)" }}>
                    no model assigned
                  </span>
                ) : (
                  route.models.map((m, i) => {
                    const loc = localityOf(models, providers, m.provider_id, m.model);
                    return (
                      <span key={`${m.provider_id}/${m.model}`}
                            style={{ display: "inline-flex", alignItems: "center",
                                     gap: "var(--sp-1)" }}>
                        {/* Fallback order matters, so it is shown. */}
                        {route.mode === "fallback" ? (
                          <span className="t-meta" style={{ color: "var(--dim)" }}>
                            {i + 1}.
                          </span>
                        ) : null}
                        {loc === null ? (
                          // An unknown locality is said out loud rather than
                          // guessed: a wrong "LOCAL" here is a false promise.
                          <span className="t-label" data-testid={`unknown-${m.model}`}
                                style={{ color: "var(--warn)" }}>
                            {m.model} · LOCALITY UNKNOWN
                          </span>
                        ) : (
                          <ModelBadge model={m.model} locality={loc}
                                      provider={loc === "cloud" ? m.provider_id : null} />
                        )}
                      </span>
                    );
                  })
                )}
              </li>
            ))}
          </ul>
        )}
      </Panel>

      {removingProvider ? (
        <ConfirmDialog
          title={`Remove ${removingProvider.id}`}
          what={
            isLast
              ? "This is the last model. Symbiot will keep working, but it will not be able to answer questions until you add one."
              : `${removingProvider.id} will no longer be used for any job.`
          }
          reversible
          onCancel={() => setRemoving(null)}
          onConfirm={() => {
            const id = removingProvider.id;
            setRemoving(null);
            onRemove(id);
          }}
        />
      ) : null}
    </div>
  );
}

/**
 * A message a non-coder can act on. Behaviour 2 asks for "a plain error", and
 * a provider's own text is usually a stack or a status code.
 */
function plainError(error: unknown): string {
  const raw = typeof error === "string" ? error : (error as Error)?.message ?? "";
  if (/ECONNREFUSED|refused|fetch failed|NetworkError/i.test(raw)) {
    return "Nothing answered at that address. Is the model running?";
  }
  if (/401|403|unauthor|forbidden|AUTH_FAILED/i.test(raw)) {
    return "That address answered, but refused the key.";
  }
  if (/timeout|ETIMEDOUT|TIMEOUT/i.test(raw)) {
    return "That address did not answer in time.";
  }
  return "Could not reach that address.";
}
