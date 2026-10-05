# S6 — Can SQLCipher keep up with the pipeline?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S6 · **Decision touched:** D-032 (and see §4)
**Run:** 2026-10-03 · **Time box:** 2 days · **Used:** about two hours
**Pass mark:** budget met; storage growth per day measured and written down

## 1. Answer

**PARTIAL.** The question itself answers **yes**: SQLCipher sustains **4,981
events/s with zero drops** and an end-to-end p99 of **21.9 ms** against a 100 ms
budget. It is not the obstacle, and nothing here argues against D-032.

The pass mark has two clauses. Storage growth is measured (§2.5). **"Budget met"
is not met**, for three reasons, none of which is the cipher:

1. **The ten indexed fields that `storage-api.md` §4 mandates are the dominant
   cost.** With them, 5,000 events/s collapses to **613/s with 16.5% of events
   shed**; without them the same code does 4,798/s with no drops. Removing I/O
   from the question entirely (RAM-backed run) the index set still costs **44
   points of core CPU**, so this is B-tree work, not just disk.
2. **SQLite's default WAL auto-checkpoint sits on the commit path** and blows
   the latency budget at every rate — p99 **439 ms at 200 events/s**, where the
   budget is 100 ms. Moving it off the write path is the single highest-value
   change measured here.
3. **The cipher's own cost, measured in isolation, is 1.6 core-% per 1,000
   events/s — and the whole-pipeline budget is 1 core-% per 1,000 events/s.**
   SQLCipher alone exceeds the entire pipeline's CPU allowance. That is a
   budget problem, not a SQLCipher problem, and it needs a decision (§4.1).

Read strictly, clause 2 of the pass mark fails and this row is a fail on the
budget. I am recording it as partial because the spike's own question is
answered yes and every miss has a measured fix. §1 of `FEASIBILITY-SPIKES.md`
says a failed spike is a good result; this one changes four spec lines before
any of it is built.

**Hardware caveat, stated up front:** this laptop's disk is a **WDC WD10SPZX,
a 5400 rpm spinning HDD**, not an SSD. The spike rules name "an ordinary or
older x86_64 laptop … as the low-end reference", so that is the right floor to
measure — but the latency figures here are a floor, not a typical machine. §2.6
brackets every I/O-sensitive number with a RAM-backed run so an SSD can be
placed between the two.

## 2. Numbers

Environment in `logs/environment.txt`: Ubuntu 24.04.4, kernel 7.0.0-31-generic,
i5-1135G7 (4 cores / 8 threads), SQLCipher **4.5.7 community** built from source
via `rusqlite` 0.32.1 `bundled-sqlcipher` against system OpenSSL 3.0.16. The
test database is on `/dev/sda2`, the real root filesystem — **not** tmpfs.
Every CPU figure is this process's own `utime+stime` (S2 §3.4: wall-clock A/B is
unusable per run), and every CPU figure is quoted **with its event rate**.

Budgets, quoted not invented:

| Source | Budget |
|---|---|
| `03-agent/03-event-pipeline/SECTION.md` | at 5,000 ev/s: < 1 core-% per 1,000 ev/s · end-to-end p99 < 100 ms · RSS < 60 MB |
| `03-agent/01-runtime/SECTION.md` | < 0.3% of one core idle · < 25 MB RSS · startup to ready < 2 s |
| `storage-api.md` §5 | events: 30 days **or 5 GB**, whichever first |

### 2.0 Every budget line, scored

| Budget | As the specs are written | Best configuration measured |
|---|---|---|
| p99 < 100 ms end to end | **missed** — 116.8 s at 5,000 ev/s, 639 ms at 200 ev/s | **met** — 21.8 ms at 5,000 ev/s on this HDD, 21.2 ms on tmpfs (§5) |
| < 1 core-% per 1,000 ev/s | **missed ~9×** — storage alone is ~8.7 core-%/1k ev/s | **missed ~2.8×** — 2.8 core-%/1k ev/s, of which 1.6 is the cipher |
| RSS < 60 MB | **missed** — 88.0 MB at 5,000 ev/s (the 50,000-event queue, §2.1) | **met** — 27.4 MB |
| RSS < 60 MB with 500 rules | **untested** — there is no rules engine here | — |
| events: 30 days **or** 5 GB | **contradictory** — 5 GB is 5.5 h at 200 ev/s (§2.5) | unchanged; this is a measurement, not a setting |
| startup to ready < 2 s | **at risk** — store open alone is 0.44–1.00 s on x86 (§4.5) | — |
| runtime < 0.3% of one core **idle**, < 25 MB RSS | **not measured** — S6 has no idle mode; the store is either being written to or closed. Worth a row of its own when the daemon exists. |  — |

