//! Enrichment and lookups — `03-agent/03-event-pipeline/enrichment`.
//!
//! Adds geo, ASN and first-seen tags to an event, and holds the named lists
//! `rules`' `in_list` operator checks.
//!
//! ponytail: no MaxMind reader crate. The DB files are absent on this machine
//! and behaviour 1 already requires working without them, so the lookup is
//! behind a trait with a "no database" implementation that reports
//! `unavailable`. A real reader drops in behind the same trait when there is
//! a file to read.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

use crate::destinations::is_private;

/// Behaviour 2's label for anything on the local network.
pub const LOCAL_LABEL: &str = "local network";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Geo {
    pub country: Option<String>,
    pub city: Option<String>,
    pub asn: Option<u32>,
    pub as_org: Option<String>,
}

/// Behaviour 1: `geo: available | unavailable`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GeoStatus {
    Available,
    Unavailable,
}

/// A local geo database. Local because P1 is local-first: a lookup that leaves
/// the machine would tell someone else every address this machine talks to.
pub trait GeoSource {
    fn lookup(&self, ip: &str) -> Option<Geo>;
    fn status(&self) -> GeoStatus;
}

/// No database present. Behaviour 1: fields stay ABSENT and the status says
/// unavailable — an empty string or a "ZZ" country would be read as data.
pub struct NoGeo;

impl GeoSource for NoGeo {
    fn lookup(&self, _ip: &str) -> Option<Geo> {
        None
    }
    fn status(&self) -> GeoStatus {
        GeoStatus::Unavailable
    }
}

/// An in-memory source, for tests and for the fixtures.
#[derive(Default)]
pub struct MapGeo(pub HashMap<String, Geo>);

impl GeoSource for MapGeo {
    fn lookup(&self, ip: &str) -> Option<Geo> {
        self.0.get(ip).cloned()
    }
    fn status(&self) -> GeoStatus {
        GeoStatus::Available
    }
}

/// Behaviour 4: named lists, O(1) average, domains by suffix.
#[derive(Default)]
pub struct LookupService {
    exact: HashMap<String, HashSet<String>>,
    /// Domain lists are kept separately because a suffix match is not a set
    /// lookup, and mixing them would make every `in_list` pay for it.
    domains: HashMap<String, Vec<String>>,
    cidrs: HashMap<String, Vec<String>>,
    hashes: HashSet<String>,
}

