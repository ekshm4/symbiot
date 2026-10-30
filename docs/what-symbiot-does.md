# What Symbiot does

Symbiot watches what the programs on your Linux machine actually do — what
they run, what they connect to, what they read — and tells you when something
looks wrong, in plain language.

It runs entirely on your machine. Nothing is sent anywhere unless you turn on
a cloud AI model, and the app says so in the corner of the window when you
have.

## The two parts

**The Agent** (`symbiotd`) is a background service. It watches the kernel,
decides what matters, and keeps the history in an encrypted database on your
disk.

**The App** is the window you look at. It shows you what the Agent found and
is the only thing that can change anything.

## What it watches

- **Programs starting and stopping** — what ran, what started it, with what
  arguments, and whether it crashed.
- **Network connections** — which program talked to which address, in which
  direction, and whether that destination is new for that program. Byte
  totals are **not** measured yet: the connection poller has no source for
  them, so they are recorded as unknown rather than estimated.
- **USB and disk devices, and network interface changes** — what was plugged
  in or removed, and when a network card changed state.

**DNS lookups are not captured yet.** The event shape exists and the screens
are built, but nothing feeds them, so no lookup is recorded.

## What it tells you

An alert says three things, in this order:

1. **What happened** — "update-helper connected to a server in Moldova."
2. **Why it matters** — "This program has never talked to that country
   before."
3. **What to do** — "Block it if you do not recognise it, or mark it
   expected."

The technical detail is underneath, not instead.

## What it will not do

- **It will not change anything without asking.** Every action that touches
  your machine shows you exactly what it will do and waits for you to confirm.
  This is not a setting you can turn off.
- **It will not act on its own conclusions.** The AI suggests; you decide. If
  you have no AI model configured, everything else works the same.
- **It will not send your data anywhere by default.** Cloud AI is off for
  every role until you turn it on, and when you do it tells you exactly what
  would leave.

## What it does not cover yet

See `../packaging/KNOWN-LIMITATIONS.md`. The short version: encrypted QUIC
traffic is seen but not inspected, and **no geographic database is bundled** —
the map names countries only if you point Symbiot at a City database you
installed yourself, and it says which provider it is using.

Alerts come from rules, and three ship — a program run from /tmp, a program
run from a hidden folder outside your home directory, and a port opened to
your network. They fire on real activity. The ones that would be most useful
need data this build does not capture yet, DNS above all. Alerts survive a
restart: each one is stored in its own row.

The buttons that change things are connected now, with one honest exception.
"Mark it expected" really does mark it, and revoking a paired device really
revokes it. **"Block it" does not yet block**: it works out the firewall rule,
records it, and tells you it was not applied, because changing the firewall
needs a privilege this build does not have. It says so on screen rather than
reporting a block that did not happen — if it told you an address was blocked
when it was not, you would have no way to find out.
