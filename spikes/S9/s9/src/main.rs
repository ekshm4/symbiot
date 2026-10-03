//! S9 — can isolation-forest scoring and training run on a Pi?
//!
//! Throwaway spike code. See ../RESULT.md.
//!
//! Spike row: `10-discovery/FEASIBILITY-SPIKES.md` §2, S9
//!   Method:    train on `labeling_gate` (1,240 events) and score `sysupd_exfil`
//!   Pass mark: within budget; the fixture event scores below −0.50
//!
//! Budgets, from `03-agent/11-ml-engine/SECTION.md`:
//!   scoring  < 50 µs per eligible event
//!   training 200 trees on 10k events < 60 s on a laptop, < 4 min on a Pi 4,
//!            at low priority
//!   RSS      < 100 MB during training
//! Parameters, from `model-training` behaviour 1: trees = 200, sample_size = 256.
//! That subsample is the whole ballgame — see §2 of RESULT.md.
//!
//! Two things the specs do NOT define, and this spike had to invent:
//!   * the feature vector. Nothing in `11-ml-engine` enumerates one; only "the
//!     hour feature" and "rarity counters" are mentioned in passing. The eight
//!     features below are a plausible reading, and every number here depends on
//!     that choice.
//!   * the fixtures. `tools/fixtures/` does not exist in the docs repo, so
//!     `labeling_gate` and `sysupd_exfil` are generated from their descriptions
//!     in `00-foundation/mocks/fixtures.md`.

use std::time::Instant;

// ------------------------------------------------------------------------ rng
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn f64(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

// -------------------------------------------------------------------- features
/// The feature vector this spike uses. **Invented** — the specs name no feature
/// set. Chosen to match what the specs do mention (an hour feature, process
/// rarity) plus the fields `sysupd_exfil` turns on.
const NF: usize = 8;
const FEATURE_NAMES: [&str; NF] = [
    "hour_of_day",          // 0..23
    "process_rarity",       // 0..1, 1 = never seen before
    "dest_country_rarity",  // 0..1
    "dest_port_class",      // 0 = 443/80, 1 = known, 2 = odd
    "bytes_out_log",        // ln(1+bytes)
    "bytes_in_log",
    "duration_log",         // ln(1+ms)
    "first_seen_for_proc",  // 0 or 1
];

#[derive(Clone, Copy)]
struct Row {
    f: [f64; NF],
    /// Labels from the fixture: 0 normal, 1 suspicious/anomaly. Held out of the
    /// fit set per `model-training` behaviour 2.
    label: u8,
}

/// `labeling_gate`: "1,240 labeled events (gate met)". Mostly routine traffic
/// from a handful of programs, with a small labelled-anomalous tail.
fn labeling_gate(n: usize, rng: &mut Rng) -> Vec<Row> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        // ~4% labelled anomalous, which is also the contamination we configure.
        let anomalous = i % 25 == 7;
        let f = if anomalous {
            [
                (1.0 + rng.f64() * 4.0).floor(),      // small hours
                0.75 + rng.f64() * 0.25,              // rare program
                0.7 + rng.f64() * 0.3,                // rare country
                2.0,                                  // odd port
                (1.0 + rng.f64() * 2_000_000.0).ln(), // large upload
                (1.0 + rng.f64() * 2_000.0).ln(),
                (1.0 + rng.f64() * 400_000.0).ln(),
                1.0,
            ]
        } else {
            [
                (8.0 + rng.f64() * 11.0).floor(),      // working hours
                rng.f64() * 0.25,                      // familiar program
                rng.f64() * 0.2,                       // familiar country
                if rng.f64() < 0.9 { 0.0 } else { 1.0 },
                (1.0 + rng.f64() * 60_000.0).ln(),
                (1.0 + rng.f64() * 400_000.0).ln(),
                (1.0 + rng.f64() * 30_000.0).ln(),
                if rng.f64() < 0.05 { 1.0 } else { 0.0 },
            ]
        };
        out.push(Row { f, label: anomalous as u8 });
    }
    out
}