Two of these are met only in a configuration that does not exist in the specs
yet (§5), and two cannot be met by tuning at all (§4.1, §4.4).

### 2.1 The headline: the index set, not the cipher

20 s runs, `synchronous=NORMAL`, batch 500, default auto-checkpoint
(`logs/matrix-throughput.txt`):

| Target | Config | Stored | Shed | CPU | p99 | RSS |
|---|---|---:|---:|---:|---:|---:|
| 5,000/s | as specced (10 indexes, cipher) | **613/s** | **16.5%** | 6.1% | 116.8 **s** | 88.0 MB |
| 5,000/s | cipher **off**, indexes on | 625/s | 17.6% | 3.3% | 112.0 **s** | 85.8 MB |
| 5,000/s | **indexes off**, cipher on | **4,798/s** | 0% | 14.3% | 826 ms | 27.4 MB |
| 1,000/s | as specced | 948/s | 0% | 11.2% | 1,169 ms | 24.7 MB |
| 200/s | as specced | 195/s | 0% | 6.3% | 639 ms | 21.3 MB |

Turning the cipher off changes nothing (613 → 625/s). Turning the indexes off
is worth **7.8×**. The queue here is bounded at 50,000 and sheds rather than
blocks, per `event-queue` behaviors 1–3; the p99 of 116.8 s is queue residency,
which is the honest consequence of a 50,000-deep queue draining at 613/s.

### 2.2 The latency tail is the WAL auto-checkpoint

`logs/trace-200.tsv` traces every commit at 200 events/s. 24 of 260 commits
took over 100 ms, the worst 570 ms, and each one is followed by an oversized
batch — the queue filling while the checkpoint holds the writer:

```
at 10416 ms  125 ev  commit 134.1 ms  worst wait 754.1 ms
at  3156 ms   88 ev  commit 189.3 ms  worst wait 624.2 ms
at 10228 ms   11 ev  commit 570.5 ms  worst wait 620.7 ms
```

Setting `wal_autocheckpoint=0` (`logs/matrix-checkpoint.txt`):

| Rate | auto-checkpoint | Stored | p99 | commit p99 |
|---|---|---:|---:|---:|
| 200/s | default (1000 pages) | 197/s | 438.8 ms | 303.4 ms |
| 200/s | **off** | 187/s | **53.9 ms** | **4.5 ms** |
| 1,000/s | off | 880/s | 65.9 ms | 10.4 ms |
| 5,000/s | off | **3,592/s** | 165.9 ms | 77.9 ms |

Commit p99 falls **67×**, and 5,000/s throughput rises **5.9×** (613 → 3,592),
with the indexes still in place. The checkpoint was most of what looked like an
index-throughput problem in §2.1.

### 2.3 But checkpointing cannot simply be switched off

With it off, the WAL grows without bound — `logs/wal-growth.txt`, sampled each
second during a 25 s run at 5,000/s:

| t | 5 s | 10 s | 15 s | 20 s | 25 s | peak |
|---|---:|---:|---:|---:|---:|---:|
| WAL | 45.9 MB | 153.0 MB | 283.4 MB | 435.7 MB | 605.0 MB | **666.1 MB** |

About **26 MB/s of WAL**. A background `wal_checkpoint(PASSIVE)` thread on its
own connection fixes throughput and latency but **not** the WAL on this disk
(`logs/matrix-ckpt-thread.txt`, batch 100):

| Rate | Stored | Shed | CPU | p99 | peak WAL | worst checkpoint |
|---|---:|---:|---:|---:|---:|---:|
| 200/s | 199.5/s | 0% | 9.4% | 53.9 ms | 83.7 MB | 463 ms |
| 1,000/s | 996.5/s | 0% | 20.3% | 71.0 ms | 232.5 MB | 472 ms |
| 5,000/s | **4,978/s** | **0%** | 72.4% | 187.5 ms | **1,290 MB** | 4,761 ms |
| 5,000/s (200 ms period) | 4,977.6/s | 0% | 73.3% | 128.5 ms | 1,290 MB | 3,961 ms |

Throughput and drops are solved. A single PASSIVE checkpoint takes up to 4.8 s
on this HDD, so the checkpointer never catches up at 5,000/s.

### 2.4 Why: index write amplification

`logs/matrix-amplification.txt`, 25 s, background checkpointer, batch 100:

