#![recursion_limit = "512"]
//! S6 — can SQLCipher keep up with the pipeline?
//!
//! Throwaway spike. Answers one question with numbers; see ../RESULT.md.
//!
//! Budgets this is judged against (the spike invents none):
//!   03-agent/03-event-pipeline/SECTION.md — at 5,000 events/s sustained:
//!     < 1 core-% per 1,000 events/s, end-to-end p99 < 100 ms, RSS < 60 MB
//!   03-agent/01-runtime/SECTION.md — < 0.3% of one core idle, < 25 MB RSS
//!   00-foundation/contracts/storage-api.md §5 — events: 30 days or 5 GB
//!
//! Latency here is emit -> committed: the clock starts when the event is
//! handed to the writer and stops when the transaction that contains it
//! returns. That includes queue wait and batch fill, which is the point —
//! those are the parts a 100 ms budget actually has to pay for. The budget
//! says "emit -> stored + rules evaluated"; there is no rules engine here,
//! so this is the storage half only. RESULT.md says so too.

use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};

// ----------------------------------------------------------------- measurement
// These three are lifted from the S2 spike so the two sets of numbers are
// produced the same way. S2 §3.4 showed wall-clock A/B is unusable per run.

/// This process's own user+system jiffies.
fn self_cpu_ticks() -> f64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    // utime is field 14, stime 15 (1-based), after the possibly-spaced comm in parens.
    let rest = match s.rfind(')') {
        Some(i) => &s[i + 1..],
        None => return 0.0,
    };
    let f: Vec<&str> = rest.split_whitespace().collect();
    if f.len() < 13 {
        return 0.0;
    }
    let u: f64 = f[11].parse().unwrap_or(0.0);
    let k: f64 = f[12].parse().unwrap_or(0.0);
    u + k
}

fn self_rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let pages: u64 = s.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    pages * 4 // 4 KiB pages
}

fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[i.min(sorted.len() - 1)]
}

// ------------------------------------------------------------------- generator