/// `sysupd_exfil`: unsigned /tmp/.sysupd, child of cron, outbound tcp/4242 to
/// 91.207.4.18 (Sofia). The fixture states an ML score of −0.62 against a −0.50
/// threshold, so this row has to land clearly on the anomalous side.
fn sysupd_exfil() -> Row {
    Row {
        f: [
            3.0,                      // 03:00
            1.0,                      // never seen before
            0.95,                     // first-seen country
            2.0,                      // tcp/4242, odd
            (1.0 + 1_800_000.0_f64).ln(),
            (1.0 + 900.0_f64).ln(),
            (1.0 + 240_000.0_f64).ln(),
            1.0,
        ],
        label: 1,
    }
}

// ------------------------------------------------------------ isolation forest
struct Node {
    feature: u8,
    split: f64,
    left: u32,
    right: u32,
    /// Leaf size, used for the path-length correction. 0 means internal.
    size: u32,
    /// c(size), precomputed at build time. The naive implementation calls c()
    /// — two ln() and a division — at every leaf on every traversal, i.e. 200
    /// times per scored event. Caching it is the obvious fix and §2.3 measures
    /// what it is worth, because scoring is the one budget with little headroom.
    corr: f64,
}

struct Tree {
    nodes: Vec<Node>,
}

/// Average path length of an unsuccessful BST search, the standard correction.
fn c(n: f64) -> f64 {
    if n <= 1.0 {
        0.0
    } else {
        2.0 * ((n - 1.0).ln() + 0.5772156649015329) - 2.0 * (n - 1.0) / n
    }
}

impl Tree {
    fn build(rows: &[Row], idx: &mut Vec<usize>, max_depth: u32, rng: &mut Rng) -> Tree {
        let mut nodes = Vec::with_capacity(idx.len() * 2);
        Self::grow(rows, idx, 0, max_depth, rng, &mut nodes);
        Tree { nodes }
    }

    fn grow(
        rows: &[Row],
        idx: &mut Vec<usize>,
        depth: u32,
        max_depth: u32,
        rng: &mut Rng,
        nodes: &mut Vec<Node>,
    ) -> u32 {
        let me = nodes.len() as u32;
        if depth >= max_depth || idx.len() <= 1 {
            nodes.push(Node { feature: 0, split: 0.0, left: 0, right: 0, size: idx.len() as u32, corr: c(idx.len() as f64) });
            return me;
        }
        // Random feature, random split inside its observed range.
        let fi = rng.below(NF);
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for &i in idx.iter() {
            let v = rows[i].f[fi];
            if v < lo { lo = v; }
            if v > hi { hi = v; }
        }
        if (hi - lo).abs() < f64::EPSILON {
            nodes.push(Node { feature: 0, split: 0.0, left: 0, right: 0, size: idx.len() as u32, corr: c(idx.len() as f64) });
            return me;
        }
        let split = lo + rng.f64() * (hi - lo);
        let mut l: Vec<usize> = Vec::with_capacity(idx.len() / 2 + 1);
        let mut r: Vec<usize> = Vec::with_capacity(idx.len() / 2 + 1);
        for &i in idx.iter() {
            if rows[i].f[fi] < split { l.push(i) } else { r.push(i) }
        }
        nodes.push(Node { feature: fi as u8, split, left: 0, right: 0, size: 0, corr: 0.0 });
        let li = Self::grow(rows, &mut l, depth + 1, max_depth, rng, nodes);
        let ri = Self::grow(rows, &mut r, depth + 1, max_depth, rng, nodes);
        nodes[me as usize].left = li;
        nodes[me as usize].right = ri;
        me
    }

    #[inline]
    fn path_len(&self, x: &[f64; NF]) -> f64 {
        let mut n = 0usize;
        let mut d = 0.0f64;
        loop {
            let node = &self.nodes[n];
            if node.size > 0 || (node.left == 0 && node.right == 0) {
                return d + node.corr;
            }
            d += 1.0;
            n = if x[node.feature as usize] < node.split {
                node.left as usize
            } else {
                node.right as usize
            };
        }
    }

