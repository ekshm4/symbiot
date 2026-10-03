# S9 — Can isolation-forest scoring and training run on a Pi?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S9 · **Decision touched:** — (see §4.1)
**Run:** 2026-10-03 · **Time box:** 1 day · **Used:** about an hour
**Pass mark:** within budget; the fixture event scores below −0.50

## 1. Answer

**PARTIAL.** Every budget is met on this laptop, and all five acceptance checks
pass. But the row asks about a **Pi**, and there is no Pi here — so the honest
answer splits in two:

- **Training is not a risk, by about five orders of magnitude.** 200 trees on
  10,000 events takes **3.5 ms** against a 60 s laptop budget and a **4 min Pi**
  budget. Even with the subsampling removed — training every tree on all 9,600
  fit rows — it is **95.9 ms**. The Pi would have to be ~75,000× slower to miss.
  The budget's wording implies a cost model that does not match an isolation
  forest (§4.2).
- **Scoring is the one budget at risk, and it is close.** p99 is **11.62 µs**
  against **50 µs** — a margin of **4.3×**. A Cortex-A72 core at 1.5 GHz is
  commonly **4–6× slower** than this Tiger Lake core on pointer-chasing work, so
  **200 trees on a Pi 4 may or may not make 50 µs.** I cannot call it without the
  hardware.

**The useful finding is that this is fixable with a dial the spec already has.**
Scoring is linear in tree count at ~46 ns per tree, and across 25 → 400 trees the
**detection quality does not move**: the `sysupd_exfil` score stays between
−0.7239 and −0.7436, and the flagged rate is identical at 4.11%. At **50 trees**
the margin is **20×** instead of 4.3×, with the fixture event scoring −0.7358 —
marginally *better* than at 200. On this fixture, `trees = 200` costs 4× the
scoring headroom and buys nothing measurable (§4.1).

Both acceptance criteria that are about correctness rather than speed pass
cleanly: `sysupd_exfil` scores **−0.7309** (needs < −0.50, mean normal is
−0.4694), and the flagged rate is **4.11%** against a configured contamination of
4.00%, inside the ±1% the section requires.

## 2. Numbers

Measured on one core (`taskset -c 0`) at `nice 19`, as `model-training`
behaviour 1 specifies, on the i5-1135G7. Rust, no dependencies — the question is
whether the *Agent's* implementation fits a Pi, so a sklearn number would say
nothing. Raw rows in `logs/matrix-s9.jsonl`, full output in
`logs/run-default.txt`.

### 2.1 Against the budget

| Budget (`03-agent/11-ml-engine/SECTION.md`) | Measured | Verdict |
|---|---|---|
| scoring < 50 µs per eligible event | **11.62 µs p99** (9.25 µs p50) | **met, 4.3× margin** |
| training 200 trees on 10k events < 60 s on a laptop | **3.5 ms** | met, ~17,000× |
| training < 4 min on a Pi 4 | **not measured — no Pi** | would need ~75,000× slowdown to miss |
| RSS < 100 MB during training | **5.0 MB peak** | met, 20× |
| `sysupd_exfil` scores below −0.50 | **−0.7309** | met |
| flagged rate within ±1% of contamination | **4.11%** vs 4.00% | met |

### 2.2 Tree count is the scoring dial, and quality is flat across it

Each row is a full run; 120,000 scored events each.

| trees | score p50 | score p99 | ns per tree | train | `sysupd_exfil` | mean normal | flagged | margin vs 50 µs |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 25 | 0.84 µs | 1.14 µs | 33.6 | 0.7 ms | −0.7239 | −0.4812 | 4.11% | **43.7×** |
| 50 | 2.04 µs | 2.48 µs | 40.9 | 1.1 ms | **−0.7358** | −0.4777 | 4.11% | **20.2×** |
| 100 | 4.42 µs | 5.31 µs | 44.1 | 1.9 ms | −0.7436 | −0.4708 | 4.11% | 9.4× |
| **200** (specced) | 9.25 µs | **11.62 µs** | 46.3 | 3.5 ms | −0.7309 | −0.4694 | 4.11% | **4.3×** |
| 400 | 19.31 µs | 24.91 µs | 48.3 | 6.1 ms | −0.7283 | −0.4680 | 4.11% | 2.0× |

Scoring is linear in trees; nothing else about it matters at this scale. The
`sysupd_exfil` score varies by 0.02 across a 16× range of tree counts and the
flagged rate does not vary at all.

### 2.3 Where the scoring time is not

I expected the leaf path-length correction to dominate: `c(n)` is two `ln()` calls
and a division, and the naive implementation runs it at every leaf on every
traversal — 200 times per scored event. Precomputing it at build time is the
obvious fix.

**It was worth 1.07×** (p99 11.57 µs naive → 10.83 µs cached), not the 2–3× I
predicted. The compiler was already handling it, and the cost is the 200 tree
traversals themselves — pointer chasing through 16,372 nodes — not the arithmetic
at the end of each. The cached version is kept because it is free, but **the
prediction was wrong and the lever is tree count, not leaf math**.

### 2.4 Training, with and without the subsample