/// xorshift64*, so the spike needs no rand crate.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[(self.next() % v.len() as u64) as usize]
    }
    fn range(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const PROGS: &[(&str, &str)] = &[
    ("chrome", "/opt/google/chrome/chrome"),
    ("curl", "/usr/bin/curl"),
    ("apt-get", "/usr/bin/apt-get"),
    ("git", "/usr/bin/git"),
    ("NetworkManager", "/usr/sbin/NetworkManager"),
    ("node", "/usr/bin/node"),
    ("systemd-resolved", "/usr/lib/systemd/systemd-resolved"),
    ("dockerd", "/usr/bin/dockerd"),
];
const DOMAINS: &[&str] = &[
    "github.com", "api.github.com", "clients4.google.com", "archive.ubuntu.com",
    "registry.npmjs.org", "fonts.gstatic.com", "login.microsoftonline.com",
    "telemetry.example.net",
];
const MODULES: &[&str] = &["capture.network", "capture.process", "capture.dns", "capture.file"];

/// One normalized event, as the envelope in
/// 00-foundation/contracts/event-schema.md §1 plus the body its category
/// implies. The ten columns the row carries are exactly the indexed fields in
/// storage-api.md §4; the rest of the event lives in `doc`.
struct Ev {
    id: String,
    seq: u64,
    ts: String,
    category: &'static str,
    etype: &'static str,
    module: &'static str,
    pname: &'static str,
    pid: i64,
    dip: Option<String>,
    dnsname: Option<String>,
    fpath: Option<String>,
    labtrain: Option<i64>,
    doc: String,
    emit: Instant,
}

/// ULID-shaped id without the crate: 48-bit ms timestamp then 80 bits of
/// randomness, Crockford base32. Monotonicity within a ms is not needed here.
fn ulid(rng: &mut Rng, ms: u64) -> String {
    const A: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let mut out = [b'0'; 26];
    let mut t = ms & ((1 << 48) - 1);
    for i in (0..10).rev() {
        out[i] = A[(t & 31) as usize];
        t >>= 5;
    }
    let (mut a, mut b) = (rng.next(), rng.next());
    for i in (18..26).rev() {
        out[i] = A[(a & 31) as usize];
        a >>= 5;
    }
    for i in (10..18).rev() {
        out[i] = A[(b & 31) as usize];
        b >>= 5;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn rfc3339_us(ms: u64, us_extra: u64) -> String {
    // Good enough for a spike: seconds since epoch rendered as a fixed date
    // plus the real sub-second part, so the string length and sort order match
    // what the contract asks for (RFC 3339 UTC with microseconds).
    let secs = ms / 1000;
    let us = (ms % 1000) * 1000 + us_extra % 1000;
    let days = secs / 86_400;
    let rem = secs % 86_400;
    format!(
        "2026-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
        1 + (days % 12),
        1 + (days % 28),
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60,
        us
    )
}

// `card` bounds how many DISTINCT values the indexed columns can take, which is
// the one generator property RESULT.md §4.6 calls out as most likely pessimistic:
// random octets give a near-unique destination per event, while real traffic
// repeats destinations heavily. card.dests == 0 keeps the original unbounded
// behaviour so every earlier figure still reproduces.
#[derive(Clone, Copy)]
struct Card {
    dests: u64,
    pids: u64,
}

impl Card {
    // Draw the n-th member of a bounded pool, or an unbounded random value.
    fn pick_dest(&self, rng: &mut Rng) -> String {
        if self.dests == 0 {
            return format!(
                "{}.{}.{}.{}",
                1 + rng.range(223),
                rng.range(256),
                rng.range(256),
                1 + rng.range(254)
            );
        }
        // A pool index, then a deterministic address for it: the same index
        // always yields the same string, so the B-tree sees repeated keys.
        //
        // The index is MIXED across the whole address space first. Deriving the
        // octets from i directly would give a small pool only low addresses
        // ("1.0.0.1"), whose strings are shorter than a random full-range one --
        // so a smaller pool would look cheaper partly because its rows are
        // smaller, confounding the amplification this knob exists to measure.
        let mut h = rng.range(self.dests).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 29;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 32;
        format!(
            "{}.{}.{}.{}",
            1 + (h >> 24) % 223,
            (h >> 16) % 256,
            (h >> 8) % 256,
            1 + h % 254
        )
    }

    fn pick_pid(&self, rng: &mut Rng) -> i64 {
        let span = if self.pids == 0 { 60_000 } else { self.pids };
        1000 + rng.range(span) as i64
    }
}

fn gen_event(rng: &mut Rng, seq: u64, agent: &str, host: &str, card: Card) -> Ev {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let ms = now.as_millis() as u64;
    let id = ulid(rng, ms);
    let ts = rfc3339_us(ms, now.subsec_micros() as u64);
    let (pname, pexe) = *rng.pick(PROGS);
    let pid = card.pick_pid(rng);

    // Category mix: connection-heavy, which is what the Globe and the
    // per-program view are fed by. 60 / 25 / 15 network / process / dns.
    let roll = rng.range(100);
    let (category, etype, module): (&str, &str, &str) = if roll < 60 {
        ("network", "connection", "capture.network")
    } else if roll < 85 {
        ("process", "start", "capture.process")
    } else {
        ("dns", "protocol", "capture.dns")
    };
    let _ = MODULES;

    let mut dip = None;
    let mut dnsname = None;
    let mut fpath = None;
    // symbiot.labels.training is one of the ten indexed fields; most events
    // carry no label, which is why the column is mostly NULL.
    let labtrain = if rng.range(100) < 3 { Some(rng.range(2) as i64) } else { None };

    let body = match category {
        "network" => {
            let ip = card.pick_dest(rng);
            let port = *rng.pick(&[443u64, 80, 22, 53, 4242, 8080]);
            dip = Some(ip.clone());
            format!(
                r#","network":{{"transport":"tcp","direction":"outbound","bytes":{}}},"destination":{{"ip":"{}","port":{},"geo":{{"country_iso_code":"{}","city_name":"{}"}},"as":{{"number":{},"organization":{{"name":"{}"}}}}}},"source":{{"ip":"192.168.1.{}","port":{}}}"#,
                rng.range(2_000_000),
                ip,
                port,
                rng.pick(&["US", "DE", "BG", "SG", "BR", "NL"]),
                rng.pick(&["Ashburn", "Frankfurt", "Sofia", "Singapore", "Sao Paulo", "Amsterdam"]),
                rng.range(65000),
                rng.pick(&["Cloudflare, Inc.", "Google LLC", "Hetzner Online GmbH", "Amazon.com, Inc."]),
                rng.range(255),
                32768 + rng.range(28000)
            )
        }
        "process" => {
            let path = format!("/usr/lib/{}/{}", pname, rng.range(900));
            fpath = Some(path.clone());
            format!(
                r#","process":{{"ppid":{},"command_line":"{} --flag{} --other","start":"{}","executable":"{}","hash":{{"sha256":"{:064x}"}},"user":{{"name":"{}","id":"{}"}}}},"file":{{"path":"{}"}}"#,
                1 + rng.range(5000),
                pexe,
                rng.range(40),
                ts,
                pexe,
                rng.next() as u128 * rng.next() as u128,
                rng.pick(&["sng", "root", "systemd-resolve"]),
                rng.range(2000),
                path
            )
        }
        _ => {
            let d = format!("{}{}", if rng.range(100) < 20 { "www." } else { "" }, rng.pick(DOMAINS));
            dnsname = Some(d.clone());
            format!(
                r#","dns":{{"question":{{"name":"{}","type":"{}"}},"answers":[{{"data":"{}.{}.{}.{}","type":"A","ttl":{}}}],"response_code":"NOERROR","resolved_ip":["93.184.216.{}"]}}"#,
                d,
                rng.pick(&["A", "AAAA", "HTTPS"]),
                1 + rng.range(223),
                rng.range(256),
                rng.range(256),
                1 + rng.range(254),
                rng.range(3600),
                rng.range(255)
            )
        }
    };

    // The envelope: every field required by event-schema.md §1.
    let doc = format!(
        r#"{{"schema":{{"version":"1.0"}},"@timestamp":"{ts}","event":{{"id":"{id}","ingested":"{ts}","kind":"event","category":"{category}","type":"{etype}","action":"{action}","outcome":"success","module":"{module}","sequence":{seq}}},"agent":{{"id":"{agent}","version":"0.0.0-spike"}},"host":{{"hostname":"{host}"}},"symbiot":{{"redactions":[]{labels}}},"process":{{"name":"{pname}","pid":{pid}}}{body}}}"#,
        action = match category {
            "network" => "connect",
            "process" => "exec",
            _ => "dns_query",
        },
        labels = match labtrain {
            Some(v) => format!(r#","labels":{{"training":{}}}"#, v),
            None => String::new(),
        },
    );

    Ev {
        id,
        seq,
        ts,
        category,
        etype,
        module,
        pname,
        pid,
        dip,
        dnsname,
        fpath,
        labtrain,
        doc,
        emit: Instant::now(),
    }
}

// ----------------------------------------------------------------------- store

/// Open the store. `key` of None is the no-cipher control: SQLCipher without
/// `PRAGMA key` is a plain SQLite file, same library and same code path.
fn open(path: &str, key: Option<&str>, sync: &str, indexes: bool, autockpt: i64) -> Connection {
    open_av(path, key, sync, indexes, autockpt, 0)
}

/// `autovac` is SQLite's `auto_vacuum`: 0 NONE (the default, and what every
/// figure above was measured with), 1 FULL, 2 INCREMENTAL. It only takes effect
/// when set BEFORE the first table exists, which is why it is an open-time
/// argument and not something a retention job can turn on later -- see §7.
fn open_av(
    path: &str,
    key: Option<&str>,
    sync: &str,
    indexes: bool,
    autockpt: i64,
    autovac: i64,
) -> Connection {
    let c = Connection::open(path).expect("open");
    if let Some(k) = key {
        // Must be the first statement on the connection.
        c.pragma_update(None, "key", k).expect("PRAGMA key");
    }
    if autovac > 0 {
        // Must precede both WAL and the schema.
        c.pragma_update(None, "auto_vacuum", autovac).expect("auto_vacuum");
    }
    c.pragma_update(None, "journal_mode", "WAL").expect("WAL");
    c.pragma_update(None, "synchronous", sync).expect("synchronous");
    // 0 turns the automatic checkpoint off, which moves the WAL checkpoint off
    // the commit path. The default (1000 pages) is what produces the latency
    // tail measured in RESULT.md §3.
    if autockpt >= 0 {
        c.pragma_update(None, "wal_autocheckpoint", autockpt).expect("wal_autocheckpoint");
    }
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS events(
            id TEXT PRIMARY KEY, seq INTEGER NOT NULL, ts TEXT NOT NULL,
            category TEXT NOT NULL, etype TEXT NOT NULL, module TEXT NOT NULL,
            pname TEXT, pid INTEGER, dip TEXT, dnsname TEXT, fpath TEXT,
            labtrain INTEGER, doc TEXT NOT NULL)",
    )
    .expect("schema");
    if indexes {
        // The minimum indexed set in storage-api.md §4, one index per field.
        c.execute_batch(
            "CREATE INDEX IF NOT EXISTS i_ts ON events(ts);
             CREATE INDEX IF NOT EXISTS i_cat ON events(category);
             CREATE INDEX IF NOT EXISTS i_type ON events(etype);
             CREATE INDEX IF NOT EXISTS i_mod ON events(module);
             CREATE INDEX IF NOT EXISTS i_pname ON events(pname);
             CREATE INDEX IF NOT EXISTS i_pid ON events(pid);
             CREATE INDEX IF NOT EXISTS i_dip ON events(dip);
             CREATE INDEX IF NOT EXISTS i_dns ON events(dnsname);
             CREATE INDEX IF NOT EXISTS i_fpath ON events(fpath);
             CREATE INDEX IF NOT EXISTS i_lab ON events(labtrain);",
        )
        .expect("indexes");
    }
    c
}

fn db_bytes(path: &str) -> u64 {
    let f = |p: String| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    f(path.to_string()) + f(format!("{path}-wal")) + f(format!("{path}-shm"))
}

// ------------------------------------------------------------------------- run

struct Cfg {
    rate: u64,
    dur: u64,
    batch: usize,
    flush_ms: u64,
    sync: String,
    indexes: bool,
    cipher: bool,
    readers: u64,
    no_store: bool,
    db: String,
    label: String,
    queue: usize,
    autockpt: i64,
    ckpt_ms: u64,
    trace: Option<String>,
    card: Card,
}

fn run(cfg: Cfg) {
    let _ = std::fs::remove_file(&cfg.db);
    let _ = std::fs::remove_file(format!("{}-wal", cfg.db));
    let _ = std::fs::remove_file(format!("{}-shm", cfg.db));

    let key = if cfg.cipher { Some("s6-spike-key-not-a-real-secret") } else { None };
    let stop = Arc::new(AtomicBool::new(false));
    let generated = Arc::new(AtomicU64::new(0));
    let dropped = Arc::new(AtomicU64::new(0));
    let doc_bytes = Arc::new(AtomicU64::new(0));

    // Bounded, and it sheds rather than blocks — 03-agent/03-event-pipeline/
    // event-queue behaviors 1-3: the queue holds at most
    // `capture.queue_capacity` (default 50,000), `emit` never awaits, and
    // intake beyond what can be absorbed is shed. An unbounded channel models
    // nothing real: it just converts a throughput shortfall into RSS.
    let (tx, rx) = mpsc::sync_channel::<Ev>(cfg.queue);
    // The writer reports how long opening the store took, and the producer
    // does not start until it has. SQLCipher derives its key at open with
    // PBKDF2, which costs hundreds of ms; folding that into the per-event
    // latency would be measuring the wrong thing. It is reported on its own,
    // because 03-agent/01-runtime/SECTION.md has a "startup to ready" budget.
    let (ready_tx, ready_rx) = mpsc::channel::<(u64, String)>();

    // ---- writer: batch by size OR by flush interval, whichever comes first.
    // The interval matters more than it looks: at a desktop rate a size-only
    // batch would sit half-empty for seconds and blow the latency budget on
    // its own, with no help from SQLCipher at all.
    let wcfg = (cfg.db.clone(), cfg.sync.clone(), cfg.indexes, cfg.batch, cfg.flush_ms, cfg.no_store, cfg.autockpt);
    let trace_path = cfg.trace.clone();
    let w_docb = doc_bytes.clone();
    let writer = std::thread::spawn(move || {
        let (db, sync, indexes, batch, flush_ms, no_store, autockpt) = wcfg;
        let t_open = Instant::now();
        let mut conn = if no_store { None } else { Some(open(&db, key, &sync, indexes, autockpt)) };
        let open_us = t_open.elapsed().as_micros() as u64;
        let cipher_version = conn
            .as_ref()
            .and_then(|c| {
                c.query_row("PRAGMA cipher_version", [], |r| r.get::<_, String>(0)).ok()
            })
            .unwrap_or_else(|| "none (plain SQLite)".to_string());
        let _ = ready_tx.send((open_us, cipher_version));
        // Per-commit trace: when it happened, how many events it carried, how
        // long the commit took and the oldest event's wait. This is what tells
        // a tail apart from a steady cost.
        let mut trace: Vec<(u64, usize, u64, u64)> = Vec::new();
        let run_t0 = Instant::now();
        let mut lat: Vec<u64> = Vec::with_capacity(1 << 20);
        let mut commit_us: Vec<u64> = Vec::with_capacity(1 << 14);
        let mut buf: Vec<Ev> = Vec::with_capacity(batch);
        let mut last_flush = Instant::now();
        loop {
            let timeout = Duration::from_millis(flush_ms.max(1));
            match rx.recv_timeout(timeout) {
                Ok(e) => {
                    w_docb.fetch_add(e.doc.len() as u64, Ordering::Relaxed);
                    buf.push(e);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    if buf.is_empty() {
                        break;
                    }
                }
            }
            let due = buf.len() >= batch || last_flush.elapsed() >= timeout;
            if buf.is_empty() || !due {
                continue;
            }
            let t0 = Instant::now();
            if let Some(c) = conn.as_mut() {
                let tr = c.transaction().expect("txn");
                {
                    let mut st = tr
                        .prepare_cached(
                            "INSERT INTO events(id,seq,ts,category,etype,module,pname,pid,dip,dnsname,fpath,labtrain,doc)
                             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                        )
                        .expect("prep");
                    for e in &buf {
                        st.execute(params![
                            e.id, e.seq, e.ts, e.category, e.etype, e.module, e.pname, e.pid,
                            e.dip, e.dnsname, e.fpath, e.labtrain, e.doc
                        ])
                        .expect("insert");
                    }
                }
                tr.commit().expect("commit");
            }
            let commit_done = Instant::now();
            commit_us.push(commit_done.duration_since(t0).as_micros() as u64);
            let n_in_batch = buf.len();
            let mut worst = 0u64;
            for e in buf.drain(..) {
                let l = commit_done.duration_since(e.emit).as_micros() as u64;
                if l > worst {
                    worst = l;
                }
                lat.push(l);
            }
            trace.push((
                commit_done.duration_since(run_t0).as_millis() as u64,
                n_in_batch,
                commit_done.duration_since(t0).as_micros() as u64,
                worst,
            ));
            last_flush = Instant::now();
        }
        if let Some(tp) = trace_path {
            if let Ok(mut f) = std::fs::File::create(&tp) {
                let _ = writeln!(f, "offset_ms\tevents\tcommit_us\tworst_lat_us");
                for (o, n, c, w) in &trace {
                    let _ = writeln!(f, "{o}\t{n}\t{c}\t{w}");
                }
            }
        }
        lat.sort_unstable();
        commit_us.sort_unstable();
        (lat, commit_us)
    });

    // Wait for the store to be open before generating anything.
    let (open_us, cipher_version) = ready_rx.recv().expect("writer ready");

    // ---- checkpointer: PASSIVE checkpoints on their own connection, so the
    // WAL stays bounded without ever blocking a commit. This is the shape the
    // spec needs: autocheckpoint on the write path costs latency, and
    // autocheckpoint off costs unbounded WAL (RESULT.md §2).
    let mut ckpt_thread = None;
    let mut ckpt_stats = Arc::new((AtomicU64::new(0), AtomicU64::new(0))); // runs, peak wal bytes
    if cfg.ckpt_ms > 0 {
        let (db, sync, stop, st) = (cfg.db.clone(), cfg.sync.clone(), stop.clone(), ckpt_stats.clone());
        let ms = cfg.ckpt_ms;
        ckpt_thread = Some(std::thread::spawn(move || {
            let c = open(&db, key, &sync, false, 0);
            let mut worst = 0u64;
            while !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(ms));
                let w = std::fs::metadata(format!("{db}-wal")).map(|m| m.len()).unwrap_or(0);
                if w > st.1.load(Ordering::Relaxed) {
                    st.1.store(w, Ordering::Relaxed);
                }
                let t0 = Instant::now();
                let _ = c.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |r| r.get::<_, i64>(0));
                let d = t0.elapsed().as_micros() as u64;
                if d > worst {
                    worst = d;
                }
                st.0.fetch_add(1, Ordering::Relaxed);
            }
            worst
        }));
    }

    // ---- readers: query_events-shaped reads against the live writer, which is
    // the half of the S6 row that is about the UI rather than the pipeline.
    let mut readers = Vec::new();
    for n in 0..cfg.readers {
        let (db, sync, stop) = (cfg.db.clone(), cfg.sync.clone(), stop.clone());
        readers.push(std::thread::spawn(move || {
            // The writer has already created the file and the schema.
            let c = open(&db, key, &sync, false, -1);
            let mut rl: Vec<u64> = Vec::new();
            let mut rows = 0u64;
            let mut rng = Rng(0x5EED_0000 + n + 1);
            while !stop.load(Ordering::Relaxed) {
                let t0 = Instant::now();
                // The three shapes the App actually asks for: recent page,
                // one program's connections, one destination's history.
                let got: u64 = match rng.range(3) {
                    0 => c
                        .query_row(
                            "SELECT count(*) FROM (SELECT id FROM events ORDER BY ts DESC LIMIT 200)",
                            [],
                            |r| r.get(0),
                        )
                        .unwrap_or(0),
                    1 => c
                        .query_row(
                            "SELECT count(*) FROM (SELECT id FROM events WHERE pname=?1 ORDER BY ts DESC LIMIT 200)",
                            params![PROGS[(rng.range(PROGS.len() as u64)) as usize].0],
                            |r| r.get(0),
                        )
                        .unwrap_or(0),
                    _ => c
                        .query_row(
                            "SELECT count(*) FROM (SELECT id FROM events WHERE category='dns' AND dnsname=?1 LIMIT 200)",
                            params![DOMAINS[(rng.range(DOMAINS.len() as u64)) as usize]],
                            |r| r.get(0),
                        )
                        .unwrap_or(0),
                };
                rl.push(t0.elapsed().as_micros() as u64);
                rows += got;
                std::thread::sleep(Duration::from_millis(20));
            }
            rl.sort_unstable();
            (rl, rows)
        }));
    }

    // ---- producer: per-millisecond pacing, as S2 did.
    let cpu0 = self_cpu_ticks();
    let wall0 = Instant::now();
    let mut peak_rss = self_rss_kb();

    let agent = "9f1c0d6a-0000-4000-8000-000000000001";
    let host = "s6-reference-laptop";
    let mut rng = Rng(0x5EED_1234_5678_9ABC);
    let card = cfg.card;
    let mut seq = 0u64;
    let mut emit_us: Vec<u64> = Vec::with_capacity(1 << 20);
    let per_ms = (cfg.rate as f64 / 1000.0).max(0.0);
    let mut credit = 0.0f64;
    let deadline = wall0 + Duration::from_secs(cfg.dur);
    let mut next_tick = Instant::now();
    while Instant::now() < deadline {
        next_tick += Duration::from_millis(1);
        credit += per_ms;
        while credit >= 1.0 {
            seq += 1;
            let e = gen_event(&mut rng, seq, agent, host, card);
            generated.fetch_add(1, Ordering::Relaxed);
            // behavior 1: emit returns in < 5 µs p99 and never awaits.
            let t_emit = Instant::now();
            match tx.try_send(e) {
                Ok(()) => {}
                Err(mpsc::TrySendError::Full(_)) => {
                    dropped.fetch_add(1, Ordering::Relaxed);
                }
                Err(mpsc::TrySendError::Disconnected(_)) => break,
            }
            emit_us.push(t_emit.elapsed().as_micros() as u64);
            credit -= 1.0;
        }
        if seq % 4096 == 0 {
            let r = self_rss_kb();
            if r > peak_rss {
                peak_rss = r;
            }
        }
        let now = Instant::now();
        if next_tick > now {
            std::thread::sleep(next_tick - now);
        } else {
            next_tick = now;
        }
    }
    drop(tx);
    let (lat, commit_us) = writer.join().expect("writer");
    stop.store(true, Ordering::Relaxed);
    let wall = wall0.elapsed();
    let cpu_ticks = self_cpu_ticks() - cpu0;
    let r = self_rss_kb();
    if r > peak_rss {
        peak_rss = r;
    }

    let ckpt_worst_us = match ckpt_thread {
        Some(h) => h.join().unwrap_or(0),
        None => 0,
    };
    let mut rlat: Vec<u64> = Vec::new();
    let mut rrows = 0u64;
    for h in readers {
        let (mut v, rows) = h.join().expect("reader");
        rlat.append(&mut v);
        rrows += rows;
    }
    rlat.sort_unstable();

    let hz = 100.0; // CLK_TCK
    let cpu_s = cpu_ticks / hz;
    let core_pct = 100.0 * cpu_s / wall.as_secs_f64();
    emit_us.sort_unstable();
    let gen = generated.load(Ordering::Relaxed);
    let drops = dropped.load(Ordering::Relaxed);
    let stored = lat.len() as u64;
    let bytes = if cfg.no_store { 0 } else { db_bytes(&cfg.db) };
    let docb = doc_bytes.load(Ordering::Relaxed);
    let per_ev = if stored > 0 { bytes as f64 / stored as f64 } else { 0.0 };
    let achieved = gen as f64 / wall.as_secs_f64();

    // Storage growth per day, at this run's achieved rate and at the two rates
    // the specs name, against the 5 GB default cap in storage-api.md §5.
    let gb_day = |rate: f64| per_ev * rate * 86_400.0 / 1e9;

    let summary = serde_json::json!({
        "label": cfg.label,
        "cipher_version": cipher_version, "open_us": open_us,
        "cipher": cfg.cipher, "indexes": cfg.indexes, "sync": cfg.sync, "autockpt": cfg.autockpt,
        "batch": cfg.batch, "flush_ms": cfg.flush_ms, "readers": cfg.readers,
        "no_store": cfg.no_store,
        "target_rate": cfg.rate, "achieved_rate": (achieved * 10.0).round() / 10.0,
        "dur_s": (wall.as_secs_f64() * 100.0).round() / 100.0,
        "queue_capacity": cfg.queue,
        "generated": gen, "stored": stored, "commits": commit_us.len(),
        "dropped": drops,
        "drop_pct": if gen > 0 { (drops as f64 * 100.0 / gen as f64 * 100.0).round() / 100.0 } else { 0.0 },
        "stored_rate": ((stored as f64 / wall.as_secs_f64()) * 10.0).round() / 10.0,
        "emit_us_p99": pct(&emit_us, 0.99), "emit_us_max": emit_us.last().copied().unwrap_or(0),
        "core_pct": (core_pct * 1000.0).round() / 1000.0,
        "core_pct_per_1k_eps": if achieved > 0.0 { (core_pct / (achieved / 1000.0) * 1000.0).round() / 1000.0 } else { 0.0 },
        "peak_rss_kb": peak_rss,
        "lat_us_p50": pct(&lat, 0.50), "lat_us_p95": pct(&lat, 0.95),
        "lat_us_p99": pct(&lat, 0.99), "lat_us_p999": pct(&lat, 0.999),
        "lat_us_max": lat.last().copied().unwrap_or(0),
        "commit_us_p50": pct(&commit_us, 0.50), "commit_us_p99": pct(&commit_us, 0.99),
        "read_n": rlat.len(), "read_rows": rrows,
        "read_us_p50": pct(&rlat, 0.50), "read_us_p99": pct(&rlat, 0.99),
        "read_us_max": rlat.last().copied().unwrap_or(0),
        "ckpt_ms": cfg.ckpt_ms,
        "ckpt_runs": ckpt_stats.0.load(Ordering::Relaxed),
        "ckpt_peak_wal_bytes": ckpt_stats.1.load(Ordering::Relaxed),
        "ckpt_worst_us": ckpt_worst_us,
        "db_bytes": bytes, "doc_bytes_mean": if stored > 0 { docb / stored } else { 0 },
        "bytes_per_event": (per_ev * 10.0).round() / 10.0,
        "gb_per_day_at_achieved": (gb_day(achieved) * 100.0).round() / 100.0,
        "gb_per_day_at_200": (gb_day(200.0) * 100.0).round() / 100.0,
        "gb_per_day_at_5000": (gb_day(5000.0) * 100.0).round() / 100.0,
        "days_to_5gb_at_200": if gb_day(200.0) > 0.0 { (5.0 / gb_day(200.0) * 100.0).round() / 100.0 } else { 0.0 },
        "days_to_5gb_at_5000": if gb_day(5000.0) > 0.0 { (5.0 / gb_day(5000.0) * 1000.0).round() / 1000.0 } else { 0.0 },
    });
    println!("S6_SUMMARY {}", summary);
    let _ = std::io::stdout().flush();
}

