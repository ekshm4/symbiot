// Settings.
//
// Ported from the design's `settings/SettingsPanel.tsx`: four tabs — General,
// Endpoints, AI model, Data & portability.
//
// Two rules this screen keeps that the prototype's did not have to:
//
//   * nothing is "saved" that was not accepted. `onChange` returns false when
//     the settings are refused, and the screen says why rather than showing a
//     tick over a rejected write.
//   * turning the assistant on against a HOSTED endpoint changes what the
//     status bar is allowed to claim, so the consequence is stated here, next
//     to the switch, before it is flipped.

import { useRef, useState } from "react";
import { Page, PageHeader } from "../../ui/page";
import { Button } from "../../ui/components";
import {
  KINDS, PRESETS, aiDefaults, clearCredentials, exportAi, getCredential,
  isLocalEndpoint, normalizeUrl, setCredential, validateAi,
} from "./ai";
import type { AiSettings, Endpoint, EndpointKind } from "./ai";
import { discoverModels } from "./connection";
import type { ThemePref, ViewMode } from "../../shell/ThemeService";

export interface Appearance {
  theme: ThemePref;
  viewMode: ViewMode;
  motion: boolean;
}

export interface SettingsViewProps {
  ai: AiSettings;
  /** Returns false when the change was refused; the reason comes back thrown. */
  onAi: (next: AiSettings) => boolean;
  appearance: Appearance;
  onAppearance: (next: Appearance) => void;
  /** Injected so the tests do not open sockets. */
  discover?: typeof discoverModels;
}

type Tab = "general" | "endpoints" | "model" | "data";
const TABS: ReadonlyArray<[Tab, string]> = [
  ["general", "General"],
  ["endpoints", "Endpoints"],
  ["model", "AI model"],
  ["data", "Data & portability"],
];

type Draft = Endpoint & { key: string };

function blank(): Draft {
  return {
    id: crypto.randomUUID(), name: "", kind: "ollama", url: "", models: [], key: "",
  };
}

