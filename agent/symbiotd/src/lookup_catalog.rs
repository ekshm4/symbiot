//! Bounded, encrypted named lookup-list generations shared by live rules and replay.
use crate::enrich::LookupService;
use crate::store::ModuleStore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::net::IpAddr;

const MAX_LISTS: usize = 64;
const MAX_VALUES_PER_LIST: usize = 2_048;
const MAX_TOTAL_VALUES: usize = 8_192;
const MAX_CATALOG_BYTES: usize = 256 * 1024;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub revision: u64,
    pub lists: BTreeMap<String, Entry>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub kind: String,
    pub values: Vec<String>,
}

fn valid_kind(kind: &str) -> bool { matches!(kind, "ip" | "cidr" | "domain" | "hash" | "string") }

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 80
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn normalize(kind: &str, value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        return Err("Lookup value is empty, too long, or contains control characters".into());
    }
    match kind {
        "ip" => value.parse::<IpAddr>().map(|ip| ip.to_string())
            .map_err(|_| "Lookup IP is invalid".into()),
        "cidr" => {
            let (address, bits) = value.split_once('/').ok_or("Lookup CIDR needs a prefix")?;
            let ip = address.parse::<IpAddr>().map_err(|_| "Lookup CIDR address is invalid")?;
            let prefix = bits.parse::<u8>().map_err(|_| "Lookup CIDR prefix is invalid")?;
            if prefix > if ip.is_ipv4() { 32 } else { 128 } {
                return Err("Lookup CIDR prefix is outside its address width".into());
            }
            Ok(format!("{ip}/{prefix}"))
        }
        "domain" => {
            let domain = value.trim_start_matches('.').trim_end_matches('.').to_ascii_lowercase();
            if domain.is_empty() || domain.len() > 253
                || !domain.split('.').all(|label| !label.is_empty() && label.len() <= 63
                    && !label.starts_with('-') && !label.ends_with('-')
                    && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')) {
                return Err("Lookup domain is invalid".into());
            }
            Ok(domain)
        }
        "hash" => {
            if !matches!(value.len(), 40 | 64) || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("Lookup hash must be a SHA-1 or SHA-256 hexadecimal value".into());
            }
            Ok(value.to_ascii_lowercase())
        }
        "string" => Ok(value.to_owned()),
        _ => Err("Lookup kind must be ip, cidr, domain, hash, or string".into()),
    }
}

impl Catalog {
    pub fn load(store: &ModuleStore<'_>) -> Result<Self, String> {
        let Some(value) = store.get("catalog").map_err(|error| error.to_string())? else {
            return Ok(Self::default());
        };
        let catalog: Self = serde_json::from_value(value).map_err(|_| "Saved lookup catalog is invalid")?;
        catalog.validate()?;
        Ok(catalog)
    }

    fn validate(&self) -> Result<(), String> {
        if self.lists.len() > MAX_LISTS {
            return Err("Lookup list count exceeds the limit".into());
        }
        let mut total = 0usize;
        for (name, entry) in &self.lists {
            if !valid_name(name) || !valid_kind(&entry.kind) || entry.values.len() > MAX_VALUES_PER_LIST {
                return Err("Saved lookup list name or size is invalid".into());
            }
            total += entry.values.len();
            if total > MAX_TOTAL_VALUES {
                return Err("Lookup value count exceeds the limit".into());
            }
            for value in &entry.values {
                if normalize(&entry.kind, value)? != *value {
                    return Err("Saved lookup value is not normalized".into());
                }
            }
        }
        if serde_json::to_vec(self).map_err(|error| error.to_string())?.len() > MAX_CATALOG_BYTES {
            return Err("Lookup catalog exceeds the byte limit".into());
        }
        Ok(())
    }