// ------------------------------------------------------- spec behaviour checks

/// encrypted-storage behaviors 1, 2 and 3. Cheap once the store exists, and
/// behavior 3 asks for exactly this test.
fn checks(dir: &str) {
    let mut pass = 0;
    let mut fail = 0;
    let mut say = |ok: bool, what: &str, detail: String| {
        if ok {
            pass += 1;
        } else {
            fail += 1;
        }
        println!("{} {} — {}", if ok { "PASS" } else { "FAIL" }, what, detail);
    };

    let keys = format!("{dir}/keys");
    std::fs::create_dir_all(&keys).expect("mkdir");
    let keyfile = format!("{keys}/storage.key");
    let db = format!("{dir}/symbiot.db");
    let _ = std::fs::remove_file(&db);

    // behavior 1: 256-bit key, 0600 in a 0700 directory.
    let mut raw = [0u8; 32];
    let mut rng = Rng(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64 | 1);
    for c in raw.chunks_mut(8) {
        let v = rng.next().to_le_bytes();
        c.copy_from_slice(&v[..c.len()]);
    }
    let hexkey: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(&keyfile, &hexkey).expect("write key");
    perms(&keyfile, 0o600);
    perms(&keys, 0o700);
    let bits = hexkey.len() * 4;
    say(
        bits == 256 && mode(&keyfile) == 0o600 && mode(&keys) == 0o700,
        "behavior 1: 256-bit key, 0600 key file in a 0700 dir",
        format!("{bits} bits, key {:o}, dir {:o}", mode(&keyfile), mode(&keys)),
    );

    // Create the encrypted database with that key.
    {
        let c = open(&db, Some(&hexkey), "NORMAL", false, -1);
        c.execute("INSERT INTO events(id,seq,ts,category,etype,module,doc) VALUES('x',1,'t','network','connection','m','{}')", [])
            .expect("insert");
    }

    // behavior 3: plain SQLite cannot open it.
    let plain = std::process::Command::new("sqlite3")
        .arg(&db)
        .arg("select count(*) from events;")
        .output();
    let refused = match &plain {
        Ok(o) => !o.status.success() || String::from_utf8_lossy(&o.stderr).contains("not a database"),
        Err(_) => false,
    };
    let detail = match &plain {
        Ok(o) => format!(
            "sqlite3 exit {:?}, stderr {:?}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr).trim()
        ),
        Err(e) => format!("sqlite3 not runnable: {e}"),
    };
    say(refused, "behavior 3: plain SQLite cannot open the encrypted file", detail);

    // And the same file DOES open with the key — otherwise the test above
    // would pass for the wrong reason (a corrupt file refuses everyone).
    let keyed = std::panic::catch_unwind(|| {
        let c = open(&db, Some(&hexkey), "NORMAL", false, -1);
        c.query_row("SELECT count(*) FROM events", [], |r| r.get::<_, i64>(0)).unwrap_or(-1)
    });
    say(
        matches!(keyed, Ok(n) if n == 1),
        "control: the same file opens with the key and holds the row",
        format!("{keyed:?}"),
    );

    // behavior 2: permissions wider than 0600 must be refused.
    perms(&keyfile, 0o644);
    let m = mode(&keyfile);
    let refuse = m & 0o077 != 0;
    say(
        refuse,
        "behavior 2: a key file wider than 0600 is detectable (the Agent must refuse)",
        format!("mode {m:o} -> would report 'storage key permissions too open'"),
    );
    perms(&keyfile, 0o600);

    println!("CHECKS pass={pass} fail={fail}");
    if fail > 0 {
        std::process::exit(1);
    }
}