| Rate | Indexes | Stored | Peak WAL | WAL per event | × the JSON | CPU | p99 |
|---|---|---:|---:|---:|---:|---:|---:|
| 200/s | 10 | 4,994 ev | 83.1 MB | **17,455 B** | 23.2× | 9.2% | 54.7 ms |
| 200/s | none | 4,990 ev | 14.0 MB | 2,942 B | 3.9× | 5.1% | 51.0 ms |
| 5,000/s | 10 | 124,900 ev | 1,292 MB | **10,847 B** | 14.4× | 69.3% | 555.3 ms |
| 5,000/s | none | 124,885 ev | 165.6 MB | 1,390 B | 1.8× | 21.7% | **21.8 ms** |

The event JSON averages **753 bytes**. Ten indexes on effectively random keys
(ULID, random IPs, random pids) dirty a different leaf page in each B-tree per
insert, and the WAL ships whole 4 KiB pages — so a 753-byte event costs 10.8 KB
of WAL at 5,000/s and 17.5 KB at 200/s, where batches are smaller and page
reuse is worse. That is the mechanism behind every number in §2.1 to §2.3.

### 2.5 Storage growth per day (the pass mark's second clause)

Measured bytes on disk per stored event, including indexes and WAL:

| Config | Bytes/event (median, range) | GB/day at 200 ev/s | GB/day at 5,000 ev/s |
|---|---:|---:|---:|
| 10 indexes (as specced) | **1,261 B** (1,251–1,272, n=25) | **21.8 GB** | 545 GB |
| no indexes | 1,067 B (1,066–1,069, n=10) | 18.5 GB | 461 GB |

The cipher adds **no measurable space**: 1,268 B/event with it on against 1,264 B
with it off at 200 ev/s, and 1,261 against 1,257 at 5,000 ev/s — both differences
are smaller than the 21 B spread between runs of the same configuration.
Against the 5 GB default in `storage-api.md` §5:

- at 200 ev/s — S2's measured desktop rate — the 5 GB cap holds **5.5 hours**
- at 5,000 ev/s it holds **13.2 minutes**
- 30 days at 200 ev/s would need **653 GB**

So "30 days or 5 GB, whichever first" is always 5 GB, and always within a day.
The two halves of that default are ~130× apart.

### 2.6 Isolating the cipher, and the HDD bracket

With the other two bottlenecks removed (no indexes, background checkpointer,
batch 100) — `logs/matrix-cipher-cost.txt`:

| Rate | Cipher | Stored | CPU | p99 | commit p99 | open | Bytes/event |
|---|---|---:|---:|---:|---:|---:|---:|
| 5,000/s | on | 4,981.5/s | 21.2% | 21.9 ms | 3.5 ms | 816.6 ms | 1,067 B |
| 5,000/s | off | 4,980.6/s | **13.2%** | 20.1 ms | 1.5 ms | 441.1 ms | 1,066 B |
| 200/s | on | 199.7/s | 5.3% | 50.9 ms | 1.1 ms | 1,003.1 ms | 1,069 B |
| 200/s | off | 199.4/s | 3.6% | 50.5 ms | 0.6 ms | 718.8 ms | 1,067 B |

The generator's own cost, measured with `--no-store`
(`logs/matrix-generator-cost.txt`): 7.52% at 5,000/s, 5.32% at 1,000/s, 3.06%
at 200/s. So at 5,000 ev/s the **storage** CPU is 21.2 − 7.5 = 13.7% with the
cipher and 13.2 − 7.5 = 5.7% without: **the cipher costs 8.1 points of core
CPU at 5,000 ev/s, or 1.6 core-% per 1,000 ev/s.** The budget for the entire
pipeline is 1 core-% per 1,000 ev/s.

The same two decisive configs on tmpfs, which removes disk I/O and brackets the
HDD (`logs/matrix-tmpfs-bracket.txt`, 12 s):

| Storage | Indexes | Stored | CPU | p99 | WAL/event |
|---|---|---:|---:|---:|---:|
| HDD | 10 | 4,978/s | 69.3% | 555.3 ms | 10,847 B |
| **tmpfs** | 10 | 4,959/s | **64.5%** | **33.8 ms** | 4,061 B |
| HDD | none | 4,798/s | 21.7% | 21.8 ms | 1,390 B |
| **tmpfs** | none | 4,961/s | 20.3% | 21.2 ms | 308 B |

The CPU cost of the index set barely moves (69.3% → 64.5%), so it is
CPU-bound B-tree maintenance, not seek time. The **latency** is almost entirely
the disk: p99 555 ms → 33.8 ms. An SSD sits between these two rows.

### 2.7 Other controls

`logs/matrix-controls.txt`, 5,000/s, checkpoint off:

