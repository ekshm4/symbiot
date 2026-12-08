//! The known-destinations cache — `03-agent/03-event-pipeline/known-destinations-cache`.
//!
//! One record per public destination IP, plus one aggregate per private range.
//! It answers "have we seen this before, and should anyone care", which is
//! what the Globe and the rollups both read.
//!
//! ponytail: an in-memory table with explicit `save`/`load` against the
//! pipeline's SQLite connection, rather than a row-per-write ORM. The whole
//! table is small (`max_records`, default 50k) and the hot path is the upsert,
//! which must stay off the disk to hold behaviour 10's 20 µs.

use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

/// Behaviour 6's default ceiling.
pub const DEFAULT_MAX_RECORDS: usize = 50_000;
/// Behaviour 5's default age.
pub const DEFAULT_MAX_AGE_DAYS: u32 = 90;
/// Behaviour 1: a domain seen by the same process within this window is
/// attributed to the IP it connected to.
pub const DOMAIN_WINDOW: Duration = Duration::from_secs(300);
/// Behaviour 8: at most one update per destination per second.
pub const UPDATE_THROTTLE: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Watch,
    Flagged,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Ok => "ok",
            Verdict::Watch => "watch",
            Verdict::Flagged => "flagged",
        }
    }
    pub fn parse(s: &str) -> Option<Verdict> {
        match s {
            "ok" => Some(Verdict::Ok),
            "watch" => Some(Verdict::Watch),
            "flagged" => Some(Verdict::Flagged),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub executable: String,
    pub hash: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Record {
    pub ip: String,
    pub first_seen: String,
    pub last_seen: String,
    /// Behaviour 1: per new CONNECTION, not per packet.
    pub times_seen: u64,
    pub bytes_out: u64,
    pub bytes_in: u64,
    pub country: Option<String>,
    pub city: Option<String>,
    pub asn: Option<u32>,
    pub as_org: Option<String>,
    pub domains: Vec<String>,
    pub programs: Vec<Program>,
    /// Behaviour 4: set by a person, overriding the computed verdict.
    pub human_verdict: Option<Verdict>,
    /// Behaviour 4: set when an ACT NOW alert re-opens a human verdict, so
    /// the record can SAY the override was overtaken rather than silently
    /// changing colour.
    pub reopened: Option<String>,
    pub history: Vec<Value>,
    /// Behaviour 2: a private-range aggregate rather than one host.
    pub aggregate: bool,
}

impl Record {
    fn new(ip: &str, now: &str) -> Self {
        Self {
            ip: ip.to_string(),
            first_seen: now.to_string(),
            last_seen: now.to_string(),
            times_seen: 0,
            bytes_out: 0,
            bytes_in: 0,
            country: None,
            city: None,
            asn: None,
            as_org: None,
            domains: Vec::new(),
            programs: Vec::new(),
            human_verdict: None,
            reopened: None,
            history: Vec::new(),
            aggregate: false,
        }
    }
}

/// Behaviour 2: private, loopback and link-local.
///
/// Checked against the stdlib's own classification where it exists, because
/// hand-rolled range tables are how a "private" check misses a range and
/// starts geolocating someone's LAN.
pub fn is_private(ip: &str) -> bool {
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(a)) => {
            a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified()
        }
        Ok(IpAddr::V6(a)) => {
            a.is_loopback()
                || a.is_unspecified()
                // fc00::/7 unique-local and fe80::/10 link-local. The stdlib's
                // helpers for these are still unstable, so the prefixes are
                // written out.
                || (a.segments()[0] & 0xfe00) == 0xfc00
                || (a.segments()[0] & 0xffc0) == 0xfe80
        }
        Err(_) => false,
    }
}

/// Behaviour 2: which aggregate a private address belongs to.
pub fn private_bucket(ip: &str) -> &'static str {
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(a)) if a.is_loopback() => "local network (loopback)",
        Ok(IpAddr::V6(a)) if a.is_loopback() => "local network (loopback)",
        Ok(IpAddr::V4(a)) if a.is_link_local() => "local network (link-local)",
        _ => "local network",
    }
}

/// What the caller knows about the alerts and IOC lists touching a
/// destination, which behaviour 3 computes the verdict from.
#[derive(Debug, Clone, Copy, Default)]
pub struct Signals {
    pub open_act_now: bool,
    pub ioc_hit: bool,
    pub open_watch: bool,
    /// Behaviour 3: first time this program has reached this country.
    pub first_country_for_program: bool,
}

