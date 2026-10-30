// `01-frontend/03-user-layer/onboarding`, behaviours 1, 2, 3, 5 and 6.
//
// (Behaviour 4's first checks need `config_check.get_score` and
// `secret_scan.list_findings`, which are 03-agent modules that do not exist
// yet; `step_first_checks` is therefore not implemented here. Faking a config
// score would be the worst possible thing to show someone in their first two
// minutes.)
//
// P12 is the rule the whole flow serves: a non-coder must be protected with
// zero setup. So every step is skippable, nothing blocks, and the only state
// it writes is the mode and `onboarding.completed`.

import { useCallback, useState } from "react";
import { Button, EmptyState, Pill } from "../../../ui/components";
import type { AgentStatus } from "../../../contracts/types";
import type { SettingsLike, ViewMode } from "../types";

/** Behaviour 6, from the vision and the prototype. */
export const HERO_TITLE = "See everything. Share nothing.";
export const HERO_SUBTITLE =
  "every event captured, labeled and learned — without leaving this machine.";

/** motion-and-states.md §1's "No AI model" row. Verbatim. */
export const NO_MODEL_TEXT =
  "No AI model added yet. Symbiot works without one — add a model anytime in Settings → AI.";

export const SETTINGS_KEY_COMPLETED = "onboarding.completed";
export const SETTINGS_KEY_MODE = "ui.mode";

/**
 * Behaviour 1's three cases. `AgentStatus` only exists when the Agent answered
 * at all, so "not installed" and "permission fix" cannot be read off it — they
 * are what the connection attempt failed WITH, and the shell knows that, not
 * this component.
 */
export type AgentPresence =
  | { kind: "protecting"; status: AgentStatus }
  | { kind: "not-installed" }
  | { kind: "permission-denied"; detail?: string };

export type OnboardingStep = "agent" | "mode" | "ai";

export const STEP_ORDER: readonly OnboardingStep[] = ["agent", "mode", "ai"];

export interface OnboardingProps {
  presence: AgentPresence;
  settings: SettingsLike;
  /** Behaviour 3: "Add a model" opens model settings; it does not add one here. */
  onOpenModelSettings?: () => void;
  /** Called when the flow finishes or is skipped, so the shell can close it. */
  onDone?: () => void;
}

/**
 * Behaviour 5: "Onboarding can be skipped at any step and never shown again
 * unless reset from settings."
 *
 * The shell asks this before mounting the flow. It is a function rather than
 * an effect inside the component so that "never shown again" is decided before
 * anything renders — a flow that flashes once and then hides itself has still
 * been shown.
 */
export function shouldShowOnboarding(settings: SettingsLike): boolean {
  return settings.get<boolean>(SETTINGS_KEY_COMPLETED) !== true;
}

export function Onboarding({
  presence, settings, onOpenModelSettings, onDone,
}: OnboardingProps) {
  const [step, setStep] = useState<OnboardingStep>("agent");
  const [mode, setMode] = useState<ViewMode>(
    () => settings.get<ViewMode>(SETTINGS_KEY_MODE) ?? "simple",
  );
  const [aiSkipped, setAiSkipped] = useState(false);

  /**
   * Behaviour 5: completion is the SAME write whether the user finished or
   * skipped. If skipping did not set the flag, the flow would come back on the
   * next launch, which is exactly what "skipped" means it should not do.
   */
  const finish = useCallback(() => {
    settings.set(SETTINGS_KEY_MODE, mode);
    settings.set(SETTINGS_KEY_COMPLETED, true);
    onDone?.();
  }, [settings, mode, onDone]);

  return (
    <section
      data-testid="onboarding"
      data-step={step}
      aria-label="First run"
      style={{
        display: "grid", gap: "var(--sp-5)", padding: "var(--sp-6)",
        background: "var(--srf)", borderRadius: "var(--r-lg)",
      }}
    >
      <header style={{ display: "grid", gap: "var(--sp-2)" }}>
        {/* Behaviour 6. */}
        <h1 className="t-hero" data-testid="hero-title" style={{ color: "var(--ink)", margin: 0 }}>
          {HERO_TITLE}
        </h1>
        <p className="t-body-lg" data-testid="hero-subtitle"
           style={{ color: "var(--mut)", margin: 0 }}>
          {HERO_SUBTITLE}
        </p>
      </header>

      {step === "agent" ? (
        <AgentStep presence={presence} />
      ) : step === "mode" ? (
        <ModeStep mode={mode} onPick={setMode} />
      ) : (
        <AiStep skipped={aiSkipped} onOpenModelSettings={onOpenModelSettings} />
      )}

      <footer style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
        {step !== "ai" ? (
          <Button
            variant="filled"
            onClick={() => setStep(STEP_ORDER[STEP_ORDER.indexOf(step) + 1])}
          >
            Continue
          </Button>
        ) : (
          <Button variant="filled" onClick={finish}>Done</Button>
        )}
        {step === "ai" ? (
          <Button
            onClick={() => {
              // Behaviour 3: skipping the model leaves every non-AI feature
              // working, so it is not a dead end — it just moves on.
              setAiSkipped(true);
            }}
          >
            Skip for now
          </Button>
        ) : null}
        <span style={{ flex: 1 }} />
        {/* Behaviour 5: available on EVERY step, not just the first. */}
        <Button onClick={finish}>Skip setup</Button>
      </footer>
    </section>
  );
}