fn mode(p: &str) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).map(|m| m.permissions().mode() & 0o7777).unwrap_or(0)
}
fn perms(p: &str, m: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(m));
}

/// encrypted-storage behavior 8, write half: insert in a loop, print the row
/// count reached, and let the parent kill -9 us mid-transaction.
fn crash_write(db: &str) {
    let key = "s6-spike-key-not-a-real-secret";
    let mut c = open(db, Some(key), "NORMAL", true, -1);
    let mut rng = Rng(0xC0FFEE);
    let mut n = 0u64;
    loop {
        let tr = c.transaction().expect("txn");
        for _ in 0..500 {
            let e = gen_event(&mut rng, n, "agent", "host", Card { dests: 0, pids: 0 });
            tr.execute(
                "INSERT INTO events(id,seq,ts,category,etype,module,pname,pid,dip,dnsname,fpath,labtrain,doc)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![e.id, e.seq, e.ts, e.category, e.etype, e.module, e.pname, e.pid, e.dip, e.dnsname, e.fpath, e.labtrain, e.doc],
            )
            .expect("insert");
            n += 1;
        }
        tr.commit().expect("commit");
        println!("COMMITTED {n}");
        let _ = std::io::stdout().flush();
    }
}

/// behavior 8, verify half: after kill -9, the database opens cleanly.
fn crash_verify(db: &str) {
    let key = "s6-spike-key-not-a-real-secret";
    let c = open(db, Some(key), "NORMAL", false, -1);
    let n: i64 = c.query_row("SELECT count(*) FROM events", [], |r| r.get(0)).expect("count");
    let ck: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0)).expect("integrity");
    println!("AFTER_KILL rows={n} integrity_check={ck}");
    if ck != "ok" {
        std::process::exit(1);
    }
}

