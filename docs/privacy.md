# Privacy: what stays on your machine, and what does not

Symbiot is local-first. This page says exactly what that means, including
where it stops.

## By default, nothing leaves

With a default install and no AI configured, Symbiot makes **no outbound
network requests at all**. Not for updates, not for threat feeds, not for
geographic lookups, not for telemetry. There is no analytics code.

Everything it records stays in `/var/lib/symbiot/`, in a database encrypted
with a key readable only by root.

## What is recorded about you

- Programs that ran: name, path, arguments, who started them, exit status.
- Network connections: which program, which address and port, direction,
  bytes, duration.
- DNS lookups: the name, the program that asked, what it resolved to.
- Alerts, and what you did about them.

That is a detailed record of how you use your computer. It is on your disk
and nowhere else.

## What is never recorded

Secrets are removed before anything is written, not after. Passwords, API
keys, tokens and authorization headers are replaced with a marker, and what
was removed is recorded as a *class* — "an AWS key was removed here" — never
as the value. A record that quotes the secret is a second copy of it.

This happens twice: once where the data is captured, and again before storage.
The second pass exists because the first one could be wrong.

## What leaves if you turn on a cloud AI model

This is the only thing in Symbiot that sends your data anywhere, and it is off
until you turn it on, for each role separately.

When you turn it on for a role, prompts for that role go to that provider.
A prompt contains the question you asked and the evidence Symbiot gathered to
answer it — which can include program names, paths, arguments, addresses and
domain names from your machine.

Before it goes:

- Secrets are removed, with the same classes used for storage, plus any
  patterns you add.
- Hostnames, usernames and private addresses are **kept**, unless you turn on
  host masking. Masking them by default would make answers about your own
  machine useless, so Symbiot asks rather than deciding for you.

While any cloud route is on, the badge in the corner of the window is amber,
and every AI message is labelled with the model and CLOUD. A green badge means
nothing is leaving.

A local model sends nothing, and gets the text unredacted — there is nothing
to protect it from.

## What leaves if you connect another machine

Not in this release. When it exists, pairing exchanges keys directly between
the two machines; there is no Symbiot service in the middle, because there is
no Symbiot service. Remote operation is off by default.

## Removing your data

    sudo apt purge symbiot

That deletes the database and the key. Retention also runs on its own: events
older than 30 days are deleted, and the audit log is kept at least 90 days
whatever you configure — so the record of what was done to your machine
outlives the raw events.

## Where to check rather than trust

- `packaging/LICENSES.md` — every dependency.
- `packaging/KNOWN-LIMITATIONS.md` — what does not work.
- `symbiot status` — what is running and whether anything is routed to cloud.
