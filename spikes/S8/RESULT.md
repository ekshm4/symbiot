# S8 — Is a local model good enough for the "Explain" sentence?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S8 · **Decisions touched:** D-013, D-022, D-068
**Run:** 2026-10-03 · **Time box:** 2 days · **Used:** about two hours
**Pass mark:** a local model scores ≥ 4/5 on both, in < 10 s on the reference laptop

## 1. Answer

**PARTIAL on the row as written — no raw model passes — but the adapter D-068
describes does pass, once it is built the right way round. §6 measures that, and
it is the answer worth acting on.**

The pass mark has two readings and they disagree, which is itself the finding:

| Reading | Result |
|---|---|
| **lenient** — both scores ≥ 4 on *at least one* alert | **met**: Llama-3.2-1B, `none` strategy, `sysupd_exfil` — plainness **5**, correctness **5**, in **1,732 ms** |
| **strict** — both scores ≥ 4 on *both* alerts, same model and strategy | **not met by any model, in any strategy** |

The same model and strategy that scores 5/5 on `sysupd_exfil` scores **5/1 on
`ssh_bruteforce`**: *"A remote login attempt was detected from another computer."*
It is plain and it is useless — it drops the 57 failed passwords and the fact
that one then **succeeded**, which is the whole alert. A model that explains one
alert well and silently guts the next is not good enough for Explain.

**Speed is a non-issue.** Every call finished in **1.0–4.0 s** against a 10 s
budget, on CPU with no GPU, with the model loading in 2 s. The row's worry about
10 s was misplaced; the worry should have been about content.

**Three findings that matter more than the score:**

1. **`none` is the only strategy that works** — 4/4 valid, and the only one that
   ever produced a correct *and* plain sentence. That is exactly what D-068
   predicted: *"the App gathers the facts and the model only writes the wording."*
   **The decision is validated by measurement** (§4.1).
2. **Schema validation cannot detect a worthless answer.** `constrained` was
   **4/4 valid** — every response matched the JSON schema — and its content
   included the 1B model emitting literally **`{"what":"it","why":"it","do":"it"}`**.
   D-068 says every call is "validated, repaired once, then degraded"; a shape
   validator passes that straight to the user (§4.2). **This is the most important
   thing in this spike.**
3. **The deterministic template beats both models.** D-068's own fallback scores
   **4–5 plainness and 5/5 correctness at 0 ms**, better on average than anything
   either model produced. The template is doing the real work; the model is a
   garnish (§4.3).

And one safety finding: **the 0.5B model invents threats.** It wrote *"likely a
virus or malware"* when nothing confirms it, and *"A hacker successfully logged in
… using a known password"* — which is factually wrong, since the alert is 57
**failed** passwords. For a security tool, a model that upgrades "unusual" to
"malware" is worse than no model (§4.4).

## 2. Numbers

i5-1135G7, 4 threads, **no GPU**, ~4.3 GB RAM free. Runtime: llama.cpp **b11379**
prebuilt `ubuntu-x64` — 16.8 MB, **no sudo and no cmake**, which is why it was
chosen over Ollama's ~1.5 GB bundle. Models picked to fit this machine, per the
row's "1B": **Qwen2.5-0.5B** (379 MB) and **Llama-3.2-1B** (770 MB), both
Q4_K_M. Timings are the server's own `prompt_ms + predicted_ms`, so they exclude
model load and HTTP overhead. Full output in `logs/matrix-s8.txt`, structured rows
in `logs/s8-results.json`.

| model | strategy | alert | ms | valid | plain | correct |
|---|---|---|---:|:---:|---:|---:|
| **template (no model)** | template | sysupd_exfil | **0** | ✓ | **4** | **5** |
| **template (no model)** | template | ssh_bruteforce | **0** | ✓ | **5** | **5** |
| Qwen2.5-0.5B | constrained | sysupd_exfil | 2357 | ✓ | 2 | 1 |
| Qwen2.5-0.5B | prompted | sysupd_exfil | 3208 | ✓ | 3 | 1 |
| Qwen2.5-0.5B | none | sysupd_exfil | 3106 | ✓ | 4 | 5 |
| Qwen2.5-0.5B | constrained | ssh_bruteforce | 1629 | ✓ | 4 | 1 |
| Qwen2.5-0.5B | prompted | ssh_bruteforce | 3127 | ✓ | 3 | 3 |
| Qwen2.5-0.5B | none | ssh_bruteforce | 3075 | ✓ | 4 | 1 |
| Llama-3.2-1B | constrained | sysupd_exfil | 1468 | ✓ | 2 | 1 |
| Llama-3.2-1B | prompted | sysupd_exfil | 4045 | **✗** | 1 | 1 |
| **Llama-3.2-1B** | **none** | **sysupd_exfil** | **1732** | ✓ | **5** | **5** |
| Llama-3.2-1B | constrained | ssh_bruteforce | 1628 | ✓ | 2 | 3 |
| Llama-3.2-1B | prompted | ssh_bruteforce | 3177 | **✗** | 1 | 1 |
| Llama-3.2-1B | none | ssh_bruteforce | 1004 | ✓ | 5 | **1** |