function AgentStep({ presence }: { presence: AgentPresence }) {
  if (presence.kind === "protecting") {
    return (
      <div data-testid="step-agent" style={{ display: "grid", gap: "var(--sp-3)" }}>
        <Pill tone="ok" pulsing>PROTECTING THIS MACHINE</Pill>
        <p className="t-body" data-testid="agent-detail" style={{ color: "var(--mut)", margin: 0 }}>
          Symbiot {presence.status.version} is watching this machine. Capture is{" "}
          {presence.status.capture}.
        </p>
      </div>
    );
  }
  if (presence.kind === "not-installed") {
    return (
      <div data-testid="step-agent" style={{ display: "grid", gap: "var(--sp-3)" }}>
        <Pill tone="neutral">NOT INSTALLED</Pill>
        {/* The error pattern from plain-language-guide.md: what failed, why,
            and what the user can do next — as a command they can run, because
            "install the agent" is not an instruction. */}
        <p className="t-body" style={{ color: "var(--mut)", margin: 0 }}>
          Nothing is being recorded — the Symbiot agent is not installed on this
          machine. Install it, then reopen this window.
        </p>
        <code className="t-code" data-testid="install-command"
              style={{ color: "var(--ink)", background: "var(--bg)", padding: "var(--sp-2)" }}>
          sudo apt install ./symbiot_0.1.0_amd64.deb
        </code>
      </div>
    );
  }
  return (
    <div data-testid="step-agent" style={{ display: "grid", gap: "var(--sp-3)" }}>
      <Pill tone="warn">PERMISSION NEEDED</Pill>
      <p className="t-body" style={{ color: "var(--mut)", margin: 0 }}>
        Symbiot is installed but this account may not talk to it. Add yourself
        to the <code className="t-code">symbiot</code> group, then log out and
        back in.
      </p>
      <code className="t-code" data-testid="permission-command"
            style={{ color: "var(--ink)", background: "var(--bg)", padding: "var(--sp-2)" }}>
        sudo usermod -aG symbiot $USER
      </code>
      {presence.detail !== undefined ? (
        <p className="t-meta" data-testid="permission-detail" style={{ color: "var(--dim)", margin: 0 }}>
          {presence.detail}
        </p>
      ) : null}
    </div>
  );
}

function ModeStep({ mode, onPick }: { mode: ViewMode; onPick: (m: ViewMode) => void }) {
  return (
    <div data-testid="step-mode" role="radiogroup" aria-label="View mode"
         style={{ display: "grid", gap: "var(--sp-3)" }}>
      {/* Behaviour 2: "Simple (default) or Pro with one sentence each." */}
      <ModeChoice
        id="simple"
        label="Simple"
        sentence="Plain summaries and one safe button per alert."
        selected={mode === "simple"}
        onPick={onPick}
      />
      <ModeChoice
        id="pro"
        label="Pro"
        sentence="Everything Simple shows, plus raw fields, pids and exact times."
        selected={mode === "pro"}
        onPick={onPick}
      />
    </div>
  );
}

function ModeChoice({
  id, label, sentence, selected, onPick,
}: {
  id: ViewMode;
  label: string;
  sentence: string;
  selected: boolean;
  onPick: (m: ViewMode) => void;
}) {
  return (
    <button
      type="button"
      role="radio"
      aria-checked={selected}
      data-testid={`mode-${id}`}
      onClick={() => onPick(id)}
      style={{
        display: "grid", gap: "var(--sp-1)", textAlign: "left",
        padding: "var(--sp-3)", borderRadius: "var(--r-md)",
        border: `1px solid ${selected ? "var(--ok)" : "var(--ln)"}`,
        background: selected ? "var(--ok-bg)" : "transparent",
        color: "var(--ink)", cursor: "pointer",
      }}
    >
      <span className="t-h3">{label}</span>
      <span className="t-body" style={{ color: "var(--mut)" }}>{sentence}</span>
    </button>
  );
}

function AiStep({
  skipped, onOpenModelSettings,
}: {
  skipped: boolean;
  onOpenModelSettings?: () => void;
}) {
  return (
    <div data-testid="step-ai" style={{ display: "grid", gap: "var(--sp-3)" }}>
      {skipped ? (
        // D-013: AI is optional. The empty state says so in the shell's own
        // words, so a user who skips is not left wondering what they lost.
        <div data-testid="ai-skipped">
          <EmptyState title="No AI model added yet">
            <p className="t-body" style={{ color: "var(--mut)", margin: 0 }}>{NO_MODEL_TEXT}</p>
          </EmptyState>
        </div>
      ) : (
        <p className="t-body" data-testid="ai-offer" style={{ color: "var(--mut)", margin: 0 }}>
          A model can explain alerts in your own words. Symbiot works without
          one — every detection, capture and action is local either way.
        </p>
      )}
      {onOpenModelSettings !== undefined ? (
        <div>
          <Button onClick={onOpenModelSettings}>Add a model</Button>
        </div>
      ) : null}
    </div>
  );
}