/// Behaviour 3, as a function so it can be tested without a table.
pub fn computed_verdict(s: Signals) -> Verdict {
    if s.open_act_now || s.ioc_hit {
        Verdict::Flagged
    } else if s.open_watch || s.first_country_for_program {
        Verdict::Watch
    } else {
        Verdict::Ok
    }
}

pub struct Observation<'a> {
    pub ip: &'a str,
    pub now: &'a str,
    pub bytes_out: u64,
    pub bytes_in: u64,
    pub country: Option<&'a str>,
    pub city: Option<&'a str>,
    pub asn: Option<u32>,
    pub as_org: Option<&'a str>,
    pub program: Option<Program>,
    pub domain: Option<&'a str>,
    pub signals: Signals,
}

pub struct Table {
    recs: HashMap<String, Record>,
    computed: HashMap<String, Verdict>,
    /// Behaviour 8's throttle, per key.
    last_published: HashMap<String, Instant>,
    /// Behaviour 8: whether today's first sighting has been announced.
    seen_today: HashMap<String, String>,
    pub max_records: usize,
    pub max_age_days: u32,
    pub evictions: u64,
}

impl Default for Table {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_RECORDS, DEFAULT_MAX_AGE_DAYS)
    }
}

/// What an upsert decided, so the caller can publish and audit without
/// re-deriving it.
#[derive(Debug, Clone, PartialEq)]
pub struct Upserted {
    pub key: String,
    pub verdict: Verdict,
    /// Behaviour 8: first sighting today, so the Globe animates new and
    /// repeat connections differently.
    pub first_today: bool,
    /// Behaviour 4: a human verdict was overtaken by an ACT NOW alert.
    pub reopened: bool,
}

