// The PAIRED DEVICES screen — paired-devices-ui behaviours 1 to 6.
//
// Two things about this file are load-bearing.
//
// First, it never calls the Agent. `pairing.revoke_client` is destructive (P2)
// and behaviour 2 routes it through `ActionUI`'s plan → confirm → execute
// path, which `01-frontend/04` owns and which does not exist yet. So the view
// renders the control and hands out a `RevokeProposal`; the sentence the user
// will confirm travels with it, so ActionUI shows the spec's wording rather
// than inventing its own. Nothing here executes, and there is no second
// confirm path competing with ActionUI's.
//
// Second, revoking THIS App's own pairing is the one case that gets its own
// gate (behaviour 3). It is not a destructive action like the others: it locks
// the user out of the machine they are sitting at, and the only way back in is
// physical or SSH access to that machine. A single "are you sure?" is not
// enough warning for an action whose undo requires leaving the App, so it
// takes two deliberate confirmations and the second says, in words, what will
// be lost.
//
// Every client name and fingerprint below is REMOTE (P5). They are rendered as
// text children only. In particular, the machine name is NEVER interpolated
// into the `symbiot pair` command behaviour 4 displays — that is a command the
// user is being told to paste into a root shell.

import { useState } from "react";
import { Button, EmptyState, Pill } from "../../../ui/components";
import { ConfirmDialog, DataTable, type DataColumn } from "../../../ui/composites";
import { Panel } from "../../../ui/primitives";
import { exactTime } from "../../user-layer/plain/format";
import type { PairedClient, PairedRole, RevokeProposal } from "../types";
import { groupFingerprint, lastSeenHint, lastSeenText } from "./fingerprint";

/**
 * Behaviour 4's command, as a constant.
 *
 * It takes no interpolation of any kind. A machine name or hostname spliced in
 * here would be remote data inside a line the user is told to run as root, and
 * `--role owner` is the role the spec names, not one the peer gets to pick.
 */
export const PAIR_COMMAND = "sudo symbiot pair --role owner";

/** Behaviour 2's sentence, verbatim. One function so nothing paraphrases it. */
export function revokeSentence(clientName: string): string {
  return `Revoke ${clientName}? It will be disconnected now and must be paired ` +
    `again to reconnect.`;
}

/**
 * Behaviour 3's consequence, in words. This is the sentence the second
 * confirmation exists for: it has to name what is lost, not restate that the
 * action is irreversible.
 */
export function selfRevokeConsequence(machineName: string): string {
  return `This App will lose access to ${machineName}. You will be signed out of ` +
    `that machine immediately, and the only way back in is to pair again from ` +
    `${machineName} itself.`;
}

export interface PairedDevicesProps {
  agentId: string;
  /** REMOTE: rendered as text, never into a command. */
  machineName: string;
  clients: readonly PairedClient[];
  /** The role THIS App holds on that Agent. A viewer gets no controls. */
  appRole: PairedRole;
  nowMs: number;
  /** Behaviour 2: handed to ActionUI. This view never executes a revoke. */
  onProposeRevoke: (proposal: RevokeProposal) => void;
}

/** Where the self-revoke guard has got to. `null` means it is not running. */
type SelfGuard = null | { clientId: string; step: 1 | 2 };