// ------------------------------------------------------------------------ main

// --------------------------------------------------------------- retention (§7)
//
// `encrypted-storage` behavior 6: "a retention job runs hourly and deletes
// events older than storage.events_max_days or oldest-first above
// storage.events_max_gb". S6 never implemented it, so the whole size-cap half of
// the contract was untested. The question this answers is narrower than "does
// DELETE work": **does deleting rows give the disk back?** A cap expressed in
// gigabytes is a promise about a FILE SIZE, and in SQLite a DELETE returns pages
// to an internal freelist rather than to the filesystem.
fn retention(db: &str, events: u64, autovac: i64, reclaim: &str, indexes: bool) {
    let _ = std::fs::remove_file(db);
    let _ = std::fs::remove_file(format!("{db}-wal"));
    let _ = std::fs::remove_file(format!("{db}-shm"));

    let key = "0123456789abcdef0123456789abcdef";
    let c = open_av(db, Some(key), "NORMAL", indexes, 0, autovac);
    let av: i64 = c.query_row("PRAGMA auto_vacuum", [], |r| r.get(0)).unwrap_or(-1);

    // fill
    let mut rng = Rng(0xDEAD_BEEF_0000_0001);
    let t_fill = Instant::now();
    {
        let tr = c.unchecked_transaction().expect("tx");
        {
            let mut st = tr
                .prepare_cached(
                    "INSERT INTO events(id,seq,ts,category,etype,module,pname,pid,dip,dnsname,fpath,labtrain,doc)
                     VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                )
                .expect("prep");
            for n in 1..=events {
                let e = gen_event(&mut rng, n, "agent", "host", Card { dests: 0, pids: 0 });
                st.execute(params![
                    e.id, e.seq, e.ts, e.category, e.etype, e.module, e.pname, e.pid, e.dip,
                    e.dnsname, e.fpath, e.labtrain, e.doc
                ])
                .expect("insert");
            }
        }
        tr.commit().expect("commit");
    }
    let fill_ms = t_fill.elapsed().as_millis();
    let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get::<_, i64>(0));

    let size = |p: &str| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    let on_disk = |p: &str| size(p) + size(&format!("{p}-wal"));
    let pages = |c: &Connection| -> (i64, i64, i64) {
        (
            c.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap_or(0),
            c.query_row("PRAGMA freelist_count", [], |r| r.get(0)).unwrap_or(0),
            c.query_row("PRAGMA page_size", [], |r| r.get(0)).unwrap_or(0),
        )
    };

    let rows0: i64 = c.query_row("SELECT count(*) FROM events", [], |r| r.get(0)).unwrap();
    let (pc0, fl0, psz) = pages(&c);
    let bytes0 = on_disk(db);

    // Delete the oldest half, which is what "oldest-first above events_max_gb"
    // does when the cap is exceeded by 2x.
    let t_del = Instant::now();
    let deleted = c
        .execute(
            "DELETE FROM events WHERE seq <= (SELECT max(seq)/2 FROM events)",
            [],
        )
        .expect("delete");
    let del_ms = t_del.elapsed().as_millis();
    let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get::<_, i64>(0));
    let (pc1, fl1, _) = pages(&c);
    let bytes1 = on_disk(db);

    // Now try to give the space back, by whichever route was asked for.
    let t_rec = Instant::now();
    let reclaim_note = match reclaim {
        "none" => "nothing attempted".to_string(),
        "incremental" => {
            if av == 2 {
                // This pragma frees ONE PAGE PER STEP, so it has to be driven to
                // completion. query_row and execute_batch both stop after the
                // first step, free a single page and look exactly like a flat
                // refusal -- which is how I first misread it, and it reproduces
                // identically on plain SQLite, so it is the API and not
                // SQLCipher. Passing a page count (incremental_vacuum(N)) does
                // NOT help; stepping is what does the work.
                let mut steps: u64 = 0;
                {
                    let mut st = c.prepare("PRAGMA incremental_vacuum").expect("prep iv");
                    let mut rows = st.query([]).expect("iv query");
                    while rows.next().expect("iv step").is_some() {
                        steps += 1;
                    }
                }
                format!("incremental_vacuum stepped to completion over {steps} step(s)")
            } else {
                "REFUSED: auto_vacuum is not INCREMENTAL on this file".to_string()
            }
        }
        "vacuum" => {
            c.execute_batch("VACUUM").expect("vacuum");
            "VACUUM completed".to_string()
        }
        other => format!("unknown reclaim mode {other}"),
    };
    let rec_ms = t_rec.elapsed().as_millis();
    let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get::<_, i64>(0));
    let (pc2, fl2, _) = pages(&c);
    let bytes2 = on_disk(db);
    let rows1: i64 = c.query_row("SELECT count(*) FROM events", [], |r| r.get(0)).unwrap();
    let ck: String = c
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap_or_else(|_| "FAILED".into());

    println!(
        "S6_RETENTION {{\"autovac\":{},\"autovac_effective\":{},\"reclaim\":\"{}\",\"indexes\":{},\
         \"events\":{},\"fill_ms\":{},\"rows_before\":{},\"rows_after\":{},\"deleted\":{},\
         \"delete_ms\":{},\"reclaim_ms\":{},\"reclaim_note\":\"{}\",\"page_size\":{},\
         \"pages_filled\":{},\"pages_after_delete\":{},\"pages_after_reclaim\":{},\
         \"freelist_filled\":{},\"freelist_after_delete\":{},\"freelist_after_reclaim\":{},\
         \"bytes_filled\":{},\"bytes_after_delete\":{},\"bytes_after_reclaim\":{},\
         \"pct_reclaimed\":{:.1},\"integrity\":\"{}\"}}",
        autovac, av, reclaim, indexes, events, fill_ms, rows0, rows1, deleted, del_ms, rec_ms,
        reclaim_note, psz, pc0, pc1, pc2, fl0, fl1, fl2, bytes0, bytes1, bytes2,
        if bytes0 > 0 { 100.0 * (bytes0 as f64 - bytes2 as f64) / bytes0 as f64 } else { 0.0 },
        ck
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: &str| -> String {
        a.iter()
            .position(|x| x == &format!("--{k}"))
            .and_then(|i| a.get(i + 1))
            .cloned()
            .unwrap_or_else(|| d.to_string())
    };
    let has = |k: &str| a.iter().any(|x| x == &format!("--{k}"));

    match a.get(1).map(|s| s.as_str()) {
        Some("checks") => checks(&get("dir", "/tmp/s6-checks")),
        Some("crash-write") => crash_write(&get("db", "/tmp/s6-crash.db")),
        Some("crash-verify") => crash_verify(&get("db", "/tmp/s6-crash.db")),
        Some("retention") => retention(
            &get("db", "/tmp/s6-ret.db"),
            get("events", "200000").parse().expect("events"),
            get("autovac", "0").parse().expect("autovac"),
            &get("reclaim", "none"),
            !has("no-indexes"),
        ),
        Some("run") => run(Cfg {
            rate: get("rate", "5000").parse().expect("rate"),
            dur: get("dur", "30").parse().expect("dur"),
            batch: get("batch", "500").parse().expect("batch"),
            flush_ms: get("flush-ms", "50").parse().expect("flush-ms"),
            sync: get("sync", "NORMAL"),
            indexes: !has("no-indexes"),
            cipher: !has("no-cipher"),
            readers: get("readers", "0").parse().expect("readers"),
            no_store: has("no-store"),
            queue: get("queue", "50000").parse().expect("queue"),
            autockpt: get("autockpt", "-1").parse().expect("autockpt"),
            ckpt_ms: get("ckpt-ms", "0").parse().expect("ckpt-ms"),
            db: get("db", "/tmp/s6.db"),
            label: get("label", "run"),
            trace: if has("trace") { Some(get("trace", "/tmp/s6-trace.tsv")) } else { None },
            card: Card {
                dests: get("dest-pool", "0").parse().expect("dest-pool"),
                pids: get("pid-pool", "0").parse().expect("pid-pool"),
            },
        }),
        _ => {
            eprintln!(
                "usage:\n  s6 run [--rate N] [--dur S] [--batch N] [--flush-ms N] [--sync NORMAL|FULL] [--autockpt N] [--ckpt-ms N]\n         [--no-indexes] [--no-cipher] [--readers N] [--queue N] [--no-store] [--db PATH] [--label L] [--trace PATH]\n         [--dest-pool N] [--pid-pool N]   distinct values for the indexed dip/pid columns; 0 = unbounded (the original behaviour)\n  s6 retention [--db PATH] [--events N] [--autovac 0|1|2] [--reclaim none|incremental|vacuum] [--no-indexes]
  s6 checks [--dir D]\n  s6 crash-write [--db PATH]\n  s6 crash-verify [--db PATH]"
            );
            std::process::exit(2);
        }
    }
}
