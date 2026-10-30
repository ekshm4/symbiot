// paired-devices-ui behaviours 1 to 5 — the `list_fields`,
// `revoke_via_actionui`, `self_revoke_double_confirm`, `add_machine_hint` and
// `viewer_readonly` tests `tech.md` names (type: component).

import { describe, it, expect, vi } from "vitest";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  PAIR_COMMAND,
  PairedDevices,
  revokeSentence,
  selfRevokeConsequence,
} from "./PairedDevices";
import { CLIENTS, HOSTILE_NAME, mkClient, NOW_MS } from "../fixtures";
import type { PairedClient, RevokeProposal } from "../types";

function setup(over: {
  clients?: readonly PairedClient[];
  appRole?: "owner" | "viewer";
  machineName?: string;
} = {}) {
  const onProposeRevoke = vi.fn<(p: RevokeProposal) => void>();
  render(
    <PairedDevices
      agentId="pi-1"
      machineName={over.machineName ?? "raspberry pi"}
      clients={over.clients ?? CLIENTS}
      appRole={over.appRole ?? "owner"}
      nowMs={NOW_MS}
      onProposeRevoke={onProposeRevoke}
    />,
  );
  return { onProposeRevoke };
}

describe("list_fields", () => {
  it("shows name, role, grouped fingerprint, paired date and last seen", () => {
    setup();

    expect(screen.getByText("ek-phone")).toBeInTheDocument();
    // Role, per row and not one global value.
    const phoneRow = screen.getByText("ek-phone").closest("tr");
    expect(phoneRow).not.toBeNull();
    expect(within(phoneRow as HTMLElement).getByText("VIEWER")).toBeInTheDocument();
    expect(within(phoneRow as HTMLElement).queryByText("OWNER")).toBeNull();

    // Behaviour 1's "groups of four", not the raw run of hex.
    expect(screen.getByTestId("fingerprint-c-phone")).toHaveTextContent("0f1e 2d3c 4b5a 6978");
    expect(screen.getByTestId("fingerprint-c-phone")).not.toHaveTextContent("0f1e2d3c");

    expect(phoneRow).toHaveTextContent("2026-07-01 09:30:00 UTC");
    // Last seen 2026-10-07T18:05Z against a `nowMs` of 2026-10-08T12:00Z.
    expect(screen.getByTestId("last-seen-c-phone")).toHaveTextContent("17 hours ago");
    // The column is per row, not one value reused: the quiet client reads
    // differently in the same render.
    expect(screen.getByTestId("last-seen-c-old")).toHaveTextContent("160 days ago");
  });

  it("marks this App's own pairing, and only that one", () => {
    setup();

    expect(screen.getByTestId("this-app-c-this")).toHaveTextContent("THIS APP");
    // The absence half: a marker on every row would be no marker at all, and
    // the self-revoke guard keys off exactly this fact.
    expect(screen.queryByTestId("this-app-c-phone")).toBeNull();
    expect(screen.queryByTestId("this-app-c-old")).toBeNull();
    expect(screen.getAllByText("THIS APP")).toHaveLength(1);
  });

  it("shows the staleness hint only on the client that has gone quiet", () => {
    setup();

    expect(screen.getByTestId("stale-hint-c-old")).toHaveTextContent("not seen for 3 months");
    expect(screen.queryByTestId("stale-hint-c-this")).toBeNull();
    expect(screen.queryByTestId("stale-hint-c-phone")).toBeNull();
  });

  it("says so when nothing is paired, rather than drawing an empty table", () => {
    setup({ clients: [] });

    expect(screen.getByText("Nothing is paired with raspberry pi")).toBeInTheDocument();
    // An empty table and a table whose load failed look the same.
    expect(screen.queryByRole("table")).toBeNull();
    expect(screen.queryByText("ek-phone")).toBeNull();
  });

  it("renders a hostile device name and fingerprint as text (P5)", () => {
    const { container } = render(
      <PairedDevices
        agentId="pi-1"
        machineName="raspberry pi"
        clients={[mkClient({ id: "evil", name: HOSTILE_NAME, fingerprint: HOSTILE_NAME })]}
        appRole="owner"
        nowMs={NOW_MS}
        onProposeRevoke={vi.fn()}
      />,
    );

    expect(screen.getByText(HOSTILE_NAME)).toBeInTheDocument();
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("[onerror]")).toBeNull();
    // The escaped form is what reached the markup — asserting only "no <img>"
    // would also hold for a view that dropped the name entirely.
    expect(container.innerHTML).toContain("&lt;img src=x onerror=");
  });
});