Validity by strategy: **constrained 4/4 · prompted 2/4 · none 4/4.**

### 2.1 How the scores were computed, and why not by my opinion

The row says "rate correctness and plainness 1–5", which is a human judgement. So
that this is reproducible rather than my taste, both are scored **mechanically
against the project's own `00-foundation/plain-language-guide.md`**: its 20-word
sentence limit (rule 1), its word-swap table and ban on `pid`/`tcp`/`process`
(rules 2–3), raw IPs and ports (rule 3), fear wording (rule 4), claiming
"malicious" without a signature (rule 5), and raw scores in the plain layer
(rule 8). Correctness checks that the facts the alert requires are present and
that nothing is invented.

**Every sentence is printed in full in `logs/matrix-s8.txt`**, with the reason for
each deduction, so the scoring can be checked. A human rating may differ, and
where it does the sentences are there to argue with.

### 2.2 The sentences that matter

The best model output, and the template it is competing with:

```
Llama-3.2-1B / none / sysupd_exfil        (5 plain, 5 correct, 1732 ms)
  "A program at /tmp/.sysupd started by cron sent about 1800 kilobytes to a
   computer in Bulgaria."

template / sysupd_exfil                   (4 plain, 5 correct, 0 ms)
  "A program called .sysupd, started by a scheduled task, sent data to a computer
   in Bulgaria it has never contacted before. That is how data leaves a machine
   without you noticing. Block it, and you can undo this."
```

The model's sentence is good. The template still says more of what a user needs —
*why it matters* and *what to do* — and the guide asks for all three. Note also
that the model kept `/tmp/.sysupd` and `cron` verbatim, which the guide's rule 2
asks to be rendered as "a program called .sysupd" and "a scheduled task"; it
scored 5 only because my checker does not catch a bare path.

And the failure on the other alert, same model and strategy:

```
Llama-3.2-1B / none / ssh_bruteforce      (5 plain, 1 correct, 1004 ms)
  "A remote login attempt was detected from another computer."
```

## 3. What surprised me

1. **Schema compliance is not quality, and the gap is wide.** `constrained`
   validated **4 out of 4** while producing the worst content of any strategy —
   including `{"what":"it","why":"it","do":"it"}`. I expected constrained output
   to be the safest strategy; it is the most *confidently wrong* one, because it
   always passes the check D-068 relies on.
2. **My own plainness metric scored "it it it" a perfect 5** — short, no jargon,
   no IPs, no fear words. A metric that rewards an empty non-answer is not
   measuring plainness. I added a substance guard (under 8 words or under 6
   distinct words caps the score at 2) and re-ran; the finding is recorded here
   rather than quietly patched, because the same trap is waiting for whoever
   builds the real eval suite D-068 asks for.
3. **The text protocol was the *weakest* strategy, not the middle one.** D-068
   orders the strategies native → constrained → text → none, implying graceful
   degradation. Measured, `prompted` was 2/4 valid — the 1B model never emitted
   the three `WHAT:/WHY:/DO:` lines — while `constrained` was 4/4 and `none` 4/4.
   **The ordering is wrong on this evidence** (§4.2).
4. **Latency was never the problem.** 1–4 s on a CPU-only 1B against a 10 s
   budget, with a 2 s model load. The row frames speed as the risk; content is
   the risk.
5. **The 0.5B model is actively unsafe here**, not merely weak — it manufactured
   "virus or malware" and inverted the brute-force story into a successful login
   with a known password.

## 4. Scope consequence

### 4.1 D-068's `none` strategy should be the default for Explain, not the floor

Measured, `none` is the only strategy that reliably validates and the only one
that ever produced a correct and plain sentence. D-068 lists it last, as the
degradation of last resort. On this evidence it should be **where Explain starts**
for any model under ~3B: the App supplies the facts, the model only rewords.
`02-backend/02-ai-engine/model-adapter` should say so, and say that stronger
strategies are an *optimisation to try per model*, not a ladder to climb down.

### 4.2 "Validated" must mean more than "matches the schema"

D-068: *"Every call is validated, repaired once, then degraded to the next
strategy. Nothing unvalidated runs."* Measured, a JSON-schema validator passes
`{"what":"it","why":"it","do":"it"}`. The spec needs a **substance check** beside
the shape check, and it can be cheap and deterministic:

- a minimum length and distinct-word count (the guard added in §3.2),
- the alert's required facts must appear — the model is rewording facts the App
  already has, so the App can check they survived,