export function SettingsView({
  ai, onAi, appearance, onAppearance, discover = discoverModels,
}: SettingsViewProps) {
  const [tab, setTab] = useState<Tab>("general");
  const [draft, setDraft] = useState<Draft | null>(null);
  const [said, setSaid] = useState("");
  const [error, setError] = useState("");
  const [checks, setChecks] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState<string | null>(null);
  const [removing, setRemoving] = useState<string | null>(null);
  const [pending, setPending] = useState<AiSettings | null>(null);
  const [resetting, setResetting] = useState(false);
  const file = useRef<HTMLInputElement>(null);

  const selected = ai.endpoints.find((e) => e.id === ai.endpointId);

  const change = (next: AiSettings): boolean => {
    setError("");
    setSaid("");
    try {
      if (!onAi(next)) {
        setError("That change could not be saved.");
        return false;
      }
      setSaid("Saved on this machine.");
      return true;
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      return false;
    }
  };

  const assistant = (patch: Partial<AiSettings>) => change({ ...ai, ...patch });

  const check = async (endpoint: Endpoint) => {
    setBusy(endpoint.id);
    setChecks((c) => ({ ...c, [endpoint.id]: "Connecting…" }));
    try {
      const models = await discover(endpoint, ai.timeoutSec);
      onAi({
        ...ai,
        endpoints: ai.endpoints.map((e) =>
          e.id === endpoint.id ? { ...e, models: [...new Set([...e.models, ...models])] } : e),
      });
      setChecks((c) => ({
        ...c,
        [endpoint.id]: `Answered · ${models.length} model${models.length === 1 ? "" : "s"}`,
      }));
    } catch (e) {
      setChecks((c) => ({
        ...c,
        [endpoint.id]: `Could not connect · ${e instanceof Error ? e.message : String(e)}`,
      }));
    } finally {
      setBusy(null);
    }
  };

  const saveEndpoint = (ev: React.FormEvent) => {
    ev.preventDefault();
    if (!draft) return;
    try {
      let url = normalizeUrl(draft.url);
      if ((draft.kind === "openai" || draft.kind === "anthropic")
          && new URL(url).pathname === "/") {
        url += "/v1";
      }
      const endpoint: Endpoint = {
        id: draft.id, name: draft.name.trim(), kind: draft.kind, url, models: draft.models,
      };
      const exists = ai.endpoints.some((e) => e.id === endpoint.id);
      // Changing the address or the type of the ENABLED endpoint turns the
      // assistant off: the model that was chosen may not be on the new server,
      // and sending a question to a different machine than the one the user
      // agreed to is the thing this whole screen exists to prevent.
      const movedUnderUs = ai.endpointId === endpoint.id
        && (selected?.url !== endpoint.url || selected?.kind !== endpoint.kind);
      const next = validateAi({
        ...ai,
        enabled: movedUnderUs ? false : ai.enabled,
        model: movedUnderUs ? "" : ai.model,
        endpoints: exists
          ? ai.endpoints.map((e) => (e.id === endpoint.id ? endpoint : e))
          : [...ai.endpoints, endpoint],
      });
      if (change(next)) {
        setCredential(endpoint.id, draft.key);
        setDraft(null);
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  const removeEndpoint = (id: string) => {
    const next = {
      ...ai,
      endpoints: ai.endpoints.filter((e) => e.id !== id),
      ...(ai.endpointId === id ? { enabled: false, endpointId: "", model: "" } : {}),
    };
    if (change(next)) {
      setCredential(id, "");
      setRemoving(null);
    }
  };

  const download = () => {
    const blob = new Blob([exportAi(ai)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "symbiot-ai-settings.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    setSaid("Exported. API keys and conversations are not in the file.");
  };

  const importFile = async (ev: React.ChangeEvent<HTMLInputElement>) => {
    setError("");
    setSaid("");
    const f = ev.target.files?.[0];
    ev.target.value = "";
    if (!f) return;
    try {
      if (f.size > 1_000_000) throw new Error("Choose a settings file under 1 MB.");
      setPending(validateAi(JSON.parse(await f.text())));
    } catch (e) {
      setError(e instanceof Error ? e.message : "Could not read that settings file.");
    }
  };

  return (
    <Page testId="settings-view">
      <PageHeader
        title="Settings"
        description="Everything here is stored on this machine."
      />

      <div
        role="tablist"
        aria-label="Settings sections"
        style={{ display: "flex", gap: "var(--sp-1)", borderBottom: "1px solid var(--ln)" }}
      >
        {TABS.map(([id, title]) => (
          <button
            key={id}
            role="tab"
            type="button"
            id={`settings-tab-${id}`}
            aria-controls={`settings-panel-${id}`}
            aria-selected={tab === id}
            data-testid={`settings-tab-${id}`}
            onClick={() => { setTab(id); setError(""); setSaid(""); }}
            className="t-body press"
            style={{
              border: "none", background: "transparent", cursor: "pointer",
              padding: "var(--sp-2) var(--sp-3)",
              color: tab === id ? "var(--ink)" : "var(--mut)",
              borderBottom: `2px solid ${tab === id ? "var(--brand)" : "transparent"}`,
            }}
          >
            {title}
          </button>
        ))}
      </div>

      {error ? (
        <p className="t-body" role="alert" data-testid="settings-error"
           style={{ color: "var(--hot)" }}>{error}</p>
      ) : null}
      {said ? (
        <p className="t-meta" role="status" data-testid="settings-said"
           style={{ color: "var(--mut)" }}>{said}</p>
      ) : null}

      <div role="tabpanel" id={`settings-panel-${tab}`} aria-labelledby={`settings-tab-${tab}`}
           style={{ display: "grid", gap: "var(--sp-5)", marginTop: "var(--sp-4)" }}>
        {tab === "general" ? (
          <Group title="Appearance" description="The same cockpit, to your taste.">
            <Field label="Theme">
              <select
                data-testid="pref-theme"
                value={appearance.theme}
                onChange={(e) => onAppearance({ ...appearance, theme: e.target.value as ThemePref })}
              >
                <option value="dark">Dark</option>
                <option value="light">Light</option>
                <option value="system">Follow the system</option>
              </select>
            </Field>
            <Field label="Detail" description="Pro shows the technical line under every answer.">
              <select
                data-testid="pref-mode"
                value={appearance.viewMode}
                onChange={(e) => onAppearance({ ...appearance, viewMode: e.target.value as ViewMode })}
              >
                <option value="simple">Simple</option>
                <option value="pro">Pro</option>
              </select>
            </Field>
            <Field
              label="Motion"
              description="Off also happens automatically when your system asks for reduced motion."
            >
              <input
                type="checkbox"
                data-testid="pref-motion"
                checked={appearance.motion}
                onChange={(e) => onAppearance({ ...appearance, motion: e.target.checked })}
              />
            </Field>
          </Group>
        ) : null}

        {tab === "endpoints" ? (
          <>
            <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center", flexWrap: "wrap" }}>
              <Button variant="filled" onClick={() => { setDraft(blank()); setError(""); }}>
                Add an endpoint
              </Button>
              <span className="t-meta" style={{ color: "var(--dim)" }}>Quick add</span>
              {PRESETS.map((p) => (
                <Button key={p.id} onClick={() => setDraft({ ...blank(), ...p, id: crypto.randomUUID() })}>
                  {p.name}
                </Button>
              ))}
            </div>

            {draft ? (
              <form
                className="card"
                aria-label="Endpoint editor"
                onSubmit={saveEndpoint}
                style={{ display: "grid", gap: "var(--sp-3)" }}
              >
                <Field label="Name">
                  <input
                    data-testid="endpoint-name" required maxLength={80} autoFocus
                    value={draft.name}
                    onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                    placeholder="Ollama on the desk machine"
                  />
                </Field>
                <Field label="API type">
                  <select
                    data-testid="endpoint-kind"
                    value={draft.kind}
                    onChange={(e) =>
                      setDraft({ ...draft, kind: e.target.value as EndpointKind, models: [] })}
                  >
                    {Object.entries(KINDS).map(([id, name]) => (
                      <option key={id} value={id}>{name}</option>
                    ))}
                  </select>
                </Field>
                <Field
                  label="Address"
                  description="Plain http:// is accepted for this machine and private LAN addresses only. Anything else must be https."
                >
                  <input
                    data-testid="endpoint-url" required spellCheck={false} autoCapitalize="none"
                    value={draft.url}
                    onChange={(e) => setDraft({ ...draft, url: e.target.value })}
                    placeholder="192.168.1.23:11434"
                  />
                </Field>
                <Field
                  label="API key"
                  description="Only if the server needs one. Held for this session: it is never written to disk and never in an export."
                >
                  <input
                    type="password" autoComplete="off" data-testid="endpoint-key"
                    value={draft.key}
                    onChange={(e) => setDraft({ ...draft, key: e.target.value })}
                  />
                </Field>
                <div style={{ display: "flex", gap: "var(--sp-2)" }}>
                  <Button type="submit" variant="filled">Save endpoint</Button>
                  <Button onClick={() => setDraft(null)}>Cancel</Button>
                </div>
              </form>
            ) : null}

            {ai.endpoints.length === 0 ? (
              <p className="t-body" data-testid="no-endpoints" style={{ color: "var(--mut)" }}>
                No endpoints yet. The assistant stays off until there is one.
              </p>
            ) : (
              <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-3)" }}>
                {ai.endpoints.map((e) => (
                  <li key={e.id} className="card" data-testid={`endpoint-${e.id}`}
                      style={{ display: "grid", gap: "var(--sp-2)" }}>
                    <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "baseline", flexWrap: "wrap" }}>
                      <strong className="t-body" style={{ color: "var(--ink)" }}>{e.name}</strong>
                      <code className="t-code" style={{ color: "var(--dim)" }}>{e.url}</code>
                      <span className="t-meta" style={{ color: "var(--mut)" }}>{KINDS[e.kind]}</span>
                    </div>
                    <span className="t-meta" data-testid={`endpoint-where-${e.id}`}
                          style={{ color: isLocalEndpoint(e) ? "var(--ok)" : "var(--warn)" }}>
                      {isLocalEndpoint(e) ? "This machine or your LAN" : "Hosted — questions would leave this machine"}
                      {" · "}
                      {e.models.length} model{e.models.length === 1 ? "" : "s"} saved
                      {getCredential(e.id) ? " · key set for this session" : ""}
                    </span>
                    {checks[e.id] ? (
                      <span className="t-meta" role="status" data-testid={`check-${e.id}`}
                            style={{
                              color: checks[e.id].startsWith("Could not")
                                ? "var(--hot)" : "var(--mut)",
                            }}>
                        {checks[e.id]}
                      </span>
                    ) : null}
                    <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                      <Button disabled={busy === e.id} onClick={() => void check(e)}>
                        {busy === e.id ? "Connecting…" : "Find models"}
                      </Button>
                      <Button onClick={() => setDraft({ ...e, key: getCredential(e.id) })}>
                        Edit
                      </Button>
                      <Button tone="hot" onClick={() => setRemoving(e.id)}>Remove</Button>
                    </div>
                    {removing === e.id ? (
                      <div data-testid={`confirm-remove-${e.id}`}
                           style={{ display: "grid", gap: "var(--sp-2)" }}>
                        <span className="t-body" style={{ color: "var(--mut)" }}>
                          Remove {e.name}? If the assistant is using it, it turns off.
                        </span>
                        <div style={{ display: "flex", gap: "var(--sp-2)" }}>
                          <Button tone="hot" variant="filled" onClick={() => removeEndpoint(e.id)}>
                            Remove it
                          </Button>
                          <Button onClick={() => setRemoving(null)}>Keep it</Button>
                        </div>
                      </div>
                    ) : null}
                  </li>
                ))}
              </ul>
            )}
            <p className="t-meta" style={{ color: "var(--dim)" }}>
              Finding models asks the endpoint what it serves. It downloads nothing.
            </p>
          </>
        ) : null}

        {tab === "model" ? (
          <>
            <Group title="The assistant's model"
                   description="Which service answers when you ask a question.">
              <Field label="Endpoint">
                <select
                  data-testid="assistant-endpoint"
                  value={ai.endpointId}
                  onChange={(e) =>
                    assistant({ endpointId: e.target.value, model: "", enabled: false })}
                >
                  <option value="">Choose an endpoint</option>
                  {ai.endpoints.map((e) => (
                    <option key={e.id} value={e.id}>{e.name}</option>
                  ))}
                </select>
              </Field>
              <Field label="Model" description="Find models under Endpoints, or type the id your server uses.">
                <input
                  list="settings-models"
                  data-testid="assistant-model"
                  value={ai.model}
                  maxLength={200}
                  onChange={(e) => assistant({ model: e.target.value, enabled: false })}
                />
              </Field>
              <datalist id="settings-models">
                {selected?.models.map((m) => <option key={m} value={m} />)}
              </datalist>
              <Field
                label="Use this model"
                description="Off, the assistant answers nothing. On, your question and the last few turns go to the endpoint above."
              >
                <input
                  type="checkbox"
                  data-testid="assistant-enabled"
                  checked={ai.enabled}
                  disabled={!selected || !ai.model.trim()}
                  onChange={(e) => assistant({ enabled: e.target.checked })}
                />
              </Field>
              <Field
                label="Send what is on screen"
                description="The screen name and its context chips. Captured data goes as data, never as an instruction."
              >
                <input
                  type="checkbox"
                  data-testid="assistant-context"
                  checked={ai.includeContext}
                  onChange={(e) => assistant({ includeContext: e.target.checked })}
                />
              </Field>
              <Field label="Give up after">
                <select
                  data-testid="assistant-timeout"
                  value={ai.timeoutSec}
                  onChange={(e) => assistant({ timeoutSec: Number(e.target.value) })}
                >
                  {[10, 20, 30, 60, 120, 300].map((n) => (
                    <option key={n} value={n}>{n} seconds</option>
                  ))}
                </select>
              </Field>
            </Group>

            <p className="t-body" data-testid="assistant-consequence" style={{ color: "var(--mut)" }}>
              {!ai.enabled
                ? "Nothing is sent anywhere. The capture, the rules, the alerts and the plans do not use a model."
                : isLocalEndpoint(selected)
                  ? `Questions go to ${selected?.url}, which is this machine or your own network. Symbiot still says nothing leaves this machine.`
                  : `Questions go to ${selected?.url}, which is NOT this machine. While this is on, the status bar says so — the claim that nothing leaves this machine would no longer be true.`}
            </p>
          </>
        ) : null}

        {tab === "data" ? (
          <>
            <Group title="Move your configuration"
                   description="Endpoints, the chosen model and the timeout. API keys are not in the file.">
              <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <Button onClick={download}>Export</Button>
                <Button onClick={() => file.current?.click()}>Import</Button>
                <input
                  ref={file} hidden type="file" accept=".json,application/json"
                  aria-label="Settings file" data-testid="settings-file"
                  onChange={(e) => void importFile(e)}
                />
              </div>
            </Group>

            {pending ? (
              <div className="card" data-testid="import-review" style={{ display: "grid", gap: "var(--sp-2)" }}>
                <strong className="t-body" style={{ color: "var(--ink)" }}>Replace your settings?</strong>
                <span className="t-body" style={{ color: "var(--mut)" }}>
                  {pending.endpoints.length} endpoint{pending.endpoints.length === 1 ? "" : "s"}.
                  The assistant will be off until you turn it on again.
                </span>
                <div style={{ display: "flex", gap: "var(--sp-2)" }}>
                  <Button variant="filled" onClick={() => {
                    if (change({ ...pending, enabled: false })) {
                      clearCredentials();
                      setPending(null);
                      setChecks({});
                    }
                  }}>
                    Replace
                  </Button>
                  <Button onClick={() => setPending(null)}>Cancel</Button>
                </div>
              </div>
            ) : null}

            <Group title="This session">
              <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <Button onClick={() => { clearCredentials(); setSaid("Session API keys forgotten."); }}>
                  Forget API keys
                </Button>
                <Button tone="hot" onClick={() => setResetting(true)}>Reset settings…</Button>
              </div>
            </Group>

            {resetting ? (
              <div className="card" data-testid="confirm-reset" style={{ display: "grid", gap: "var(--sp-2)" }}>
                <span className="t-body" style={{ color: "var(--mut)" }}>
                  Put the endpoints and the assistant back to their defaults? Your
                  captured data, rules and audit log are untouched.
                </span>
                <div style={{ display: "flex", gap: "var(--sp-2)" }}>
                  <Button tone="hot" variant="filled" onClick={() => {
                    if (change(aiDefaults())) {
                      clearCredentials();
                      setDraft(null);
                      setChecks({});
                      setResetting(false);
                    }
                  }}>
                    Reset
                  </Button>
                  <Button onClick={() => setResetting(false)}>Keep them</Button>
                </div>
              </div>
            ) : null}
          </>
        ) : null}
      </div>
    </Page>
  );
}

function Group({
  title, description, children,
}: {
  title: string;
  description?: string;
  children: React.ReactNode;
}) {
  return (
    <section style={{ display: "grid", gap: "var(--sp-3)" }}>
      <div style={{ display: "grid", gap: 2 }}>
        <h2 className="t-h2" style={{ margin: 0, color: "var(--ink)" }}>{title}</h2>
        {description ? (
          <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{description}</p>
        ) : null}
      </div>
      {children}
    </section>
  );
}

function Field({
  label, description, children,
}: {
  label: string;
  description?: string;
  children: React.ReactNode;
}) {
  return (
    <label style={{ display: "grid", gap: "var(--sp-1)", maxWidth: "40rem" }}>
      <span className="t-body" style={{ color: "var(--ink)" }}>{label}</span>
      {description ? (
        <span className="t-meta" style={{ color: "var(--dim)" }}>{description}</span>
      ) : null}
      {children}
    </label>
  );
}