| Variable | Result |
|---|---|
| `synchronous=FULL` | **unusable**: 2,057/s, p99 **19.8 s** (vs NORMAL 3,681/s, p99 155 ms) |
| batch 100 | 3,125/s, p99 **40.8 ms** — the only setting inside the budget |
| batch 500 | 3,796/s, p99 155.1 ms |
| batch 2000 | 3,613/s, p99 170.6 ms |
| 4 UI readers at 200/s | read p50 0.78 ms, p99 12.2 ms — no reader ever blocked |
| 4 UI readers at 5,000/s | read p50 5.7 ms, **p99 193.7 ms** |

Batch size is the latency/throughput dial: 100 costs 18% of throughput and buys
a 4× better p99. WAL readers never blocked behind the writer in any run, which
is the half of the S6 row that is about the UI.

`emit` (behavior 1 of `event-queue`: returns in < 5 µs p99, never awaits)
measured **7 µs p99 at 5,000/s**, 19 µs at 1,000/s, 35 µs at 200/s — over the
5 µs claim, but this includes the spike's own event construction, so it is not a
clean test of that behavior and should not be read as one.

### 2.8 Spec behavior checks (`logs/behaviour-checks.txt`, `logs/crash-kill9.txt`)

All of `03-agent/01-runtime/encrypted-storage`:

| Behavior | Result |
|---|---|
| 1 — 256-bit key, `0600` in a `0700` dir | **pass** (256 bits, key 600, dir 700) |
| 2 — refuse a key file wider than `0600` | **pass** (mode 644 detected) |
| 3 — plain SQLite cannot open the database | **pass** — `sqlite3` 3.45.3 exits 26, "file is not a database"; the control confirms the same file opens with the key |
| 8 — `kill -9` during heavy writes, opens cleanly | **pass** — killed mid-transaction after 12,000 reported commits; reopened with 12,500 rows and `integrity_check=ok` |

## 3. What surprised me

1. **The cipher was a rounding error on throughput and exactly zero on disk.**
   I expected encryption to be the story — it is the spike's premise — and it
   is not. 613/s vs 625/s with it off, and 1,268 vs 1,264 bytes per event — a
   difference smaller than the run-to-run spread. Its
   only real cost is CPU (8.1 points at 5,000 ev/s) and ~375 ms of PBKDF2 at
   open.
2. **The default `wal_autocheckpoint` is worth 5.9× throughput and 67× commit
   latency.** One pragma, nowhere in the specs, is the difference between
   missing the budget at 200 events/s and meeting it. I would have attributed
   all of it to the index set if I had not traced per-commit durations.
3. **Index write amplification is 14–23× the event.** A 753-byte event costing
   17.5 KB of WAL is not a rounding error on a 5 GB cap, and it is the reason
   the checkpointer cannot keep up. I expected indexes to cost CPU; I did not
   expect them to multiply the bytes written by twenty.
4. **The 5 GB / 30 day default is self-contradictory by ~130×.** "30 days or
   5 GB, whichever first" reads like two comparable limits. At every rate the
   specs name, 5 GB arrives within a day.
5. **An unbounded queue converts a throughput shortfall into RSS, silently.**
   My first harness used an unbounded channel: a 20 s run at 5,000/s took over
   160 s to drain and reached 122 MB RSS against a 60 MB budget. Rewriting it to
   the bounded, shedding queue the `event-queue` spec actually requires made the
   shortfall visible as a 16.5% drop rate instead. The spec is right and the
   obvious implementation is wrong.
6. **`synchronous=FULL` costs a p99 of 19.8 seconds.** Nothing in the specs
   picks between NORMAL and FULL. On this disk that choice is the difference
   between working and not.

## 4. Scope consequence

### 4.1 Needs a decision: the pipeline CPU budget cannot hold encryption at rest

`03-agent/03-event-pipeline/SECTION.md` allows **1 core-% per 1,000 events/s**
for the whole pipeline — queue, normalize, enrich, store, rules, MITRE. Measured
here, **SQLCipher alone is 1.6 core-% per 1,000 events/s**, and the storage
layer with the specced indexes is far more. The budget as written is not
reachable with an encrypted store, whatever else is optimised.

This is a new Proposed decision, not a spec note: either the budget rises to a
number that was measured with encryption in it, or encryption-at-rest for events
is reconsidered — and reconsidering it contradicts the point of the product
(`encrypted-storage`: "if the disk is copied, it must be unreadable"). **My
recommendation is to raise the budget and state the measured components**, as S2
recommended for the capture budget, because a budget nobody measured is worse
than a bigger honest one.

### 4.2 `storage-api.md` §4 — the indexed set is the dominant cost; say so, and cut it

Ten single-column indexes on high-cardinality keys cost 44 points of core CPU
(I/O removed) and 8–12 KB of WAL per event. Options, cheapest first:

