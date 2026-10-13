# Answering an alert

An alert means Symbiot saw something it could not explain as normal. It is not
a verdict — it is a question put to you, with the evidence attached.

## Read it in order

The card says what happened, why it matters, and what to do. Read those three
first. The technical detail below them is there when you want it, not instead
of a plain answer.

The colour is a shortcut, not the message:

- **ACT NOW** — worth stopping to look at.
- **WATCH** — unusual, probably fine, worth knowing.
- **FYI** — recorded so the history is complete.

The words are always there too, so the alert still reads correctly if you
cannot distinguish the colours.

## Decide

You have four replies, and they mean different things.

**Acknowledge** — "I have seen this, leave it in my list." Use it when you
want to come back to it. The alert stays open.

**Resolve** — "I have dealt with it." Use it after you have actually done
something. The alert closes.

**False positive** — "This was never a problem." Use it when the thing
Symbiot flagged is normal for your machine. This is the useful one: it also
teaches the detector, so you see fewer of these. You can mark something a
false positive even after resolving it, because realising later is normal.

**Take the suggested action** — the card may offer one, like blocking an
address. It will show you exactly what it would do and wait for you to
confirm. Nothing happens until you do.

## What "new" means

Most alerts are about something being new rather than something being bad:
a program reaching a country it has not reached before, a program that has
never accepted connections starting to. New is worth a look precisely because
you know your machine and Symbiot does not.

Symbiot forgets after 90 days, so something that comes back after three months
is new again. That is deliberate — it is new to you too.

## Asking for an explanation

If an alert mentions something you do not recognise, press **Explain**. If you
have configured an AI model it will explain the evidence in more detail; if
you have not, you still get a written explanation for the twenty most common
alert types, because those are templates rather than AI output.

Either way the explanation says which detector found the thing — a rule or a
model — and that the AI only explains findings, it does not make them.

## From the command line

    symbiot alerts                      # what needs attention
    symbiot alerts show <id>            # the full card
    symbiot alerts ack <id>
    symbiot alerts resolve <id>
    symbiot alerts false-positive <id>