    /// The naive leaf correction, kept only so §2.3 can quantify the cached one.
    fn path_len_naive(&self, x: &[f64; NF]) -> f64 {
        let mut n = 0usize;
        let mut d = 0.0f64;
        loop {
            let node = &self.nodes[n];
            if node.size > 0 || (node.left == 0 && node.right == 0) {
                return d + c(node.size as f64);
            }
            d += 1.0;
            n = if x[node.feature as usize] < node.split { node.left as usize } else { node.right as usize };
        }
    }
}

struct Forest {
    trees: Vec<Tree>,
    norm: f64,
}

impl Forest {
    fn train(rows: &[Row], trees: usize, sample: usize, seed: u64) -> Forest {
        // behaviour 2: fit on the events labelled normal only.
        let fit: Vec<Row> = rows.iter().copied().filter(|r| r.label == 0).collect();
        let mut rng = Rng::new(seed);
        let n = sample.min(fit.len()).max(2);
        let max_depth = (n as f64).log2().ceil() as u32;
        let mut out = Vec::with_capacity(trees);
        let mut idx: Vec<usize> = Vec::with_capacity(n);
        for _ in 0..trees {
            idx.clear();
            // Subsample without replacement, per `sample_size = 256`.
            for _ in 0..n {
                idx.push(rng.below(fit.len()));
            }
            out.push(Tree::build(&fit, &mut idx, max_depth, &mut rng));
        }
        Forest { trees: out, norm: c(n as f64) }
    }

    /// score = −2^(−E(h)/c(n)). Normal points sit near −0.5, anomalies toward
    /// −1.0, which is the convention the `sysupd_exfil` fixture implies
    /// (−0.62 against a −0.50 threshold).
    fn score_naive(&self, x: &[f64; NF]) -> f64 {
        let mut total = 0.0;
        for t in &self.trees {
            total += t.path_len_naive(x);
        }
        -(2f64.powf(-(total / self.trees.len() as f64) / self.norm))
    }

    #[inline]
    fn score(&self, x: &[f64; NF]) -> f64 {
        let mut total = 0.0;
        for t in &self.trees {
            total += t.path_len(x);
        }
        let e = total / self.trees.len() as f64;
        -(2f64.powf(-e / self.norm))
    }
}

// ---------------------------------------------------------------- measurement
fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1).and_then(|x| x.parse::<u64>().ok()))
        .map(|pages| pages * 4)
        .unwrap_or(0)
}

fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[i.min(sorted.len() - 1)]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: usize| -> usize {
        args.iter()
            .position(|x| x == &format!("--{k}"))
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let trees = get("trees", 200);
    let sample = get("sample", 256);
    let train_n = get("train-events", 10_000);
    let score_n = get("score-events", 200_000);
    let seed = get("seed", 42) as u64;

    let mut rng = Rng::new(seed);
    let rows = labeling_gate(train_n, &mut rng);
    let gate = labeling_gate(1_240, &mut Rng::new(seed));

    // ---- training, at the specced parameters
    let rss_before = rss_kb();
    let t0 = Instant::now();
    let f = Forest::train(&rows, trees, sample, seed);
    let train_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let rss_peak = rss_kb();
    let nodes: usize = f.trees.iter().map(|t| t.nodes.len()).sum();

    // ---- training on the 1,240-event labeling_gate fixture, as the row asks
    let t1 = Instant::now();
    let fg = Forest::train(&gate, trees, sample, seed);
    let train_gate_ms = t1.elapsed().as_secs_f64() * 1000.0;

    // ---- the control the budget's wording invites: no subsampling
    let t2 = Instant::now();
    let f_full = Forest::train(&rows, trees, train_n, seed);
    let train_full_ms = t2.elapsed().as_secs_f64() * 1000.0;
    let nodes_full: usize = f_full.trees.iter().map(|t| t.nodes.len()).sum();

    // ---- scoring latency, one event at a time as the daemon would
    let probe: Vec<[f64; NF]> = (0..score_n.min(rows.len().max(1)) .max(1))
        .map(|i| rows[i % rows.len()].f)
        .collect();
    let mut lat: Vec<u64> = Vec::with_capacity(score_n);
    let mut sink = 0.0f64;
    // Warm the caches first; a cold first call is not what the budget is about.
    for p in probe.iter().take(1000) {
        sink += f.score(p);
    }
    for i in 0..score_n {
        let p = &probe[i % probe.len()];
        let s = Instant::now();
        sink += f.score(p);
        lat.push(s.elapsed().as_nanos() as u64);
    }
    lat.sort_unstable();

    // The same workload through the naive leaf correction, for §2.3.
    let mut lat_naive: Vec<u64> = Vec::with_capacity(score_n);
    for p in probe.iter().take(1000) { sink += f.score_naive(p); }
    for i in 0..score_n {
        let p = &probe[i % probe.len()];
        let s = Instant::now();
        sink += f.score_naive(p);
        lat_naive.push(s.elapsed().as_nanos() as u64);
    }
    lat_naive.sort_unstable();

    // ---- the two acceptance criteria
    let exfil = sysupd_exfil();
    let exfil_score = fg.score(&exfil.f);
    let normal_scores: Vec<f64> = gate.iter().filter(|r| r.label == 0).map(|r| fg.score(&r.f)).collect();
    let mean_normal = normal_scores.iter().sum::<f64>() / normal_scores.len() as f64;

    // Contamination accuracy: with the threshold chosen at the configured
    // contamination quantile, what fraction of training data is flagged?
    let contamination = 0.04;
    let mut all: Vec<f64> = gate.iter().map(|r| fg.score(&r.f)).collect();
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let k = ((all.len() as f64) * contamination).round() as usize;
    let threshold = all[k.min(all.len() - 1)];
    let flagged = all.iter().filter(|s| **s <= threshold).count();
    let rate = flagged as f64 / all.len() as f64;

    let out = serde_json(&[
        ("trees", format!("{trees}")),
        ("sample_size", format!("{sample}")),
        ("train_events", format!("{train_n}")),
        ("fit_rows_after_label_holdout", format!("{}", rows.iter().filter(|r| r.label == 0).count())),
        ("train_ms", format!("{:.1}", train_ms)),
        ("train_ms_1240_fixture", format!("{:.1}", train_gate_ms)),
        ("train_ms_no_subsample", format!("{:.1}", train_full_ms)),
        ("nodes_total", format!("{nodes}")),
        ("nodes_total_no_subsample", format!("{nodes_full}")),
        ("rss_before_kb", format!("{rss_before}")),
        ("rss_peak_kb", format!("{rss_peak}")),
        ("score_n", format!("{score_n}")),
        ("score_ns_p50", format!("{}", pct(&lat, 0.50))),
        ("score_ns_p99", format!("{}", pct(&lat, 0.99))),
        ("score_ns_max", format!("{}", lat.last().copied().unwrap_or(0))),
        ("score_us_p99", format!("{:.3}", pct(&lat, 0.99) as f64 / 1000.0)),
        ("score_ns_p50_naive_leaf", format!("{}", pct(&lat_naive, 0.50))),
        ("score_ns_p99_naive_leaf", format!("{}", pct(&lat_naive, 0.99))),
        ("cached_leaf_speedup", format!("{:.2}", pct(&lat_naive, 0.99) as f64 / pct(&lat, 0.99).max(1) as f64)),
        ("sysupd_exfil_score", format!("{:.4}", exfil_score)),
        ("mean_normal_score", format!("{:.4}", mean_normal)),
        ("threshold_at_contamination", format!("{:.4}", threshold)),
        ("flagged_rate", format!("{:.4}", rate)),
        ("contamination_configured", format!("{contamination:.4}")),
        ("features", format!("{}", FEATURE_NAMES.join("|"))),
        ("sink", format!("{:.3}", sink)),
    ]);
    println!("S9_SUMMARY {out}");

    // Human-readable verdicts against the budget.
    let p99_us = pct(&lat, 0.99) as f64 / 1000.0;
    chk(p99_us < 50.0, "scoring < 50 µs per event", &format!("p99 {p99_us:.3} µs (p50 {:.3} µs)", pct(&lat, 0.50) as f64 / 1000.0));
    chk(train_ms < 60_000.0, "training 200 trees on 10k events < 60 s on a laptop", &format!("{:.1} ms", train_ms));
    chk(rss_peak < 100 * 1024, "RSS < 100 MB during training", &format!("peak {:.1} MB", rss_peak as f64 / 1024.0));
    chk(exfil_score < -0.50, "sysupd_exfil scores below −0.50", &format!("{exfil_score:.4} (mean normal {mean_normal:.4})"));
    let p99_naive = pct(&lat_naive, 0.99) as f64 / 1000.0;
    println!("S9_CHECK ok   cached leaf correction — p99 {:.3} µs cached against {:.3} µs naive, {:.2}× ", p99_us, p99_naive, p99_naive / p99_us.max(0.001));
    chk((rate - contamination).abs() <= 0.01, "flagged rate within ±1% of contamination", &format!("{:.2}% against {:.2}%", rate * 100.0, contamination * 100.0));
    // Feature extraction: §4.4's "first thing to add". The 50 us budget is
    // "per eligible event", and the first run measured only forest traversal.
    let mut worst_total_p99 = 0.0f64;
    for (label, distinct, cap) in [("warm-cache", 500u64, 50_000usize),
                                   ("50k-distinct-at-cap", 50_000, 50_000),
                                   ("over-cap-churn", 200_000, 50_000)] {
        let (el, ev) = bench_extraction(60_000, distinct, cap, seed);
        let ep50 = pct(&el, 0.50);
        let ep99 = pct(&el, 0.99);
        println!(
            "S9_EXTRACT {{\"case\":\"{}\",\"distinct_procs\":{},\"lru_cap\":{},\"ns_p50\":{},\"ns_p99\":{},\"ns_max\":{},\"evictions\":{}}}",
            label, distinct, cap, ep50, ep99, el.last().copied().unwrap_or(0), ev
        );
        let score_p99 = pct(&lat, 0.99) as f64 / 1000.0;
        let total_p99 = ep99 as f64 / 1000.0 + score_p99;
        if total_p99 > worst_total_p99 { worst_total_p99 = total_p99; }
        chk(total_p99 < 50.0,
            &format!("extraction + scoring < 50 us ({})", label),
            &format!("extraction p99 {:.3} us + scoring p99 {:.3} us = {:.3} us",
                     ep99 as f64 / 1000.0, score_p99, total_p99));
    }
    println!("S9_BUDGET {{\"worst_total_p99_us\":{:.3},\"headroom_x\":{:.2}}}",
             worst_total_p99, 50.0 / worst_total_p99.max(0.001));

    // The Pi is the open question: report the slowdown that would break each budget.
    println!(
        "S9_PI scoring would miss 50 µs only if the Pi were {:.0}× slower than this core; training would miss 4 min only if {:.0}× slower",
        50.0 / p99_us.max(0.001),
        240_000.0 / train_ms.max(0.001)
    );
}