1. **Drop the low-value ones.** `event.category`, `event.type`, `event.module`
   and `symbiot.labels.training` are low-cardinality — an index helps little and
   a partial index (`WHERE labtrain IS NOT NULL`) or no index at all would do.
   `symbiot.labels.training` was non-null on 3% of events here and has its own
   index.
2. **Replace per-field indexes with composite ones matching the real queries**
   (`(pname, ts)`, `(dip, ts)`), which is what §2.7's reader workload actually
   asks for.
3. **Build indexes lazily or on a rollup table** rather than on the hot append
   path, since the Globe and per-program views read aggregates.

The contract says "indexed fields (minimum)". That minimum is the single most
expensive line in the storage design and should be justified per field.

### 4.3 `encrypted-storage` — four implementation requirements the spec does not state

1. **WAL checkpointing must not run on the commit path.**
   `wal_autocheckpoint=0` plus a dedicated checkpoint thread running
   `wal_checkpoint(PASSIVE)`. Without it the latency budget is missed at 200
   events/s. This belongs in the spec, not in a reviewer's memory.
2. **`synchronous=NORMAL`, and say why.** FULL gives a p99 of 19.8 s on a
   rotating disk. NORMAL with WAL risks losing the last commits on power loss,
   not corruption — and behavior 8 only promises "opens cleanly", which NORMAL
   satisfies (verified). That trade should be written down, with the durability
   limit stated in the trust docs.
3. **The WAL needs a ceiling and a behavior when it is hit.** It reached
   666 MB in 25 s unchecked and 1.29 GB with a background checkpointer on this
   disk. Behavior 7 covers the data volume dropping below 2% free; nothing
   covers the WAL getting there first. A blocking `wal_checkpoint(TRUNCATE)`
   above a configured size is the obvious answer, and it is a deliberate
   latency spike that should be specced rather than discovered.
4. **Batch size belongs in config, defaulted to about 100.** It is the
   latency/throughput dial (§2.7): 100 is the only value that met the p99 budget.

### 4.4 `storage-api.md` §5 and `encrypted-storage` config — the retention defaults

`storage.events_max_gb = 5` with `storage.events_max_days = 30` cannot both
mean anything: 5 GB is 5.5 hours at S2's measured desktop rate. Either the
default size rises to something that holds the default duration (≈650 GB at
200 ev/s, which is absurd for a laptop), or **the default duration drops to
what 5 GB actually buys and the spec says plainly that events are kept for
hours, not days, unless the user raises the cap.** The second is the honest
option, and it has a user-visible consequence — the App cannot promise a 30-day
history — so it is Ek's call, not a doc fix. Measured input for that decision:
1,261 bytes/event with the specced indexes, 1,067 without.

### 4.5 Startup

`03-agent/01-runtime/SECTION.md` allows **startup to ready < 2 s** on a Pi 4.
Opening the store cost **0.44–1.00 s** here, of which ~375 ms is SQLCipher's
PBKDF2 key derivation and most of the rest is `CREATE INDEX` on an empty
database. On an x86 laptop that is already a quarter to a half of the whole
budget before anything else starts. The Pi will be worse. Worth measuring
against the real figure when the Pi exists, and worth knowing that SQLCipher's
KDF iteration count is tunable (`PRAGMA kdf_iter`) at a stated security cost.

### 4.6 Honest limits of this spike

- **Rotating disk, not an SSD** (§2.6 brackets it; an SSD lands between HDD and
  tmpfs). **No Pi 4** — the same gap S1, S2, S3 and S10 all have.
- **No pipeline.** No normalization, enrichment, GeoIP, IOC matching, rules
  engine or MITRE tagging. The budget covers "emit → stored **+ rules
  evaluated**"; this measures the storage half only, so the real end-to-end p99
  is worse than every figure here, and the 500-rule RSS clause is untested.
- **Synthetic events**, generated from `event-schema.md` because
  `tools/fixtures/` does not exist in the docs repo. 60% network / 25% process
  / 15% dns, mean 753 bytes. Row-size distribution and the generator are in
  `s6/src/main.rs`; a different mix moves every byte figure.
- **Indexed columns carry synthetic high-cardinality values** (random IPs,
  random pids, ULIDs). Real traffic repeats destinations heavily, which would
  reduce amplification — probably substantially. **This is the number most
  likely to be pessimistic**, and the first thing to re-measure against a real
  capture from S3.
- **Queries are three shapes, not the App's real query set**, and only 4
  concurrent readers.
- **No retention job, no blob store, no migrations, no `ModuleStore`
  namespacing** — behaviors 4, 5, 6 and the blob half of the contract are
  untested.
- Latency excludes store open (measured separately); the generator's own CPU is
  measured and subtracted where stated, but it still competes for cores.