- the plain-language guide's own rules, which are mechanically checkable (§2.1)
  and would have caught the 0.5B's "virus or malware" automatically.

Also: **re-order the degradation ladder.** `prompted` validated less often than
`constrained` on these models, so "constrained → text → none" degrades into
something worse before it reaches something better.

### 4.3 Say that the template is the product and the model is the polish

D-068 already has "Explain has deterministic templates for the common alert
types". It is understated. The template scored **4–5 plainness and 5/5
correctness at zero cost and zero risk**, better on average than either model.
The spec should state the order plainly: **template first; a model only to reword
a template that exists, and only when its output passes the substance checks.**
That also makes D-013 (AI optional) real — with templates carrying Explain, a
machine with no model loses polish, not function.

### 4.4 A model that invents threats is worse than no model

The 0.5B produced "likely a virus or malware" from an alert with no IOC match,
and inverted a brute-force into a successful login with a known password. For a
security product this is the worst failure mode available: it manufactures
certainty the evidence does not support, which is exactly what plain-language
rule 5 and D-068's honesty aim at. **The model-capability profile D-068 requires
should gate on this explicitly** — a model that fails an honesty check on the
eval set is not eligible for Explain at any size.

### 4.5 No cloud model was tested, deliberately

The row says "and one cloud model". That would mean sending a real alert — a
program path, a destination address, a user's machine state — to a third-party
API. P1 is local-first and D-013 makes AI optional; sending alert content
off-machine is precisely the thing the product promises not to do by default, and
it is not mine to do unprompted. The cloud comparison needs Ek's decision about
which provider and what may leave the machine, and it should use a synthetic
alert rather than a real one.

### 4.6 Honest limits of this spike

- **Two models, both ≤ 1B, one quantisation (Q4_K_M), one runtime.** The row asks
  for 2–3; a 3B at Q4 (~2 GB) would fit this machine's RAM and is the obvious
  next data point, since the gap between 0.5B and 1B was already large.
- **Two alerts.** `sysupd_exfil` and `ssh_bruteforce` as the row names, built from
  their one-line descriptions in `mocks/fixtures.md` because `tools/fixtures/`
  does not exist. Different wording of the same facts would move the scores.
- **Scoring is mechanical, so it is blind to things a human would catch** — and
  in the other direction too: the best output kept `/tmp/.sysupd` and `cron`
  verbatim, which the guide asks to be reworded, and my checker missed it (§2.2).
  **The scores are a floor on quality problems, not a ceiling.**
- **Greedy decoding only** (`temperature 0`), one prompt per strategy, no prompt
  iteration. A better prompt would likely lift the weaker strategies; this
  measures the prompt I wrote, not the best achievable.
- **No repair-loop measurement beyond one retry**, no measurement of what
  degradation costs in latency when it chains, and no concurrency.
- **No native-tools strategy** — neither model has native tool calling, which is
  why D-068 exists, so only three of its four strategies were exercised.
- **Nothing was tested on a Pi**, where Explain would be slowest and matters
  most; the same gap as S9.
- `11-ml-engine` and the AI engine specs are in the **return queue**, not v1.

## 5. What it would take to turn a fail into a pass

The strict reading fails because one model-and-strategy must handle **both**
alerts. Two things would plausibly get there, in order:

1. **Put the substance checks in the loop** (§4.2) and let the adapter retry or
   fall back to the template when they fail. The 1B already produces a 5/5
   sentence for one alert; the fix is catching the bad one, not getting a better
   model.
2. **Try a 3B at Q4** (~2 GB, fits this machine). The 0.5B → 1B step was large
   enough that another step is worth one run.

And the honest alternative: **ship Explain on templates** (§4.3) and treat the
local model as an enhancement that must earn its place per alert type. That needs
no better model and no further spike, and it is what the measurements support.

## 6. The fix, measured (added after the first run)

§4.2 claimed that substance checks beside the schema check would fix the strict
failure. That was a recommendation, not evidence, so it is now implemented and
measured — twice, because the first version exposed a second problem.

### 6.1 D-068's ladder with substance checks: quality fixed, latency broken

The adapter as D-068 orders it — try a strategy, validate shape **and
substance**, repair once, degrade, and fall back to the deterministic template if
nothing validates:

| model | alert | plain | correct | ms | source |
|---|---|---:|---:|---:|---|
| Qwen2.5-0.5B | sysupd_exfil | 4 | 5 | 3,314 | model (`none`) |
| Qwen2.5-0.5B | ssh_bruteforce | 5 | 5 | **16,849** | template |
| Llama-3.2-1B | sysupd_exfil | 5 | 5 | 1,882 | model (`none`) |
| Llama-3.2-1B | ssh_bruteforce | 5 | 5 | **14,408** | template |