impl LookupService {
    /// Behaviour 7: replace or append ATOMICALLY. A list half-replaced is a
    /// list that matches neither the old nor the new contents, and nothing
    /// would say which.
    pub fn update(&mut self, name: &str, kind: &str, values: Vec<String>, append: bool) {
        if kind == "hash" { self.hashes.insert(name.to_string()); } else { self.hashes.remove(name); }
        match kind {
            "domain" => {
                let e = self.domains.entry(name.to_string()).or_default();
                let mut next = if append { e.clone() } else { Vec::new() };
                next.extend(values.into_iter().map(|v| v.trim_start_matches('.').to_lowercase()));
                next.sort();
                next.dedup();
                *e = next;
            }
            "cidr" => {
                let e = self.cidrs.entry(name.to_string()).or_default();
                let mut next = if append { e.clone() } else { Vec::new() };
                next.extend(values);
                next.sort();
                next.dedup();
                *e = next;
            }
            _ => {
                let e = self.exact.entry(name.to_string()).or_default();
                if !append {
                    e.clear();
                }
                e.extend(values);
            }
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.exact.contains_key(name) || self.domains.contains_key(name) || self.cidrs.contains_key(name)
    }

    pub fn len(&self, name: &str) -> usize {
        self.exact.get(name).map(|s| s.len()).unwrap_or(0)
            + self.domains.get(name).map(|v| v.len()).unwrap_or(0)
            + self.cidrs.get(name).map(|v| v.len()).unwrap_or(0)
    }

    pub fn names(&self) -> Vec<&str> {
        let mut n: Vec<&str> = self
            .exact
            .keys()
            .chain(self.domains.keys())
            .chain(self.cidrs.keys())
            .map(String::as_str)
            .collect();
        n.sort();
        n.dedup();
        n
    }

    /// Behaviour 4. A list that does not exist is NOT a match — a rule naming
    /// a list nobody defined must not quietly match everything.
    pub fn contains(&self, name: &str, value: &str) -> bool {
        if self.exact.get(name).is_some_and(|s| s.contains(value) ||
            (self.hashes.contains(name) && s.contains(&value.to_ascii_lowercase()))) {
            return true;
        }
        if let Some(sufs) = self.domains.get(name) {
            let v = value.trim_end_matches('.').to_lowercase();
            // Suffix match on LABEL boundaries: "evil.com" must match
            // "a.evil.com" and must NOT match "notevil.com".
            if sufs
                .iter()
                .any(|s| v == *s || v.ends_with(&format!(".{s}")))
            {
                return true;
            }
        }
        if let Some(nets) = self.cidrs.get(name) {
            return nets.iter().any(|n| crate::rules::cidr_match(value, n));
        }
        false
    }

    /// The shape `rules::matches` wants.
    pub fn as_map(&self) -> HashMap<String, Vec<String>> {
        let mut m: HashMap<String, Vec<String>> = HashMap::new();
        for (k, v) in &self.exact {
            m.entry(k.clone()).or_default().extend(v.iter().cloned());
        }
        m
    }
}

impl crate::rules::ListLookup for LookupService {
    fn has(&self, name: &str) -> bool { LookupService::has(self, name) }
    fn contains(&self, name: &str, value: &str) -> bool { LookupService::contains(self, name, value) }
}

/// Behaviour 5's first-seen sets, with the decay the spec asks for.
///
/// ponytail: a `HashMap` per kind, not a bloom filter. The spec names bloom
/// filters for size, but the real bound is the number of distinct processes,
/// destinations, domains and countries on one machine — tens of thousands,
/// which fits. A bloom filter would also make `first_seen` occasionally LIE
/// in the false-positive direction, which is the wrong way round: tagging a
/// genuinely new thing as already-seen hides it, and hiding the new thing is
/// the one job this has.
///
/// It IS persistent, through `ModuleStore` — which matters more than the
/// representation. An in-memory set makes every process on the machine
/// "first seen" again after a restart, so the tag that is supposed to mean
/// "this is new" would instead mean "symbiotd restarted".
#[derive(Default)]
pub struct FirstSeen {
    seen: HashMap<String, String>,
    dirty: bool,
}

impl FirstSeen {
    /// Returns true the FIRST time this key is offered, and records the day.
    pub fn note(&mut self, kind: &str, key: &str, day: &str) -> bool {
        let k = format!("{kind}\u{1}{key}");
        match self.seen.insert(k, day.to_string()) {
            None => {
                self.dirty = true;
                true
            }
            Some(prev) => {
                // The day moved, so the decay window moved with it.
                self.dirty |= prev != day;
                false
            }
        }
    }

    pub fn len(&self) -> usize {
        self.seen.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }

    /// Behaviour 5's 90-day decay: a key not seen since the cutoff is
    /// forgotten, so a thing that returns after three months is new again —
    /// which is what a user would say too.
    pub fn decay(&mut self, cutoff_day: &str) -> usize {
        let before = self.seen.len();
        self.seen.retain(|_, day| day.as_str() >= cutoff_day);
        self.dirty = before != self.seen.len();
        before - self.seen.len()
    }

    /// Behaviour 5: persist, so a restart does not make every process on the
    /// machine new again.
    ///
    /// One row per kind rather than one per key: a machine with 40k distinct
    /// keys would otherwise do 40k upserts on every save, and the whole set
    /// is read and written together anyway.
    pub fn save(&mut self, store: &crate::store::ModuleStore<'_>) -> Result<(), crate::store::StoreError> {
        let mut by_kind: std::collections::BTreeMap<&str, Vec<Value>> =
            std::collections::BTreeMap::new();
        for (k, day) in &self.seen {
            let Some((kind, key)) = k.split_once('\u{1}') else { continue };
            by_kind.entry(kind).or_default().push(json!([key, day]));
        }
        // Every kind is written, including the ones that are now EMPTY: a
        // kind left behind on disk would come back on the next load and
        // resurrect keys the decay just dropped.
        for kind in ["process", "dest_for_process", "domain", "country"] {
            let rows = by_kind.remove(kind).unwrap_or_default();
            store.put(&format!("first_seen.{kind}"), &Value::Array(rows))?;
        }
        for (kind, rows) in by_kind {
            store.put(&format!("first_seen.{kind}"), &Value::Array(rows))?;
        }
        self.dirty = false;
        Ok(())
    }

    pub fn load(store: &crate::store::ModuleStore<'_>) -> Result<Self, crate::store::StoreError> {
        let mut me = Self::default();
        for key in store.keys()? {
            let Some(kind) = key.strip_prefix("first_seen.") else { continue };
            let Some(v) = store.get(&key)? else { continue };
            for row in v.as_array().into_iter().flatten() {
                let (Some(k), Some(day)) = (row[0].as_str(), row[1].as_str()) else {
                    continue;
                };
                me.seen.insert(format!("{kind}\u{1}{k}"), day.to_string());
            }
        }
        me.dirty = false;
        Ok(me)
    }