## 5. What it would take to turn a fail into a pass

The budget clause is reachable on this hardware, and the spike already measured
the combination that does it — **batch 100, `wal_autocheckpoint=0` with a
background PASSIVE checkpointer, `synchronous=NORMAL`, and the index set cut**:
on this HDD **4,798 events/s stored, 0% shed, p99 21.8 ms** against a 100 ms
budget and 1,390 B of WAL per event; on tmpfs 4,961 events/s, p99 21.2 ms, 308 B
per event.

What remains after that is not fixable by tuning:

1. **The CPU budget.** Even in the best configuration, storage alone is ~2.8
   core-% per 1,000 events/s against a 1 core-% whole-pipeline budget, and
   1.6 of that is the cipher. This needs §4.1's decision; no implementation
   choice closes a gap that large.
2. **The retention default.** 1,261 bytes/event is a measurement, not a knob.
   5 GB buys hours. §4.4 is a product decision.
3. **The index set.** Cutting it is a contract change (§4.2), and how far it can
   be cut depends on the App's real query set, which does not exist yet. Worth
   re-measuring with repeated destination values from a real S3 capture before
   cutting anything — that number is likely kinder than this spike's.

If the pass mark is read as "the budget in the spec today is met", that cannot
be reached at any setting, and the spec is what has to move.

## How to reproduce

```sh
cd s6
# pkg-config is absent on this machine and libsqlcipher-dev is not installed;
# bundled-sqlcipher builds SQLCipher from source against the system OpenSSL,
# so this needs no root at all.
OPENSSL_NO_PKG_CONFIG=1 OPENSSL_LIB_DIR=/usr/lib/x86_64-linux-gnu \
  OPENSSL_INCLUDE_DIR=/usr/include cargo build --release

# as the specs are written today
./target/release/s6 run --rate 5000 --dur 20 --db /tmp/s6.db --label as-specced

# the combination that meets the latency budget
./target/release/s6 run --rate 5000 --dur 25 --autockpt 0 --ckpt-ms 500 \
  --batch 100 --no-indexes --db /tmp/s6.db --label best

# isolate the cipher, and the index set
./target/release/s6 run --rate 5000 --dur 25 --autockpt 0 --ckpt-ms 500 \
  --batch 100 --no-indexes --no-cipher --db /tmp/s6.db --label no-cipher

# spec behaviours 1, 2, 3 and 8
./target/release/s6 checks --dir /tmp/s6-checks
./target/release/s6 crash-write --db /tmp/s6-crash.db &   # kill -9 it, then:
./target/release/s6 crash-verify --db /tmp/s6-crash.db
```

Every run prints one `S6_SUMMARY {...}` JSON line; `logs/` holds them all,
plus `trace-200.tsv` (per-commit trace), `wal-growth.txt` and
`environment.txt`.

## 6. Destination cardinality, re-measured — and the headline number has an error bar

§4.6 named one generator property as **"the number most likely to be pessimistic,
and the first thing to re-measure against a real capture"**: the indexed columns
carry synthetic high-cardinality values, while real traffic repeats destinations
heavily. This section measures it. The answer is not the one §4.6 expected, and
it is not the opposite either — **the question cannot be resolved on this disk**,
and finding that out is worth more than either answer.

Added `--dest-pool N` and `--pid-pool N`, which bound how many *distinct* values
the indexed `dip` and `pid` columns take. `0` keeps the original unbounded
behaviour, so every figure above still reproduces. Those two columns are the
whole of the criticism: of the ten indexed columns, `ts` is genuinely unique in
reality too, and `category`, `etype`, `module`, `labtrain`, `pname` and `dnsname`
were **already** drawn from small pools by the generator.

One generator bug had to be fixed first, and it would have faked the result.
Deriving the pool member from the index directly gave small pools only low
addresses (`1.0.0.1`), whose strings are shorter than a random full-range
address — so a smaller pool would have looked cheaper partly because **its rows
were smaller**. The index is now mixed across the address space; mean `dip`
length is 13.2 characters at every pool size while cardinality varies as asked.

### 6.1 On tmpfs, cardinality changes nothing

Rate 5,000/s, 20 s, cipher on, `/dev/shm`.

| destinations | indexes | stored/s | drop % | core-%/1k ev/s | bytes/event |
|---|---|---|---|---|---|
| unbounded (as published) | yes | 4,977 | 0 | **9.09** | 1,262 |
| 10,000 | yes | 4,982 | 0 | 9.10 | 1,263 |
| 1,000 | yes | 4,985 | 0 | 9.06 | 1,263 |
| 200 | yes | 4,985 | 0 | 8.65 | 1,263 |
| 20 | yes | 4,986 | 0 | 7.44 | 1,263 |
| 200 dests + 300 pids | yes | 4,981 | 0 | 9.06 | 1,263 |
| **unbounded (control)** | **no** | 4,988 | 0 | **3.23** | 1,067 |
| **200 (control)** | **no** | 4,990 | 0 | 2.95 | 1,067 |