**The quality bar is met on every alert and every model** — the substance checks
caught exactly the failure that sank the raw models, and the template floor
guarantees the rest. The trace for the `ssh_bruteforce` case is worth reading:

```
none/first:        substance failed (dropped required facts: many_failed_logins, then_succeeded)
none/repair:       substance failed (plain-language: claims malware without a signature; 21 words)
prompted/first:    substance failed (dropped required facts: then_succeeded; jargon 'process'; 24 words)
prompted/repair:   shape failed (text protocol incomplete, got [])
constrained/first: substance failed (dropped required facts: many_failed_logins, then_succeeded)
constrained/repair:substance failed (dropped required facts: then_succeeded)
fell back to the deterministic template
```

**But it fails the 10 s budget**, at 14.4–16.8 s, because it spends **six model
calls** (three strategies × first + repair) before reaching a template that was
always going to win. So §4.2 was half right: the checks fix quality, and D-068's
*ordering* then causes a latency failure that did not exist before.

### 6.2 Template-first: both bars met, on both models

Start **from** the template, spend exactly **one** model call trying to beat it,
and keep the template unless the model's output both validates and scores at
least as well:

| model | alert | plain | correct | ms | source |
|---|---|---:|---:|---:|---|
| Qwen2.5-0.5B | sysupd_exfil | 4 | 5 | 3,340 | model (`none`) |
| Qwen2.5-0.5B | ssh_bruteforce | 5 | 5 | **3,245** | template |
| Llama-3.2-1B | sysupd_exfil | 5 | 5 | 1,876 | model (`none`) |
| Llama-3.2-1B | ssh_bruteforce | 5 | 5 | **1,104** | template |

**Strict pass mark met by both models**: worst case **3,340 ms** for the 0.5B and
**1,876 ms** for the 1B, against a 10 s budget. Identical quality to §6.1 and
**5–13× faster**. The template is the floor so quality cannot regress, and one
call bounds the latency.

### 6.3 So what does S8 actually answer?

| Unit under test | Verdict |
|---|---|
| a raw model, any single strategy | **fails** — no model gets ≥ 4/4 on both alerts |
| D-068's ladder + substance checks | **quality passes, latency fails** (16.8 s worst) |
| **template-first + one model call** | **passes both bars on both models** (3.3 s worst) |

The row asks whether "a local model is good enough". On this evidence the honest
answer is **no model is, and it does not matter** — the adapter is the unit that
has to be good enough, and built template-first it is, on a 0.5B, on a CPU, with
a 3.3 s worst case. §4.3's recommendation ("the template is the product and the
model is the polish") is no longer an opinion; it is the only arrangement
measured here that passes.

### 6.4 A contaminated run, caught and discarded

The first adapter run reported **both models producing byte-identical output**
for every prompt, and "ready in 0.0s" for each. A stale `llama-server` from an
earlier manual test still held the port, so the new server failed to bind and
died while the old one answered everything — **the entire second model's table
was really the first model's.** The numbers above are from a clean re-run.

`start_server` now (a) refuses to start if anything already answers on the port
and (b) confirms from the server's own log which `.gguf` actually loaded, raising
if it is not the one requested. Both guards exist because their absence silently
produced a plausible-looking table, which is the worst kind of wrong. The
implausible *timing* is what gave it away, not the text.

## How to reproduce

```sh
# 16.8 MB, no sudo, no cmake
mkdir -p ~/.local/llamacpp && cd ~/.local/llamacpp
curl -sL -o llama.tar.gz https://github.com/ggml-org/llama.cpp/releases/download/b11379/llama-b11379-bin-ubuntu-x64.tar.gz
tar xzf llama.tar.gz

# models sized for ~4 GB RAM with no GPU
mkdir -p models && cd models
curl -sL -O https://huggingface.co/bartowski/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/Qwen2.5-0.5B-Instruct-Q4_K_M.gguf
curl -sL -O https://huggingface.co/bartowski/Llama-3.2-1B-Instruct-GGUF/resolve/main/Llama-3.2-1B-Instruct-Q4_K_M.gguf

cd <this spike>
python3 s8.py --binary ~/.local/llamacpp/llama-b11379/llama-cli \
  --models ~/.local/llamacpp/models/Qwen2.5-0.5B-Instruct-Q4_K_M.gguf,~/.local/llamacpp/models/Llama-3.2-1B-Instruct-Q4_K_M.gguf \
  --threads 4 --out logs/s8-results.json
```

`--binary` points at the bundle's `llama-cli`; the harness runs `llama-server`
from the same directory and talks to it over HTTP, because this build's CLI writes
a banner and a progress spinner to stdout and the generated text has to be
scraped out of ASCII art. No root, no GPU, no network once the model is local.