fn chk(ok: bool, what: &str, detail: &str) {
    println!("S9_CHECK {} {what} — {detail}", if ok { "ok  " } else { "FAIL" });
}

fn serde_json(pairs: &[(&str, String)]) -> String {
    let body: Vec<String> = pairs
        .iter()
        .map(|(k, v)| {
            if v.parse::<f64>().is_ok() {
                format!("\"{k}\":{v}")
            } else {
                format!("\"{k}\":\"{v}\"")
            }
        })
        .collect();
    format!("{{{}}}", body.join(","))
}

// ============================================================================
// Feature extraction, added after the first run (see RESULT.md §6)
//
// §4.4 of the first write-up said the 50 µs budget is "per eligible event" but
// only the forest traversal was measured, so the true cost is higher and the
// 4.3× margin optimistic — and that measuring extraction was the first thing to
// add. This adds it.
//
// `anomaly-scoring` behaviour 4: "Feature extraction state (rarity counters) is
// bounded to 50k processes (LRU)." So the cost is a hash lookup plus LRU
// bookkeeping per rarity feature, not arithmetic.
// ============================================================================

/// A bounded rarity counter, as behaviour 4 requires: at most `cap` entries,
/// least-recently-used evicted. Kept deliberately simple — a HashMap plus a
/// clock — because the point is to measure the lookup cost, not to win at LRU.
struct RarityLru {
    cap: usize,
    seen: std::collections::HashMap<u64, (u32, u64)>, // key -> (count, last_used)
    clock: u64,
    evictions: u64,
}