export function PairedDevices({
  agentId, machineName, clients, appRole, nowMs, onProposeRevoke,
}: PairedDevicesProps) {
  const [guard, setGuard] = useState<SelfGuard>(null);
  const [pairing, setPairing] = useState(false);

  // Behaviour 5: "Viewer-role connections see the list read-only with no
  // revoke control." Not a disabled button — absent. A disabled control still
  // tells the user this is something they could do, and `pairing.revoke_client`
  // would be refused by the Agent with ROLE_FORBIDDEN anyway.
  const canRevoke = appRole === "owner";

  function propose(client: PairedClient): void {
    onProposeRevoke({
      agentId,
      clientId: client.id,
      tool: "pairing.revoke_client",
      args: { client_id: client.id },
      text: revokeSentence(client.name),
      isSelf: client.isThisApp,
    });
  }

  function onRevokeClicked(client: PairedClient): void {
    if (client.isThisApp) {
      // The guard runs BEFORE the proposal, so ActionUI is never handed a
      // self-revoke the user has not been warned about twice.
      setGuard({ clientId: client.id, step: 1 });
      return;
    }
    // Everything else goes straight out. ActionUI's own confirm is the
    // confirmation for an ordinary revoke; a second one here would train the
    // user to click through two identical dialogs.
    propose(client);
  }

  const columns: readonly DataColumn<PairedClient>[] = [
    {
      key: "name",
      title: "Device",
      cell: (c) => (
        <span style={{ display: "inline-flex", gap: "var(--sp-2)", alignItems: "center" }}>
          <span className="t-body">{c.name}</span>
          {/* Behaviour 1's "this App" marker. */}
          {c.isThisApp ? (
            <span className="t-label" data-testid={`this-app-${c.id}`}
                  style={{ color: "var(--info)" }}>
              THIS APP
            </span>
          ) : null}
        </span>
      ),
    },
    {
      key: "role",
      title: "Role",
      cell: (c) => (
        <Pill tone={c.role === "owner" ? "ok" : "neutral"}>{c.role.toUpperCase()}</Pill>
      ),
    },
    {
      key: "fingerprint",
      title: "Fingerprint",
      cell: (c) => (
        <span className="t-code" data-testid={`fingerprint-${c.id}`}>
          {groupFingerprint(c.fingerprint)}
        </span>
      ),
    },
    {
      key: "paired",
      title: "Paired",
      cell: (c) => <span className="t-meta">{exactTime(c.pairedAt)}</span>,
    },
    {
      key: "lastSeen",
      title: "Last seen",
      cell: (c) => {
        const hint = lastSeenHint(c.lastSeenAt, nowMs);
        return (
          <span style={{ display: "inline-flex", gap: "var(--sp-2)", alignItems: "center" }}>
            <span className="t-meta" data-testid={`last-seen-${c.id}`}>
              {lastSeenText(c.lastSeenAt, nowMs)}
            </span>
            {/* Behaviour 6. A hint, not a warning: a device switched off for a
                season is not a finding, but it is worth noticing before you
                decide a pairing is still needed. */}
            {hint === null ? null : (
              <span className="t-label" data-testid={`stale-hint-${c.id}`}
                    style={{ color: "var(--warn)" }}>
                {hint}
              </span>
            )}
          </span>
        );
      },
    },
  ];

  const withActions: readonly DataColumn<PairedClient>[] = canRevoke
    ? [
        ...columns,
        {
          key: "actions",
          title: "Access",
          cell: (c) => (
            <Button tone="hot" onClick={() => onRevokeClicked(c)}>
              {/* The label names the device, so two rows' buttons are
                  distinguishable to a screen reader and to a test. */}
              Revoke access for {c.name}
            </Button>
          ),
        },
      ]
    : columns;

  // `undefined` when the guard is not running OR when the client it was opened
  // for has gone from the list — a revoke that landed from elsewhere while the
  // dialog was open. Either way the dialog must not render: confirming a
  // revoke for a pairing that no longer exists would send a proposal naming a
  // client id the Agent has already forgotten.
  const guarded =
    guard === null ? undefined : clients.find((c) => c.id === guard.clientId);

  return (
    <Panel
      title="PAIRED DEVICES"
      actions={
        canRevoke ? (
          <Button onClick={() => setPairing(true)}>Add machine</Button>
        ) : null
      }
    >
      {appRole === "viewer" ? (
        <p className="t-meta" data-testid="viewer-note"
           style={{ margin: "0 0 var(--sp-3)", color: "var(--mut)" }}>
          You are connected to {machineName} as a viewer. You can see who is
          paired, but only an owner can revoke access.
        </p>
      ) : null}

      {clients.length === 0 ? (
        <EmptyState title={`Nothing is paired with ${machineName}`}>
          <p className="t-body" style={{ margin: 0 }}>
            Pair a device from the machine itself to give it access.
          </p>
        </EmptyState>
      ) : (
        <DataTable
          caption={`Devices paired with ${machineName}`}
          columns={withActions}
          rows={clients}
          rowKey={(c) => c.id}
        />
      )}

      {/* Behaviour 4. The command is shown, never run: this App cannot sudo on
          another machine, and a button that implied it could would be a lie. */}
      {pairing ? (
        <div data-testid="pairing-flow"
             style={{ marginTop: "var(--sp-4)", display: "grid", gap: "var(--sp-2)" }}>
          <h3 className="t-h3" style={{ margin: 0, color: "var(--ink)" }}>
            Add a machine
          </h3>
          <p className="t-body" style={{ margin: 0, color: "var(--ink)" }}>
            Run this on the machine you want to add, then it will appear here:
          </p>
          <code className="t-code" data-testid="pair-command"
                style={{ display: "block", padding: "var(--sp-2) var(--sp-3)",
                         borderRadius: "var(--r-md)", border: "1px solid var(--ln)",
                         background: "var(--bg)", color: "var(--ink)" }}>
            {PAIR_COMMAND}
          </code>
          <div>
            <Button onClick={() => setPairing(false)}>Close</Button>
          </div>
        </div>
      ) : null}

      {/* Behaviour 3's two gates. Both are ours and neither replaces ActionUI:
          only after the second does a proposal leave this view at all. */}
      {guard !== null && guarded !== undefined && guard.step === 1 ? (
        <div style={{ marginTop: "var(--sp-4)" }} data-testid="self-revoke-step-1">
          <ConfirmDialog
            title="Revoke access"
            what={revokeSentence(guarded.name)}
            reversible={false}
            onConfirm={() => setGuard({ clientId: guarded.id, step: 2 })}
            onCancel={() => setGuard(null)}
          />
        </div>
      ) : null}

      {guard !== null && guarded !== undefined && guard.step === 2 ? (
        <div style={{ marginTop: "var(--sp-4)" }} data-testid="self-revoke-step-2">
          <ConfirmDialog
            // The button's own label is the consequence, so the last thing the
            // user clicks is not the word "Confirm".
            title={`Lock this App out of ${machineName}`}
            what={selfRevokeConsequence(machineName)}
            reversible={false}
            onConfirm={() => {
              setGuard(null);
              propose(guarded);
            }}
            onCancel={() => setGuard(null)}
          />
        </div>
      ) : null}
    </Panel>
  );
}