    pub fn updated(&self, name: &str, kind: &str, values: &[String], append: bool) -> Result<Self, String> {
        if !valid_name(name) {
            return Err("Lookup list name must use 1–80 letters, digits, dots, dashes, or underscores".into());
        }
        if !valid_kind(kind) { return Err("Lookup kind must be ip, cidr, domain, hash, or string".into()); }
        if values.len() > MAX_VALUES_PER_LIST {
            return Err("Lookup update exceeds the per-list value limit".into());
        }
        if append && self.lists.get(name).is_some_and(|entry| entry.kind != kind) {
            return Err("Cannot append a different lookup kind to an existing list".into());
        }
        let mut next = self.clone();
        let mut normalized = if append {
            next.lists.get(name).map(|entry| entry.values.clone()).unwrap_or_default()
        } else { Vec::new() };
        for value in values {
            normalized.push(normalize(kind, value)?);
        }
        normalized.sort();
        normalized.dedup();
        if normalized.len() > MAX_VALUES_PER_LIST {
            return Err("Lookup list exceeds the value limit".into());
        }
        next.lists.insert(name.to_owned(), Entry { kind: kind.to_owned(), values: normalized });
        next.revision = self.revision.checked_add(1).ok_or("Lookup revision exhausted")?;
        next.validate()?;
        Ok(next)
    }

    pub fn save(&self, store: &ModuleStore<'_>) -> Result<(), String> {
        self.validate()?;
        store.put("catalog", &serde_json::to_value(self).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())
    }

    pub fn service(&self) -> LookupService {
        let mut service = LookupService::default();
        for (name, entry) in &self.lists {
            service.update(name, &entry.kind, entry.values.clone(), false);
        }
        service
    }

    pub fn digest(&self) -> String {
        let bytes = serde_json::to_vec(self).unwrap_or_default();
        format!("sha256:{:x}", Sha256::digest(bytes))
    }

    pub fn summary(&self) -> Value {
        json!({"revision":self.revision,"digest":self.digest(),"lists":self.lists.iter().map(|(name,entry)|
            json!({"name":name,"kind":entry.kind,"count":entry.values.len()})).collect::<Vec<_>>()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::EventStore;

    #[test]
    fn saved_generation_preserves_typed_matching_and_refuses_invalid_updates() {
        let base = Catalog::default();
        let first = base.updated("bad_domains", "domain", &[".Evil.example".into()], false).unwrap();
        let next = first.updated("corp", "cidr", &["10.8.0.0/24".into()], false).unwrap();
        let next = next.updated("known_ips", "ip", &["203.0.113.9".into()], false).unwrap();
        let next = next.updated("hashes", "hash", &["A".repeat(64)], false).unwrap();
        let service = next.service();
        assert!(service.contains("bad_domains", "a.evil.example"));
        assert!(!service.contains("bad_domains", "not-evil.example"));
        assert!(service.contains("corp", "10.8.0.17"));
        assert!(!service.contains("corp", "10.9.0.17"));
        assert!(service.contains("known_ips", "203.0.113.9"));
        assert!(service.contains("hashes", &"A".repeat(64)));
        assert!(next.updated("known_ips", "other", &[], false).is_err());
        assert!(next.updated("known_ips", "domain", &["a.example".into()], true).is_err());
        assert!(next.updated("bad name", "string", &["value".into()], false).is_err());
        assert!(next.updated("huge", "string", &["x".repeat(257)], false).is_err());

        let dir = std::env::temp_dir().join(format!("symbiot-lookups-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let key = "e".repeat(64);
        {
            let store = EventStore::open(&dir.join("agent.db"), &key).unwrap();
            next.save(&store.module("lookups")).unwrap();
        }
        {
            let store = EventStore::open(&dir.join("agent.db"), &key).unwrap();
            let restored = Catalog::load(&store.module("lookups")).unwrap();
            assert_eq!(restored.digest(), next.digest());
            assert_eq!(restored.revision, 4);
            assert!(restored.service().contains("corp", "10.8.0.17"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
