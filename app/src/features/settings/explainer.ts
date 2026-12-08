// The `AiExplainer` the alert cards use, backed by a configured endpoint.
//
// The alert path and the Assistant's composer go through the SAME `complete`,
// so there is one place where a question leaves this App and one system prompt
// governing both.
//
// What is sent for an alert is the Agent's own summary and its technical line
// — never the raw events. P6 redacts before write, but an alert's summary is
// the sentence a human already reads on screen, and sending the events behind
// it would widen what goes out without widening what the user can see.

import type { AiChunk, AiExplainer, Alert } from "../user-layer/types";
import { complete } from "./connection";
import { isLocalEndpoint, type AiSettings } from "./ai";

export function describeAlert(alert: Alert): string {
  const a = alert.alert;
  return [
    `Risk: ${a.risk_label} (severity ${a.severity}, ${a.category})`,
    `What: ${alert.summary.what}`,
    alert.summary.why ? `Why: ${alert.summary.why}` : "",
    alert.technical.title ? `Technical: ${alert.technical.title}` : "",
    `Detector: ${alert.detector.type} ${alert.detector.id}`,
  ].filter(Boolean).join("\n");
}

/**
 * An explainer over the configured model.
 *
 * `available()` is false whenever the assistant is off or incompletely
 * configured, which is what every caller already handles — so turning the
 * model off anywhere turns the Explain buttons back into the honest "no model"
 * route rather than into failing requests.
 */
export function createAiExplainer(ai: AiSettings): AiExplainer {
  const endpoint = ai.endpoints.find((e) => e.id === ai.endpointId);
  const ready = ai.enabled && !!endpoint && !!ai.model;

  return {
    available: () => ready,
    explain(target: { alert: Alert }): AsyncIterable<AiChunk> {
      return {
        async *[Symbol.asyncIterator](): AsyncIterator<AiChunk> {
          if (!ready) {
            yield { type: "error", code: "NO_MODEL", message: "No model is configured." };
            return;
          }
          // Said before the answer, so a reader knows where it came from
          // before they read it — "cloud" is a different thing to trust.
          yield {
            type: "model",
            model: ai.model,
            locality: isLocalEndpoint(endpoint) ? "local" : "cloud",
          };
          try {
            const text = await complete(
              ai,
              [{
                role: "user",
                content:
                  "Explain this finding in plain language, then say what you "
                  + "would do about it. Do not claim to have done anything.\n\n"
                  + describeAlert(target.alert),
              }],
              "an alert",
            );
            yield { type: "text", text };
            yield { type: "done" };
          } catch (e) {
            yield {
              type: "error",
              code: "ENDPOINT",
              message: e instanceof Error ? e.message : String(e),
            };
          }
        },
      };
    },
  };
}