impl Table {
    pub fn new(max_records: usize, max_age_days: u32) -> Self {
        Self {
            recs: HashMap::new(),
            computed: HashMap::new(),
            last_published: HashMap::new(),
            seen_today: HashMap::new(),
            max_records,
            max_age_days,
            evictions: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.recs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.recs.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&Record> {
        self.recs.get(key)
    }

    /// The key a destination is stored under: its IP, or its private-range
    /// aggregate (behaviour 2), which is why a LAN never becomes map points.
    pub fn key_for(ip: &str) -> String {
        if is_private(ip) {
            private_bucket(ip).to_string()
        } else {
            ip.to_string()
        }
    }

    /// Add measured close totals without inventing a second connection sighting.
    pub fn add_bytes(&mut self,ip:&str,bytes_out:u64,bytes_in:u64)->bool{
        let Some(record)=self.recs.get_mut(&Self::key_for(ip))else{return false};
        record.bytes_out=record.bytes_out.saturating_add(bytes_out);record.bytes_in=record.bytes_in.saturating_add(bytes_in);true
    }

    /// Behaviour 1: one connection, one upsert.
    pub fn observe(&mut self, o: Observation<'_>) -> Upserted {
        let key = Self::key_for(o.ip);
        let aggregate = is_private(o.ip);
        let day = o.now.get(..10).unwrap_or(o.now).to_string();

        let r = self
            .recs
            .entry(key.clone())
            .or_insert_with(|| Record::new(&key, o.now));
        r.aggregate = aggregate;
        r.last_seen = o.now.to_string();
        r.times_seen += 1;
        r.bytes_out += o.bytes_out;
        r.bytes_in += o.bytes_in;
        // Behaviour 2: no lookup for a private range, so geo stays absent
        // rather than being filled with the gateway's country.
        if !aggregate {
            if let Some(c) = o.country {
                r.country = Some(c.to_string());
            }
            if let Some(c) = o.city {
                r.city = Some(c.to_string());
            }
            if let Some(a) = o.asn {
                r.asn = Some(a);
            }
            if let Some(a) = o.as_org {
                r.as_org = Some(a.to_string());
            }
        }
        if let Some(d) = o.domain {
            if !r.domains.iter().any(|x| x == d) {
                r.domains.push(d.to_string());
            }
        }
        if let Some(p) = o.program {
            if !r.programs.iter().any(|x| x.executable == p.executable) {
                r.programs.push(p);
            }
        }

        // Behaviour 4: an ACT NOW alert re-opens a human verdict. The override
        // is cleared AND the record says so — silently changing colour would
        // leave the person who set it wondering whether it took.
        let mut reopened = false;
        if o.signals.open_act_now && r.human_verdict.is_some() {
            r.human_verdict = None;
            r.reopened = Some(o.now.to_string());
            r.history.push(json!({
                "at": o.now, "actor": "system",
                "note": "an ACT NOW alert re-opened this destination",
            }));
            reopened = true;
        }

        let computed = computed_verdict(o.signals);
        self.computed.insert(key.clone(), computed);
        let verdict = self.recs[&key].human_verdict.unwrap_or(computed);

        let first_today = self.seen_today.get(&key).map(|d| d != &day).unwrap_or(true);
        self.seen_today.insert(key.clone(), day);

        self.evict_if_needed();
        Upserted { key, verdict, first_today, reopened }
    }

    /// The verdict a reader sees: the human's if set, else the computed one.
    pub fn verdict(&self, key: &str) -> Option<Verdict> {
        let r = self.recs.get(key)?;
        Some(r.human_verdict.unwrap_or(*self.computed.get(key).unwrap_or(&Verdict::Ok)))
    }

    /// Behaviours 4 and 9: a person sets a verdict; the change is recorded
    /// with the actor so it is auditable.
    pub fn set_verdict(&mut self, key: &str, v: Verdict, actor: &str, now: &str) -> Option<Value> {
        let old = self.verdict(key)?;
        let r = self.recs.get_mut(key)?;
        r.human_verdict = Some(v);
        r.reopened = None;
        r.history.push(json!({"at": now, "actor": actor,
                              "from": old.as_str(), "to": v.as_str()}));
        // Behaviour 9's event, returned rather than emitted: the pipeline owns
        // emission, and a module that reaches for the queue itself is a
        // module that can emit without the queue's shedding.
        Some(json!({
            "@timestamp": now,
            "event": {"kind": "event", "category": "network", "type": "info",
                      "action": "verdict_change", "outcome": "success",
                      "module": "pipeline.destinations"},
            "destination": {"ip": key},
            "symbiot": {"tags": ["destination_verdict_change"],
                        "actor": actor,
                        "verdict": {"from": old.as_str(), "to": v.as_str()}},
        }))
    }

    /// Behaviour 8: at most one update per destination per second.
    pub fn should_publish(&mut self, key: &str, now: Instant) -> bool {
        match self.last_published.get(key) {
            Some(t) if now.duration_since(*t) < UPDATE_THROTTLE => false,
            _ => {
                self.last_published.insert(key.to_string(), now);
                true
            }
        }
    }

    /// Behaviour 6: evict least-recently-seen `ok` records first. A `flagged`
    /// record or one with a human verdict is never evicted here — the table
    /// filling up must not quietly delete the findings it exists to keep.
    fn evict_if_needed(&mut self) {
        while self.recs.len() > self.max_records {
            let victim = self
                .recs
                .values()
                .filter(|r| {
                    r.human_verdict.is_none()
                        && self.computed.get(&r.ip).copied().unwrap_or(Verdict::Ok) == Verdict::Ok
                })
                .min_by(|a, b| a.last_seen.cmp(&b.last_seen))
                .map(|r| r.ip.clone());
            match victim {
                Some(k) => {
                    self.recs.remove(&k);
                    self.computed.remove(&k);
                    self.last_published.remove(&k);
                    self.seen_today.remove(&k);
                    self.evictions += 1;
                }
                // Nothing evictable: the table is over its ceiling and every
                // record is protected. Growing is the correct outcome, and
                // `over_capacity()` is how an operator finds out.
                None => break,
            }
        }
    }

    pub fn over_capacity(&self) -> bool {
        self.recs.len() > self.max_records
    }

    /// Behaviour 5's retention. `cutoff` is a date string compared
    /// lexicographically, which works because timestamps are RFC 3339.
    pub fn retain_since(&mut self, cutoff: &str) -> usize {
        let before = self.recs.len();
        self.recs.retain(|_, r| r.last_seen.as_str() >= cutoff);
        self.computed.retain(|k, _| self.recs.contains_key(k));
        before - self.recs.len()
    }

    /// Behaviour 7: `destinations.list`, newest first.
    pub fn list(
        &self,
        since: Option<&str>,
        verdict: Option<Verdict>,
        process: Option<&str>,
        country: Option<&str>,
        limit: usize,
    ) -> Vec<&Record> {
        let mut out: Vec<&Record> = self
            .recs
            .values()
            .filter(|r| since.map_or(true, |s| r.last_seen.as_str() >= s))
            .filter(|r| verdict.map_or(true, |v| self.verdict(&r.ip) == Some(v)))
            .filter(|r| {
                process.map_or(true, |p| r.programs.iter().any(|x| x.executable == p))
            })
            .filter(|r| country.map_or(true, |c| r.country.as_deref() == Some(c)))
            .collect();
        out.sort_by(|a, b| b.last_seen.cmp(&a.last_seen).then(a.ip.cmp(&b.ip)));
        out.truncate(limit.clamp(1, 1000));
        out
    }

    // ---------------------------------------------------------- persistence

    pub fn create_table(conn: &Connection) -> rusqlite::Result<()> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS destinations(
                 ip TEXT PRIMARY KEY, doc TEXT NOT NULL, last_seen TEXT NOT NULL)",
        )
    }