`model-training` behaviour 1 says `sample_size = 256`, so each tree sees 256 rows
regardless of dataset size. That is why training is in milliseconds:

| | trees × rows | nodes built | time |
|---|---|---:|---:|
| as specced (`sample_size = 256`) | 200 × 256 | 16,372 | **3.5 ms** |
| subsampling removed | 200 × 9,600 | 138,312 | **95.9 ms** |
| the `labeling_gate` fixture (1,240 events) | 200 × 256 | 16,372 | **2.8 ms** |

Dataset size barely enters the training cost. 1,240 events and 10,000 events cost
the same, because both are reduced to 256 per tree.

## 3. What surprised me

1. **The training budget is over-provisioned by roughly five orders of
   magnitude.** "200 trees on 10k events < 60 s on a laptop, < 4 min on a Pi 4"
   reads like someone costing a model that scales with the dataset. With
   `sample_size = 256` it does not — 3.5 ms. Either the budget was written before
   the subsample was chosen, or it is a placeholder.
2. **Scoring, not training, is the Pi risk** — and the row's framing ("scoring
   < 50 µs; training < 4 min on a Pi 4") puts them side by side as if comparably
   tight. The margins are 4.3× and ~75,000×.
3. **More trees did not detect better.** I expected a visible quality/cost
   trade-off and found a flat line. On this fixture the specced 200 is pure cost.
   That may be a property of my synthetic data rather than of the problem (§4.4).
4. **My optimisation hypothesis was wrong** (§2.3), 1.07× against a predicted
   2–3×. Worth recording because the obvious micro-optimisation is not the one
   that matters.
5. **The specs define no feature vector.** `11-ml-engine` mentions "the hour
   feature" and "rarity counters" in passing and never enumerates one, yet both
   the 50 µs budget and the "below −0.50" acceptance criterion depend entirely on
   it. I had to invent eight features, and every number here rests on that choice
   (§4.3).

## 4. Scope consequence

### 4.1 Make tree count the Pi dial, or lower the default

`model-training` behaviour 1 hard-codes `ml.train {trees=200, sample_size=256}`.
Measured, 200 trees is the difference between a 4.3× and a 20× margin against the
one budget that could miss on a Pi, with no measurable detection cost on this
fixture. Recommend:

- make `trees` **configurable with a platform-aware default** — the Agent already
  knows it is on a Pi-class machine from the install preflight (S10) — or
- lower the default to **100**, which still leaves 9.4× margin, or
- keep 200 and **state that scoring on a Pi 4 is unverified**, which is the status
  quo and the thing this spike was meant to remove.

Whichever is chosen, `anomaly-scoring` behaviour 1's "< 50 µs" should say **at
what tree count**, because the number is meaningless without it — the same defect
S2 found in the capture budget and S6 in the pipeline budget.

### 4.2 Restate the training budget against the real cost model

"200 trees on 10k events" implies cost scaling with dataset size; with
`sample_size = 256` it does not (§2.4). Restate it as a function of
`trees × sample_size`, note that dataset size affects only the one-time feature
extraction, and set a number somebody measured. A budget 17,000× looser than
reality tells a future implementer nothing — and it would not catch a regression
that made training 100× slower.

### 4.3 `11-ml-engine` must define its feature vector

Nothing in the section enumerates the features, yet:

- the **50 µs** scoring budget depends on how many there are (traversal depth and
  comparison count),
- the **−0.50** acceptance criterion depends on what they are — a different
  feature set gives `sysupd_exfil` a different score, and the criterion becomes
  untestable,
- `ml.features_ref` and `features.version` are already referenced by
  `anomaly-scoring` behaviour 1 and `dataset-gate-and-export` behaviour 3, so the
  contract assumes a definition that does not exist.

This is the single biggest gap in the section, and it blocks the acceptance
criteria from meaning anything. The eight features in `s9/src/main.rs` are a
starting point, not a proposal.

### 4.4 Honest limits of this spike

- **No Pi, and the aarch64 binary is unexecuted.** The headline question is
  unanswered on the hardware it is about, and `out/s9-aarch64` is cross-compiled
  but never run — no aarch64 emulator or guest image here. The
  4–6× figure for a Cortex-A72 against this core is a **published-ratio
  assumption, not a measurement**, and it is exactly the range in which 200 trees
  flips from passing to failing. This is the one spike where the missing hardware
  changes the verdict rather than just narrowing it.
- **Synthetic, well-separated data.** `tools/fixtures/` does not exist, so
  `labeling_gate` and `sysupd_exfil` are generated from their one-line
  descriptions in `mocks/fixtures.md`. My anomalies differ from normal traffic on
  *all eight* features at once, which is why 25 trees detect as well as 400.
  **Real anomalies are subtler and may genuinely need more trees** — so §4.1's
  recommendation should be re-checked against a real labelled dataset before the
  default is lowered. This is the finding most likely to be optimistic.
- **Scoring is measured single-threaded and cache-warm**, one event at a time,
  with the forest hot in L2. In the daemon the forest competes with capture and
  the pipeline for cache, which S2 and S6 both showed matters more than expected
  — the real p99 will be worse than 11.62 µs for that reason alone.