    /// Whether anything has changed since the last save, so a timer can skip
    /// the write on a quiet machine.
    pub fn dirty(&self) -> bool {
        self.dirty
    }
}

/// Enrich one event in place. Returns the geo status for `system.status`.
pub fn enrich(
    event: &mut Value,
    geo: &dyn GeoSource,
    first: &mut FirstSeen,
    day: &str,
) -> GeoStatus {
    let ip = event["destination"]["ip"].as_str().map(str::to_owned);
    let status = geo.status();

    if let Some(ip) = ip.as_deref() {
        if is_private(ip) {
            // Behaviour 2: labelled, and NO lookup. Sending a LAN address to
            // a geo database is both pointless and the one case where the
            // answer would be actively wrong.
            event["destination"]["geo"] = json!({"city_name": LOCAL_LABEL});
        } else if let Some(g) = geo.lookup(ip) {
            let mut geo_obj = json!({});
            if let Some(c) = g.country {
                geo_obj["country_iso_code"] = json!(c);
            }
            if let Some(c) = g.city {
                geo_obj["city_name"] = json!(c);
            }
            if !geo_obj.as_object().is_some_and(|o| o.is_empty()) {
                event["destination"]["geo"] = geo_obj;
            }
            if g.asn.is_some() || g.as_org.is_some() {
                event["destination"]["as"] =
                    json!({"number": g.asn, "organization": {"name": g.as_org}});
            }
        }
        // Behaviour 1: a missing database leaves the fields ABSENT rather than
        // writing a placeholder a reader would treat as a real location.
    }

    // Behaviour 5's tags.
    let mut tags: Vec<String> = Vec::new();
    let exe = event["process"]["executable"].as_str().map(str::to_owned);
    if let Some(exe) = exe.as_deref() {
        if first.note("process", exe, day) {
            tags.push("first_seen:process".into());
        }
        if let Some(ip) = ip.as_deref() {
            if first.note("dest_for_process", &format!("{exe}\u{2}{ip}"), day) {
                tags.push("first_seen:destination_for_process".into());
            }
        }
    }
    if let Some(d) = event["dns"]["question"]["name"].as_str().map(str::to_owned) {
        if first.note("domain", &d, day) {
            tags.push("first_seen:domain".into());
        }
    }
    if let Some(c) = event["destination"]["geo"]["country_iso_code"]
        .as_str()
        .map(str::to_owned)
    {
        if first.note("country", &c, day) {
            tags.push("first_seen:country".into());
        }
    }
    if !tags.is_empty() {
        let existing = event["symbiot"]["tags"].as_array().cloned().unwrap_or_default();
        let mut all: Vec<Value> = existing;
        for t in tags {
            all.push(Value::String(t));
        }
        event["symbiot"]["tags"] = Value::Array(all);
    }
    status
}

/// Behaviour 3's home location for the Globe.
#[derive(Debug, Clone, PartialEq)]
pub enum Home {
    /// The user named a city. No lookup, nothing leaves the machine.
    Chosen(String),
    /// Derived from the machine's public IP, allowed by `allow_feed_updates`.
    Derived(Geo),
    /// Nothing set and no permission to look: the Globe asks the user to pick.
    AskUser,
}

/// `allow_feed_updates` is the ONLY thing that lets this resolve the public IP.
/// Without it a home location would be a silent outbound request on a product
/// whose first promise is that nothing leaves the machine.
pub fn home_location(
    chosen_city: Option<&str>,
    allow_feed_updates: bool,
    public_ip: Option<&str>,
    geo: &dyn GeoSource,
) -> Home {
    if let Some(c) = chosen_city.filter(|c| !c.trim().is_empty()) {
        return Home::Chosen(c.to_string());
    }
    if allow_feed_updates {
        if let Some(g) = public_ip.and_then(|ip| geo.lookup(ip)) {
            return Home::Derived(g);
        }
    }
    Home::AskUser
}

/// Behaviour 7's audit record for `lookups.update`.
pub fn lookups_update_audit(
    name: &str,
    kind: &str,
    count: usize,
    append: bool,
    actor: &str,
    now: &str,
) -> Value {
    json!({
        "at": now,
        "actor": actor,
        "action": "lookups.update",
        "list": name,
        "kind": kind,
        "values": count,
        "mode": if append { "append" } else { "replace" },
    })
}