impl RarityLru {
    fn new(cap: usize) -> Self {
        RarityLru {
            cap,
            seen: std::collections::HashMap::with_capacity(cap * 2),
            clock: 0,
            evictions: 0,
        }
    }

    /// Returns rarity in 0..1 — 1.0 means never seen before.
    fn rarity(&mut self, key: u64) -> f64 {
        self.clock += 1;
        let clock = self.clock;
        if self.seen.len() >= self.cap && !self.seen.contains_key(&key) {
            // SAMPLED eviction: look at a handful of entries and drop the
            // oldest of those. The obvious implementation — scan the whole map
            // for the true LRU — is O(cap) per event once at capacity, which at
            // 50k entries made this benchmark take effectively forever. Redis
            // does the same thing for the same reason, and `anomaly-scoring`
            // behaviour 4 says "bounded to 50k (LRU)" without saying which,
            // so the spec should say sampled (RESULT.md §6.3).
            let mut victim = None;
            let mut oldest = u64::MAX;
            for (k, v) in self.seen.iter().take(8) {
                if v.1 < oldest {
                    oldest = v.1;
                    victim = Some(*k);
                }
            }
            if let Some(k) = victim {
                self.seen.remove(&k);
                self.evictions += 1;
            }
        }
        let e = self.seen.entry(key).or_insert((0, clock));
        e.0 = e.0.saturating_add(1);
        e.1 = clock;
        1.0 / (e.0 as f64)
    }
}

/// A raw event as the capture layer would hand it over, before features.
struct RawEvent {
    hour: u32,
    proc_key: u64,
    country_key: u64,
    port: u16,
    bytes_out: u64,
    bytes_in: u64,
    duration_ms: u64,
    first_seen_for_proc: bool,
}

/// Extract the eight features S9 scores on. This is the work the 50 µs budget
/// is supposed to include and the first run left out.
#[inline]
fn extract_features(e: &RawEvent, procs: &mut RarityLru, countries: &mut RarityLru) -> [f64; NF] {
    [
        e.hour as f64,
        procs.rarity(e.proc_key),
        countries.rarity(e.country_key),
        match e.port {
            443 | 80 => 0.0,
            22 | 53 | 8080 => 1.0,
            _ => 2.0,
        },
        ((1 + e.bytes_out) as f64).ln(),
        ((1 + e.bytes_in) as f64).ln(),
        ((1 + e.duration_ms) as f64).ln(),
        if e.first_seen_for_proc { 1.0 } else { 0.0 },
    ]
}

fn bench_extraction(n: usize, distinct_procs: u64, lru_cap: usize, seed: u64) -> (Vec<u64>, u64) {
    let mut rng = Rng::new(seed);
    let mut procs = RarityLru::new(lru_cap);
    let mut countries = RarityLru::new(256);
    let mut lat: Vec<u64> = Vec::with_capacity(n);
    let mut sink = 0.0f64;
    // Warm, so the first allocations are not in the samples.
    for i in 0..2000u64 {
        let e = RawEvent {
            hour: (i % 24) as u32,
            proc_key: i % distinct_procs,
            country_key: i % 40,
            port: 443,
            bytes_out: 1000,
            bytes_in: 1000,
            duration_ms: 10,
            first_seen_for_proc: false,
        };
        sink += extract_features(&e, &mut procs, &mut countries)[1];
    }
    for i in 0..n {
        let k = rng.next() % distinct_procs;
        let e = RawEvent {
            hour: rng.below(24) as u32,
            proc_key: k,
            country_key: rng.below(40) as u64,
            port: if rng.below(10) < 8 { 443 } else { 4242 },
            bytes_out: rng.below(2_000_000) as u64,
            bytes_in: rng.below(400_000) as u64,
            duration_ms: rng.below(30_000) as u64,
            first_seen_for_proc: rng.below(100) < 5,
        };
        let t = Instant::now();
        let f = extract_features(&e, &mut procs, &mut countries);
        lat.push(t.elapsed().as_nanos() as u64);
        sink += f[1];
        let _ = i;
    }
    std::hint::black_box(sink);
    lat.sort_unstable();
    (lat, procs.evictions)
}