- ~~No feature extraction cost.~~ **Measured in §6**: 0.07–0.50 µs p99, so the
  total is 14.98 µs p99 and the margin against 50 µs is **3.34×**, not 4.3×.
  Extraction is cheap; the consequence is that the Pi question gets *worse*
  (§6.2).
- **No threshold selection.** `model-training` behaviour 2 chooses the threshold
  by maximising F1 on held-out labels, clamped to [−0.8, −0.3]; this spike uses
  the contamination quantile instead. The clamp is untested and −0.7309 would be
  near its lower edge.
- No model persistence, versioning, cancellation (behaviour 5), progress events
  (behaviour 3), or the determinism requirement (behaviour 6) — though the fixed
  seed makes runs reproducible here.
- `11-ml-engine` is in the **return queue**, not v1, so none of this is urgent.

## 5. What it would take to turn a fail into a pass

Nothing is failing. To turn the **partial** into a definite answer, in order of
value:

1. **Run it on a Pi 4.** `./build-aarch64.sh` is committed and produces
   `out/s9-aarch64`, a statically-linked binary — copy it to a Pi and run
   `nice -n 19 taskset -c 0 ./s9-aarch64`, then compare `score_ns_p99` against
   the 50,000 ns budget and against the 11,620 ns measured here. **The aarch64
   binary has never been executed**: there is no aarch64 emulator on this machine
   and no cached arm64 guest image, so it is cross-compiled and unverified — the
   same caveat S1's arm64 binary carries. Expect to debug it once rather than
   trusting it.
2. **Add feature extraction to the measurement**, because the budget is
   per-event and the forest is only part of it (§4.4).
3. **Re-check the tree-count finding on real labelled data** before acting on
   §4.1 — a flat quality curve on synthetic data is the expected result, not
   evidence.

## 6. Feature extraction, measured (added after the first run)

§4.4 said the 50 µs budget is "per eligible event" while only forest traversal
had been measured, so the true cost was higher and the 4.3× margin optimistic —
and that measuring extraction was the first thing to add. Done.

### 6.1 Extraction is cheap; the margin still shrinks

The eight features with the bounded rarity counters `anomaly-scoring`
behaviour 4 requires (50k processes, LRU), 60,000 events per case:

| case | distinct processes | p50 | p99 | max | evictions |
|---|---:|---:|---:|---:|---:|
| warm cache | 500 | 60 ns | **71 ns** | 5.9 µs | 0 |
| at capacity | 50,000 | 69 ns | **143 ns** | **53.9 µs** | 0 |
| over capacity, churning | 200,000 | 70 ns | **503 ns** | 38.9 µs | 3,315 |

**Extraction costs 0.07–0.50 µs at p99** — a rounding error beside the forest.
So §4.4's worry was overstated in magnitude. Total extraction + scoring:

| | |
|---|---|
| worst total p99 | **14.98 µs** |
| headroom against 50 µs | **3.34×** |

### 6.2 But that makes the Pi question worse, not better

The first run reported a **4.3×** margin on scoring alone. With extraction
included and measured on the same machine it is **3.34×** — and §1 notes a
Cortex-A72 is commonly **4–6× slower** than this core. The margin is now **below
the bottom of that range**, so the honest reading changes:

> At 200 trees, a Pi 4 would **more likely than not miss** the 50 µs budget.

That strengthens §4.1 rather than contradicting it: tree count is the dial, and
at 50 trees the forest cost falls ~4× while detection quality does not move, which
is what buys the margin back. The recommendation is now load-bearing rather than
merely tidy.

### 6.3 Two things the spec should say about the rarity cache

1. **Say *which* LRU.** Behaviour 4 says "bounded to 50k processes (LRU)" without
   saying how eviction is chosen. The obvious implementation — scan the map for
   the true least-recently-used — is **O(cap) per event** once at capacity, and at
   50k entries it made this benchmark take effectively forever before I replaced
   it. **Sampled eviction** (consider a handful of entries, drop the oldest of
   those) is O(1) and is what Redis does for the same reason. The spec should name
   it, because the naive reading is unshippable.
2. **The p99 is inside budget and a single event is not.** The at-capacity case
   has a **max of 53.9 µs** — one event, on its own, over the whole 50 µs budget,
   from hash-map growth. "Scoring < 50 µs per eligible event" read literally is
   violated by that event. Either the budget is a percentile (and should say which)
   or the implementation must pre-size its maps and avoid growth on the hot path.
   This is the same defect S2, S6 and S9 §4.2 each found: a number without a
   method.

## How to reproduce

```sh
cd spikes/S9/s9 && cargo build --release && cd ..
nice -n 19 taskset -c 0 ./s9/target/release/s9                      # specced defaults
nice -n 19 taskset -c 0 ./s9/target/release/s9 --trees 50           # the sweep
./s9/target/release/s9 --trees 200 --sample 10000                   # no subsample
```

No dependencies, no root, no network. Each run prints `S9_CHECK` lines against
each budget, one `S9_SUMMARY` JSON line, and an `S9_PI` line giving the slowdown
that would break each budget.