describe("revoke_via_actionui", () => {
  it("hands a pairing.revoke_client proposal out with the spec's sentence", async () => {
    const { onProposeRevoke } = setup();

    expect(onProposeRevoke).not.toHaveBeenCalled();
    await userEvent.click(
      screen.getByRole("button", { name: "Revoke access for ek-phone" }),
    );

    expect(onProposeRevoke).toHaveBeenCalledTimes(1);
    expect(onProposeRevoke).toHaveBeenCalledWith({
      agentId: "pi-1",
      clientId: "c-phone",
      tool: "pairing.revoke_client",
      args: { client_id: "c-phone" },
      text: "Revoke ek-phone? It will be disconnected now and must be paired " +
        "again to reconnect.",
      isSelf: false,
    });
    expect(revokeSentence("ek-phone")).toBe(onProposeRevoke.mock.calls[0][0].text);
  });

  it("does not confirm an ordinary revoke itself — that is ActionUI's job", async () => {
    const { onProposeRevoke } = setup();
    await userEvent.click(
      screen.getByRole("button", { name: "Revoke access for ek-phone" }),
    );

    // A second confirm path here would mean the user clicks through two
    // dialogs saying the same thing, which is how people learn to click
    // through the one that mattered.
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.queryByTestId("self-revoke-step-1")).toBeNull();
    // And nothing was executed: the view calls the Agent for nothing at all.
    expect(onProposeRevoke).toHaveBeenCalledTimes(1);
  });

  it("targets the row that was clicked", async () => {
    const { onProposeRevoke } = setup();
    await userEvent.click(
      screen.getByRole("button", { name: "Revoke access for old-tablet" }),
    );

    expect(onProposeRevoke.mock.calls[0][0].clientId).toBe("c-old");
    expect(onProposeRevoke.mock.calls[0][0].clientId).not.toBe("c-phone");
  });
});

describe("self_revoke_double_confirm", () => {
  it("takes two confirmations, and the second says what will be lost", async () => {
    const { onProposeRevoke } = setup();

    await userEvent.click(
      screen.getByRole("button", { name: "Revoke access for ek-laptop (this App)" }),
    );

    // One click is not enough. Nothing has left the view.
    const step1 = screen.getByTestId("self-revoke-step-1");
    expect(step1).toHaveTextContent(revokeSentence("ek-laptop (this App)"));
    expect(screen.queryByTestId("self-revoke-step-2")).toBeNull();
    expect(onProposeRevoke).not.toHaveBeenCalled();

    await userEvent.click(within(step1).getByRole("button", { name: "Revoke access" }));

    // Two clicks is still not enough: the second confirmation is now asking,
    // and it is the one that names the consequence in words.
    const step2 = screen.getByTestId("self-revoke-step-2");
    expect(step2).toHaveTextContent("This App will lose access to raspberry pi");
    expect(step2).toHaveTextContent("the only way back in is to pair again from raspberry pi");
    expect(step2).toHaveTextContent(selfRevokeConsequence("raspberry pi"));
    expect(onProposeRevoke).not.toHaveBeenCalled();

    // The last thing clicked is not the word "Confirm" — it is the outcome.
    await userEvent.click(
      within(step2).getByRole("button", { name: "Lock this App out of raspberry pi" }),
    );
    expect(onProposeRevoke).toHaveBeenCalledTimes(1);
    expect(onProposeRevoke.mock.calls[0][0]).toMatchObject({
      clientId: "c-this",
      isSelf: true,
    });
  });

  it("abandons the whole thing when either step is cancelled", async () => {
    const { onProposeRevoke } = setup();
    const open = () =>
      userEvent.click(
        screen.getByRole("button", { name: "Revoke access for ek-laptop (this App)" }),
      );

    await open();
    await userEvent.click(
      within(screen.getByTestId("self-revoke-step-1")).getByRole("button", { name: "Cancel" }),
    );
    expect(screen.queryByTestId("self-revoke-step-1")).toBeNull();
    expect(onProposeRevoke).not.toHaveBeenCalled();

    // Cancelling the SECOND step must not leave the first one's consent
    // banked: reopening starts at step 1 again.
    await open();
    await userEvent.click(
      within(screen.getByTestId("self-revoke-step-1")).getByRole("button", { name: "Revoke access" }),
    );
    await userEvent.click(
      within(screen.getByTestId("self-revoke-step-2")).getByRole("button", { name: "Cancel" }),
    );
    expect(screen.queryByTestId("self-revoke-step-2")).toBeNull();
    expect(onProposeRevoke).not.toHaveBeenCalled();

    await open();
    expect(screen.getByTestId("self-revoke-step-1")).toBeInTheDocument();
    expect(screen.queryByTestId("self-revoke-step-2")).toBeNull();
  });

  it("does not gate any other device behind two confirmations", async () => {
    const { onProposeRevoke } = setup();
    await userEvent.click(
      screen.getByRole("button", { name: "Revoke access for ek-phone" }),
    );

    // The negative half of the whole behaviour. A view that ran the guard for
    // every row would pass the two tests above while making every revoke a
    // three-click chore — and the "this App" warning would stop meaning
    // anything.
    expect(screen.queryByTestId("self-revoke-step-1")).toBeNull();
    expect(screen.queryByTestId("self-revoke-step-2")).toBeNull();
    expect(onProposeRevoke).toHaveBeenCalledTimes(1);
  });
});

