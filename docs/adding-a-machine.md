# Adding a machine

One App can watch several machines. Each machine runs its own Agent and keeps
its own data; the App connects to them and shows you them together.

> **Not in this release.** Pairing and remote connections are specified and
> not built. This page describes what the flow will be, and the App's
> Connections view currently shows only the machine you are sitting at. See
> `../packaging/KNOWN-LIMITATIONS.md`.

## How it will work

On the machine you want to add:

    symbiot pair

That prints a short code and waits. The code is valid for a few minutes.

In the App, open **Connections → Add machine** and type the code. The two ends
verify each other and exchange keys; the keys stay on each machine and never
reach the App's web layer.

## What a paired machine can do

Each connection has a role, and the role is enforced on the Agent, not in the
App:

- **Owner** — everything, including confirming actions.
- **Viewer** — reads events and alerts; cannot change anything.

A remote connection cannot act unless remote operation is explicitly enabled
on the target machine. It is off by default and there is nothing behind the
flag in this release.

## Removing a machine

From Connections, choose the machine and **Revoke**. Revoking is a change to
your machine, so it goes through the same confirm step as anything else: you
will see what it will do before it happens.

Revoking the connection you are currently using asks twice, because the first
confirmation would otherwise disconnect you from the thing you were
confirming with.
