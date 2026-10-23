import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { RulesView } from "./RulesView";

describe("RulesView replay", () => {
  it("runs the Agent replay and renders temporary results", async () => {
    const call = vi.fn(async () => ({
      ok: true,
      output: {
        run_id: "sha256:test",
        event_count: 3,
        generated_alert_count: 1,
        input_truncated: false,
        time_limited: false,
        output_truncated: false,
        alerts: [{ id: "alert-000001", severity: 4, what: "Review curl." }],
        content_matches: { available: true, trust: "unverified", match_count: 2, matched_event_count: 1, truncated: false },
      },
    }));
    render(<RulesView rules={[]} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("run-rules-replay"));
    await waitFor(() => expect(call).toHaveBeenCalledWith("rules.replay", { limit: 100 }, { actor: "human" }));
    expect(screen.getByTestId("rules-replay-result").textContent).toContain("Review curl.");
    expect(screen.getByTestId("rules-replay-result").textContent).toContain("3 events");
    expect(screen.getByTestId("ioc-preview").textContent).toContain("Unverified IOC preview: 2 matches across 1 retained event");
    expect(screen.getByTestId("ioc-preview").textContent).toContain("not an alert or assessment result");
  });
  it("labels a verified IOC match as verified while keeping it a preview", async () => {
    const call = vi.fn(async () => ({ ok: true, output: {
      run_id: "sha256:signed", event_count: 1, generated_alert_count: 0,
      input_truncated: false, output_truncated: false, alerts: [],
      content_matches: { available: true, trust: "verified", match_count: 1,
        matched_event_count: 1, truncated: false },
    } }));
    render(<RulesView rules={[]} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("run-rules-replay"));
    await waitFor(() => expect(screen.getByTestId("ioc-preview").textContent)
      .toContain("Verified IOC preview: 1 match"));
    expect(screen.getByTestId("ioc-preview").textContent).toContain("not an alert or assessment result");
  });
  it("warns when list-backed rules could not be replayed", async () => {
    const call = vi.fn(async () => ({ ok: true, output: {
      run_id: "sha256:lists", event_count: 1, generated_alert_count: 0,
      active_rule_count: 3, evaluated_rule_count: 1, list_rule_count: 2,
      list_evaluation: "unavailable", input_truncated: false, output_truncated: false,
      alerts: [],
    } }));
    render(<RulesView rules={[]} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("run-rules-replay"));
    await waitFor(() => expect(screen.getByTestId("list-replay-unavailable").textContent)
      .toContain("2 rules depend on named lookup lists"));
    expect(screen.getByTestId("rules-replay-result").textContent)
      .toContain("No evaluated rule matched this sample.");
  });
  it.each([
    ["applied", 0, "2 timed rules checked within this sample."],
    ["partial", 1, "1 event had missing or out-of-order times"],
    ["not_applied", 0, "2 timed rules were not checked by this Agent."],
  ])("explains %s correlation coverage", async (state, skipped, message) => {
    const call = vi.fn(async () => ({ ok: true, output: {
      run_id: "sha256:test", event_count: 2, generated_alert_count: 0,
      input_truncated: false, output_truncated: false, alerts: [],
      correlation_rule_count: 2, correlation_evaluation: state,
      correlation_skipped_event_count: skipped,
    } }));
    render(<RulesView rules={[]} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("run-rules-replay"));
    await waitFor(() => expect(screen.getByTestId("rules-replay-result").textContent).toContain(message));
  });

});