    /// Behaviour 5: survive restart. Written as whole rows, because the table
    /// is small and a per-field schema would have to migrate every time a
    /// field is added.
    pub fn save(&self, conn: &Connection) -> rusqlite::Result<usize> {
        Self::create_table(conn)?;
        let tx = conn.unchecked_transaction()?;
        {
            let mut st = tx.prepare_cached(
                "INSERT OR REPLACE INTO destinations(ip, doc, last_seen) VALUES(?1, ?2, ?3)",
            )?;
            for r in self.recs.values() {
                st.execute(rusqlite::params![
                    r.ip,
                    to_json(r, self.computed.get(&r.ip).copied()).to_string(),
                    r.last_seen
                ])?;
            }
        }
        tx.commit()?;
        Ok(self.recs.len())
    }

    pub fn load(conn: &Connection, max_records: usize, max_age_days: u32) -> rusqlite::Result<Self> {
        Self::create_table(conn)?;
        let mut t = Self::new(max_records, max_age_days);
        let mut st = conn.prepare("SELECT doc FROM destinations")?;
        let rows = st.query_map([], |r| r.get::<_, String>(0))?;
        for doc in rows.flatten() {
            if let Ok(v) = serde_json::from_str::<Value>(&doc) {
                if let Some((r, computed)) = from_json(&v) {
                    t.computed.insert(r.ip.clone(), computed);
                    t.recs.insert(r.ip.clone(), r);
                }
            }
        }
        Ok(t)
    }
}

/// Behaviour 7's wire shape for one record.
pub fn to_json(r: &Record, computed: Option<Verdict>) -> Value {
    let mut out=json!({
        "ip": r.ip,
        "aggregate": r.aggregate,
        "first_seen": r.first_seen,
        "last_seen": r.last_seen,
        "times_seen": r.times_seen,
        "bytes": {"out": r.bytes_out, "in": r.bytes_in},
        "geo": {"country": r.country, "city": r.city},
        "as": {"number": r.asn, "org": r.as_org},
        "domains": r.domains,
        "programs": r.programs.iter()
            .map(|p| json!({"executable": p.executable, "hash": p.hash}))
            .collect::<Vec<_>>(),
        "verdict": r.human_verdict.unwrap_or(computed.unwrap_or(Verdict::Ok)).as_str(),
        "verdict_source": if r.human_verdict.is_some() { "human" } else { "computed" },
        "reopened": r.reopened,
        "history": r.history,
    });
    crate::geo::enrich(&mut out);out
}

fn from_json(v: &Value) -> Option<(Record, Verdict)> {
    let ip = v["ip"].as_str()?.to_string();
    let mut r = Record::new(&ip, v["first_seen"].as_str().unwrap_or(""));
    r.first_seen = v["first_seen"].as_str().unwrap_or("").to_string();
    r.last_seen = v["last_seen"].as_str().unwrap_or("").to_string();
    r.times_seen = v["times_seen"].as_u64().unwrap_or(0);
    r.bytes_out = v["bytes"]["out"].as_u64().unwrap_or(0);
    r.bytes_in = v["bytes"]["in"].as_u64().unwrap_or(0);
    r.country = v["geo"]["country"].as_str().map(str::to_owned);
    r.city = v["geo"]["city"].as_str().map(str::to_owned);
    r.asn = v["as"]["number"].as_u64().map(|n| n as u32);
    r.as_org = v["as"]["org"].as_str().map(str::to_owned);
    r.aggregate = v["aggregate"].as_bool().unwrap_or(false);
    r.reopened = v["reopened"].as_str().map(str::to_owned);
    r.domains = v["domains"].as_array().map(|a| {
        a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()
    }).unwrap_or_default();
    r.programs = v["programs"].as_array().map(|a| {
        a.iter().map(|p| Program {
            executable: p["executable"].as_str().unwrap_or("").to_string(),
            hash: p["hash"].as_str().map(str::to_owned),
        }).collect()
    }).unwrap_or_default();
    r.history = v["history"].as_array().cloned().unwrap_or_default();
    let stored = Verdict::parse(v["verdict"].as_str().unwrap_or("ok")).unwrap_or(Verdict::Ok);
    // A human verdict must survive a restart, or behaviour 4's override is
    // lost the first time the Agent stops.
    if v["verdict_source"].as_str() == Some("human") {
        r.human_verdict = Some(stored);
    }
    Some((r, stored))
}
