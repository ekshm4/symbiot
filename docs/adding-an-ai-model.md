# Adding an AI model

AI in Symbiot is **optional**. With no model configured, everything else works
exactly the same — you get alerts, the history, the map and the plain-language
summaries, because those come from rules and templates rather than from a
model.

What a model adds is conversation: explaining a finding in more depth, and
drafting things for you to approve.

## Local first

A local model is one running on your own machine — Ollama, LM Studio,
llama.cpp, vLLM. Nothing leaves.

In **Settings → AI → Add model**, give the address, for example
`http://127.0.0.1:11434`. Symbiot works out that it is local from the address
itself: loopback and private network addresses are local, anything else is
cloud.

You can mark a model on your own network as cloud if you want to treat it that
way. You **cannot** mark a public address as local. That is deliberate: being
able to silence the cloud warning on a real cloud endpoint would make every
other promise on this page worthless.

With one model configured, it is used for everything.

## What Symbiot checks when you add one

Adding a model runs a short probe — at most 30 seconds — to find out what it
can actually do: whether it supports tool calling, whether it can produce
structured output, how big its context is and how fast it is.

That decides how Symbiot talks to it. A small model is given at most five
tools at a time, chosen from what is on screen, with simplified descriptions.
A model that cannot do tools at all still works: Symbiot fetches the evidence
itself and asks the model only for the wording.

**A weaker model never gets more access.** The permissions are the same
whichever way Symbiot has to talk to it.

If a model scores too low for a job, Symbiot will not use it for that job and
Settings says why in plain words — "its tool arguments were often invalid",
not a number.

## Cloud models

A cloud model means your prompts leave your machine.

Cloud is **off for every role** until you turn it on, one role at a time. When
you do, Symbiot shows you what would leave before you agree.

What happens on a cloud request:

- **Secrets are removed first** — keys, tokens, passwords, and any patterns
  you have added yourself. The count of what was removed is recorded.
- **Hostnames, usernames and private addresses are NOT removed** unless you
  turn on host masking, because masking them makes answers about your own
  machine useless. The explanation says so rather than implying otherwise.
- **The badge in the corner turns amber** while any cloud route is enabled, and
  every AI message shows the model's name and LOCAL or CLOUD.

## The three roles

- **Explain** — answers questions about a finding. Reads only.
- **Copilot** — drafts things: a rule, a policy, label suggestions. Nothing it
  drafts takes effect until you accept it.
- **Operator** — you describe what you want in plain English and it
  investigates with read tools, then proposes a plan. Every step needs your
  confirmation.

No role can change anything by itself. That is not a setting.

## Keeping a record

`ai.audit_prompts` is off by default; metadata about every AI run is recorded
either way. Turn it on to keep the full prompts locally for review — the
stored copy is the redacted one, so turning on the audit does not put secrets
back on your disk.