The two controls differ by 9% on CPU while being identical in every way that
should matter, which puts the **noise floor at about 0.3 core-points**. Against
that, unbounded → realistic moves CPU from 9.09 to 9.06: **nothing**. Bytes per
event are 1,262–1,263 at every pool size including unbounded.

### 6.2 On the HDD, the same configuration varies 2.4×

| run | destinations | indexes | stored/s | drop % |
|---|---|---|---|---|
| 1 | unbounded | yes | 584 | 33.1 |
| 2 | 200 + 300 pids | yes | **1,502** | 7.5 |
| 3 | 10,000 | yes | **1,514** | 9.0 |
| 4 | 1,000 | yes | 595 | 16.7 |
| 5 | 20 + 300 pids | yes | 779 | 14.7 |
| 6 | unbounded (**repeat of 1**) | yes | 609 | 18.8 |
| 7 | **200 + 300 pids (repeat of 2)** | yes | **619** | 18.6 |
| 8 | unbounded (control) | **no** | 4,754 | 0 |
| 9 | 200 + 300 pids (control) | **no** | 4,768 | 0 |

**Runs 2 and 7 are the same configuration and differ 2.4×.** That swing is
larger than any difference between configurations, and the two fast runs land at
*different* pool sizes while five slow runs span the range — so the fast mode
tracks something other than cardinality, most likely page-cache warmth or where a
WAL checkpoint happened to fall. I first read runs 1 and 2 as a 2.6×
cardinality win; the repeat says that was noise. **No cardinality effect is
resolvable here.**

### 6.3 What this does and does not change

**Unchanged, and now better supported:** the index set is the dominant cost.
Without indexes the HDD sustains 4,754–4,768 ev/s at 0% shed; with them,
584–1,514. A 3–8× gap dwarfs the noise, so §4.2 stands — and §6.1 sharpens *why*:
cost tracks the **number of B-trees**, not the cardinality of their keys, because
repeating destinations helps one index in ten. Cutting the set is the only lever
cardinality was ever a candidate to replace.

**Unchanged:** the CPU argument behind §4.1 and D-073. It rests on core-% per
1,000 events/s, which §6.1 measures stably and repeatably on tmpfs, where
cardinality does nothing. Nothing here softens the budget problem.

**Changed:** `§2`'s headline "5,000 ev/s collapses to 613/s with 16.5% shed" is
**one sample from a distribution with at least a 2.4× spread**, and it was
reported as a figure. The honest statement is that an indexed, ciphered store on
a 5400 rpm HDD at 5,000 ev/s offered sustains **roughly 600–1,500 ev/s with
7–33% shed**, and that the spread is not explained. Every conclusion built on
"613" should be reread as "it sheds heavily", which is all that figure can
support.

**Still open:** §4.6's caveat is **untested, not retired.** Whether real
destination repetition helps a disk-bound store is unanswered; it needs a machine
where a 20-second run repeats to better than 2.4%, not 2.4×, or a method that
pins cache state and reports a median over several runs.

### 6.4 The spec consequence

Add to the list in §4: **a storage throughput budget must name the disk class,
the destination cardinality, and how many runs the figure is a median of.**
Without the first two it is not comparable; without the third it is not a
measurement. S2 found this for the capture budget's event rate, S6's §4.1 for the
pipeline budget, S9 twice for the scoring budget and its tree count — this is the
fifth instance, and the first one found in a number this spike itself published.

## 7. Retention, and why a gigabyte cap cannot be enforced by deleting rows

`encrypted-storage` behavior 6 says a retention job "deletes events older than
`storage.events_max_days` **or oldest-first above `storage.events_max_gb`**".
§4.6 listed the whole retention job as untested, so the size-cap half of the
contract had never been exercised. It turns out to rest on an assumption SQLite
does not honour.

**A cap in gigabytes is a promise about a file size. `DELETE` does not change the
file size.** Freed pages go to an internal freelist and are reused by later
inserts; the filesystem gets nothing back. Measured on 200,000 events (251 MB,
cipher on, all ten indexes), deleting the oldest half:

| `auto_vacuum` | reclaim step | filled | after `DELETE` | after reclaim | returned | reclaim time |
|---|---|---|---|---|---|---|
| NONE (**the default, and what §2–§6 used**) | none | 251.0 MB | **251.0 MB** | 251.0 MB | **0%** | — |
| NONE | `VACUUM` | 251.0 MB | 251.0 MB | 123.2 MB | 50.9% | 1,578 ms |
| INCREMENTAL | `incremental_vacuum` | 251.3 MB | 251.3 MB | 129.4 MB | 48.5% | 1,421 ms |
| INCREMENTAL | `VACUUM` | 251.3 MB | 251.3 MB | 123.4 MB | 50.9% | 1,610 ms |

`integrity_check` is `ok` in every case, and `DELETE` of 100,000 rows took
**8.0–8.2 s** with the ten indexes attached — deletion is itself an indexed
write, not a cheap operation.

### 7.1 The two routes, and what each costs

**`VACUUM`** rebuilds the database into a new file and swaps it. It reclaims the
most (50.9%) but it **rewrites everything, blocks, and needs room for a second
copy**. At this size that is 1.6 s; the retention cap being discussed is **5 GB**,
about 20× this file, so expect tens of seconds and a transient need for **another
5 GB of free space**. That collides with behavior 7, which stops writes below 2%
free: a store that is near its cap on a nearly full disk is exactly the state
where `VACUUM` cannot run.

**`incremental_vacuum`** reclaims nearly as much (48.5%) in comparable time, but
**page by page** — 29,723 steps here — so it can be run in bounded batches, in
place, with no second copy and no long stall. That is the shape a retention job
wants. It costs a little: the pointer map makes the full file marginally larger
(251.3 against 251.0 MB) and leaves slightly more behind (48.5% against 50.9%).

### 7.2 `auto_vacuum` is a creation-time choice, with one expensive way back

`incremental_vacuum` only works when `auto_vacuum` is `INCREMENTAL`, and that
cannot simply be switched on:

```
created with auto_vacuum                      = 0  (NONE)
PRAGMA auto_vacuum=INCREMENTAL on an existing db -> 0   (no effect)
...then a full VACUUM                            -> 2   (converted)
```

So the pragma is **latched, not applied** — the next `VACUUM` converts the file.
An already-shipped store is therefore not locked out, but the migration costs one
whole-database rewrite with its doubled space requirement, i.e. exactly the
operation §7.1 says may be impossible on a full disk. **Setting it at creation is
free; setting it later is not.**

### 7.3 The API detail that reads as a flat refusal

`PRAGMA incremental_vacuum` frees **one page per step**. Called in the ways that
look natural — rusqlite's `query_row` or `execute_batch`, or Python's
`execute()` without draining the cursor — it reclaims a single page and returns,
which is indistinguishable from "this database cannot be shrunk". That is how I
first recorded it, twice. It reproduces identically on **plain SQLite 3.45.3**
with no cipher, in both WAL and rollback mode, so it is the API and not
SQLCipher; and passing a page count (`incremental_vacuum(1000000)`) does **not**
help, because stepping is what performs the work. Driven to completion the same
call reclaimed 24.6 MB of a 49.3 MB test file in 53 ms.

Worth stating in the spec because the failure is silent: a retention job written
the obvious way would log success, free one page, and let the store grow past its
cap forever.

### 7.4 Scope consequences

1. **Behavior 6 must say how space is returned, not just which rows go.** As
   written, "deletes oldest-first above `events_max_gb`" is unimplementable as a
   size cap: the implementation it describes returns 0% of the disk. The spec
   should require `auto_vacuum=INCREMENTAL` **at creation** and a retention job
   that drives `incremental_vacuum` in bounded batches to completion.
2. **D-074 gains a second reason to be decided.** It already had to settle what
   "30 days or 5 GB" promises when 5 GB buys 5.5 hours (§4.4). It now also has to
   say what the cap *means*: the live file, or the live file plus freelist? Those
   differ by a factor of two in the measurement above.
3. **Behavior 6 and behavior 7 interact and the specs do not say so.** The
   free-space guard stops writes below 2% free; `VACUUM` needs a second copy of
   the database. Enforcing the cap and surviving a full disk pull in opposite
   directions, and the order matters.
4. **Deletion is not free:** 8 s per 100,000 rows with the ten indexes attached,
   on the same single writer that ingest uses. An hourly job deleting an hour of
   events at the measured desktop rate is small, but at flood rates it competes
   with capture for the write lock, and nothing in the spec says who yields.
5. **Still untested:** the `events_max_days` half, the 90-day audit floor
   (behavior 6 says audit records survive "regardless of" the cap, which means
   audit alone can hold the store above its limit — a contradiction worth
   checking), migrations (behavior 4), `ModuleStore` namespacing (behavior 5) and
   the free-space guard (behavior 7).