describe("add_machine_hint", () => {
  it("shows the command to run on the other machine", async () => {
    setup();

    // Not on screen until asked for: a root command sitting permanently in a
    // panel is a root command someone pastes without reading.
    expect(screen.queryByTestId("pair-command")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Add machine" }));

    expect(screen.getByTestId("pair-command")).toHaveTextContent(
      "sudo symbiot pair --role owner",
    );
    expect(PAIR_COMMAND).toBe("sudo symbiot pair --role owner");
  });

  it("never splices a remote name into the command (P5)", async () => {
    setup({ machineName: HOSTILE_NAME });
    await userEvent.click(screen.getByRole("button", { name: "Add machine" }));

    const cmd = screen.getByTestId("pair-command");
    // The command is a constant. A hostname or machine name interpolated here
    // would be remote data inside a line the user is told to run as root.
    expect(cmd).toHaveTextContent("sudo symbiot pair --role owner");
    expect(cmd.textContent).not.toContain("img");
    expect(cmd.textContent).toBe(PAIR_COMMAND);
  });

  it("closes again", async () => {
    setup();
    await userEvent.click(screen.getByRole("button", { name: "Add machine" }));
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(screen.queryByTestId("pair-command")).toBeNull();
  });
});

describe("viewer_readonly", () => {
  it("shows the list but no revoke control at all", () => {
    setup({ appRole: "viewer" });

    // The list is still there — a viewer is entitled to see who can reach the
    // machine. This assertion is why the test cannot pass on an empty render.
    expect(screen.getByRole("table")).toBeInTheDocument();
    expect(screen.getByText("ek-phone")).toBeInTheDocument();
    expect(screen.getByTestId("fingerprint-c-phone")).toHaveTextContent("0f1e 2d3c");
    expect(screen.getByTestId("stale-hint-c-old")).toBeInTheDocument();

    // Absent, not disabled. A disabled button still says "this is yours to do",
    // and the Agent would refuse the call with ROLE_FORBIDDEN anyway.
    expect(screen.queryByRole("button", { name: /Revoke access/ })).toBeNull();
    expect(screen.queryByRole("button", { name: "Add machine" })).toBeNull();
    expect(screen.getByTestId("viewer-note")).toHaveTextContent("only an owner can revoke");
  });

  it("gives an owner the controls the viewer does not get", () => {
    setup({ appRole: "owner" });
    // The other half: without this, a component that rendered no buttons for
    // anyone would pass `viewer_readonly`.
    expect(
      screen.getByRole("button", { name: "Revoke access for ek-phone" }),
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Add machine" })).toBeInTheDocument();
    expect(screen.queryByTestId("viewer-note")).toBeNull();
  });
});
