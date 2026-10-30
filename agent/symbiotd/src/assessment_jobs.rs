//! Bounded durable process-inventory review jobs. Inventory evidence does not claim a security verdict.
use crate::store::ModuleStore;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAX_JOBS: usize = 16;
pub const MAX_ITEMS: usize = 5_000;
pub const MAX_RETAINED_ITEMS: usize = 10_000;
pub const BATCH_ITEMS: usize = 50;
pub const BATCH_BUDGET_MS: u64 = 25;
pub const MAX_ITEM_BYTES: usize = 2_048;
#[cfg(test)]
const NS: &str = "assessment.jobs";

fn job_key(id: &str) -> String { format!("job:{id}") }
fn source_key(id: &str) -> String { format!("source:{id}") }
fn batch_key(id: &str, cursor: usize) -> String { format!("batch:{id}:{cursor}") }
fn evict_job(store: &ModuleStore<'_>, id: &str, keys: &[String]) -> Result<(), String> {
    store.delete(&job_key(id)).map_err(|e| e.to_string())?;
    store.delete(&source_key(id)).map_err(|e| e.to_string())?;
    let prefix = format!("batch:{id}:");
    for key in keys.iter().filter(|key| key.starts_with(&prefix)) {
        store.delete(key).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn make_id(now: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("scan-{}-{}", now.replace([':', '-', '.'], ""), NEXT.fetch_add(1, Ordering::Relaxed))
}
fn bound_item(v: &Value) -> (Value, bool) {
    let mut bounded = v.clone();
    let mut truncated = false;
    if let Some(o) = bounded.as_object_mut() {
        for value in o.values_mut() {
            if let Some(text) = value.as_str() {
                if text.len() > MAX_ITEM_BYTES {
                    *value = json!(text.chars().take(MAX_ITEM_BYTES / 4).collect::<String>());
                    truncated = true;
                }
            }
        }
    }
    if truncated {
        if let Some(o) = bounded.as_object_mut() { o.insert("truncated".into(), json!(true)); }
    }
    if serde_json::to_vec(&bounded).map_or(true, |encoded| encoded.len() > MAX_ITEM_BYTES) {
        (json!({"pid":v["pid"].as_i64(),
            "name":v["name"].as_str().unwrap_or("").chars().take(128).collect::<String>(),
            "exe":v["exe"].as_str().unwrap_or("").chars().take(128).collect::<String>(),
            "start_ms":v["start_ms"].as_u64(),"truncated":true}), true)
    } else { (bounded, truncated) }
}

/// Admit one bounded snapshot. Its source is moved to a separate durable row
/// on first progress so later batches never rewrite the complete inventory.
pub fn start(store: &ModuleStore<'_>, now: &str, items: &[Value], complete: bool, observed_at: &str) -> Result<Value, String> {
    start_kind(store, now, items, complete, observed_at, "process_inventory", None, 0)
}

pub fn start_kind(store: &ModuleStore<'_>, now: &str, items: &[Value], complete: bool, observed_at: &str, kind: &str, source_reason: Option<&str>, skipped: usize) -> Result<Value, String> {
    if !matches!(kind, "process_inventory" | "package_inventory") { return Err("Unsupported inventory kind".into()); }
    let mut keys = store.keys().map_err(|e| e.to_string())?;
    let mut jobs: Vec<(String, Value)> = Vec::new();
    for key in keys.iter().filter(|k| k.starts_with("job:")) {
        if let Some(job) = store.get(key).map_err(|e| e.to_string())? {
            jobs.push((key.clone(), job));
        }
    }
    let active = jobs.iter().filter(|(_, j)| j["state"] == "queued" || j["state"] == "running").count();
    if active >= 2 { return Err("At most two scan jobs may run at once".into()); }
    if items.len() > MAX_ITEMS { return Err(format!("Inventory exceeds the {MAX_ITEMS}-item scan limit")); }
    while jobs.len() >= MAX_JOBS || jobs.iter().map(|(_,j)| j["total"].as_u64().unwrap_or(0) as usize).sum::<usize>().saturating_add(items.len()) > MAX_RETAINED_ITEMS {
        let Some((index, (key, job))) = jobs.iter().enumerate()
            .filter(|(_,(_,j))| j["state"] == "completed" || j["state"] == "failed")
            .min_by(|(_,(_,a)),(_,(_,b))| a["created_at"].as_str().cmp(&b["created_at"].as_str()))
            .map(|(i,(k,j))| (i,(k.clone(),j.clone()))) else {
                return Err("The retained scan-job or scan-item storage limit has been reached".into());
            };
        let id = job["id"].as_str().unwrap_or("").to_string();
        evict_job(store, &id, &keys)?;
        jobs.remove(index);
        keys.retain(|k| k != &key && k != &source_key(&id) && !k.starts_with(&format!("batch:{id}:")));
    }
    let bounded: Vec<(Value, bool)> = items.iter().map(bound_item).collect();
    let truncated_item_count = bounded.iter().filter(|(_, truncated)| *truncated).count();
    let items: Vec<Value> = bounded.into_iter().map(|(item, _)| item).collect();
    let id = make_id(now);
    let job = json!({
        "id": id, "kind": kind, "state": if items.is_empty() { "completed" } else { "queued" },
        "created_at": now, "updated_at": now, "observed_at": observed_at,
        "source_completeness": if complete { "complete" } else { "incomplete" },
        "result_completeness": if items.is_empty() { if complete && truncated_item_count == 0 { "complete" } else { "incomplete" } } else { "pending" },
        "truncated_item_count": truncated_item_count,
        "source_reason": source_reason, "skipped_source_items": skipped,
        "cursor": 0, "total": items.len(), "processed": 0, "evidence_count": 0,
        "limits": {"max_items": MAX_ITEMS, "max_retained_items": MAX_RETAINED_ITEMS, "batch_items": BATCH_ITEMS, "batch_budget_ms": BATCH_BUDGET_MS, "max_concurrent": 2},
        "items": items, "assessment": "inventory_only"
    });
    store.put(&job_key(&id), &job).map_err(|e| e.to_string())?;
    let mut response = job;
    response.as_object_mut().map(|o| { o.remove("items"); });
    Ok(response)
}

fn fail_incomplete_source(store: &ModuleStore<'_>, key: &str, mut job: Value, now: &str) -> Result<Value, String> {
    job.as_object_mut().map(|o| { o.remove("items"); });
    job["state"] = json!("failed");
    job["result_completeness"] = json!("incomplete");
    job["updated_at"] = json!(now);
    job["failure"] = json!({
        "code":"SOURCE_UNAVAILABLE",
        "message":"Saved inventory evidence is missing or incomplete. Start a new review."
    });
    store.put(key, &job).map_err(|e| e.to_string())?;
    Ok(job)
}

/// Advance one bounded batch. Repeating after a crash is idempotent: a batch
/// is keyed by its starting cursor, then the durable cursor is advanced.
pub fn advance(store: &ModuleStore<'_>, id: &str, now: &str) -> Result<Value, String> {
    let key = job_key(id);
    let Some(mut job) = store.get(&key).map_err(|e| e.to_string())? else { return Err(format!("No scan job {id}")); };
    if job["state"] == "completed" || job["state"] == "failed" { return Ok(job); }
    if job["state"] == "queued" { job["state"] = json!("running"); }
    let cursor = job["cursor"].as_u64().unwrap_or(0) as usize;
    let total = job["total"].as_u64().unwrap_or(0) as usize;
    let items = if let Some(items) = job["items"].as_array().cloned() {
        store.put(&source_key(id), &json!(items)).map_err(|e| e.to_string())?;
        Some(items)
    } else {
        store.get(&source_key(id)).map_err(|e| e.to_string())?
            .and_then(|v| v.as_array().cloned())
    };
    let Some(items) = items else {
        return fail_incomplete_source(store, &key, job, now);
    };
    if total > MAX_ITEMS || cursor > total || items.len() != total {
        return fail_incomplete_source(store, &key, job, now);
    }
    let candidate_end = (cursor + BATCH_ITEMS).min(total);
    let started = std::time::Instant::now();
    let mut end = cursor;
    for index in cursor..candidate_end {
        if end > cursor && started.elapsed() >= std::time::Duration::from_millis(BATCH_BUDGET_MS) { break; }
        end = index + 1;
    }
    if end > cursor {
        let indexes: Vec<usize> = (cursor..end).collect();
        store.put(&batch_key(id, cursor), &json!(indexes)).map_err(|e| e.to_string())?;
    }
    job.as_object_mut().map(|o| { o.remove("items"); });
    job["cursor"] = json!(end);
    job["processed"] = json!(end);
    job["evidence_count"] = json!(end);
    job["updated_at"] = json!(now);
    if end >= total {
        job["state"] = json!("completed");
        job["result_completeness"] = json!(if job["source_completeness"] == "complete"
            && job["truncated_item_count"].as_u64().unwrap_or(0) == 0 { "complete" } else { "incomplete" });
    }
    store.put(&key, &job).map_err(|e| e.to_string())?;
    let _ = items; // Source validation above ensures the batch can be reconstructed.
    Ok(job)
}

fn response_view(store: &ModuleStore<'_>, mut job: Value, preview: bool) -> Result<Value, String> {
    let cursor = job["cursor"].as_u64().unwrap_or(0) as usize;
    job.as_object_mut().map(|o| { o.remove("items"); });
    if preview && cursor > 0 {
        let start = cursor.saturating_sub(BATCH_ITEMS);
        let indexes = store.get(&batch_key(job["id"].as_str().unwrap_or(""), start))
            .map_err(|e| e.to_string())?.and_then(|v| v.as_array().cloned()).unwrap_or_default();
        let source = store.get(&source_key(job["id"].as_str().unwrap_or("")))
            .map_err(|e| e.to_string())?.and_then(|v| v.as_array().cloned()).unwrap_or_default();
        let preview_items: Vec<Value> = indexes.iter().rev().take(20).filter_map(|i| {
            let n = i.as_u64()? as usize;
            source.get(n).map(|item| json!({"index":n,"observed":item,"result":"observed"}))
        }).collect::<Vec<_>>().into_iter().rev().collect();
        job["evidence_preview"] = json!(preview_items);
    }
    Ok(job)
}
pub fn get(store: &ModuleStore<'_>, id: &str) -> Result<Option<Value>, String> {
    let Some(mut job) = store.get(&job_key(id)).map_err(|e| e.to_string())? else { return Ok(None); };
    if job["state"] == "queued" || job["state"] == "running" {
        job = advance(store, id, &crate::normalize::now_rfc3339())?;
    }
    Ok(Some(response_view(store, job, true)?))
}
pub fn list(store: &ModuleStore<'_>) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for key in store.keys().map_err(|e| e.to_string())?.into_iter().filter(|k| k.starts_with("job:")) {
        if let Some(v) = store.get(&key).map_err(|e| e.to_string())? { out.push(response_view(store, v, false)?); }
    }
    out.sort_by(|a,b| b["created_at"].as_str().cmp(&a["created_at"].as_str()));
    Ok(out)
}

/// Return a complete durable inventory source for read-only evaluators.
/// A missing source after completion is an error, never an empty inventory.
fn completed_metadata(store: &ModuleStore<'_>, id: &str, kind: &str) -> Result<(Value, usize), String> {
    let job = store.get(&job_key(id)).map_err(|e| e.to_string())?
        .ok_or("Inventory job not found")?;
    if job["kind"] != kind || job["state"] != "completed"
        || job["source_completeness"] != "complete"
        || job["result_completeness"] != "complete" {
        return Err("Inventory evidence is not complete".into());
    }
    let total = job["total"].as_u64().ok_or("Inventory item count is missing")? as usize;
    if total == 0 || total > MAX_ITEMS || job["processed"].as_u64() != Some(total as u64) {
        return Err("Inventory item count is incomplete".into());
    }
    Ok((job, total))
}

/// Check a completed source without cloning every retained record for status reads.
pub fn completed_source_intact(store: &ModuleStore<'_>, id: &str, kind: &str) -> Result<(), String> {
    let (_, total) = completed_metadata(store, id, kind)?;
    let source = store.get(&source_key(id)).map_err(|e| e.to_string())?
        .ok_or("Saved inventory evidence is missing")?;
    if source.as_array().map(Vec::len) != Some(total) {
        return Err("Saved inventory evidence is incomplete".into());
    }
    Ok(())
}

pub fn completed_source(store: &ModuleStore<'_>, id: &str, kind: &str) -> Result<(Value, Vec<Value>), String> {
    let (job, total) = completed_metadata(store, id, kind)?;
    let source = store.get(&source_key(id)).map_err(|e| e.to_string())?
        .ok_or("Saved inventory evidence is missing")?;
    let items = source.as_array().ok_or("Saved inventory evidence is incomplete")?;
    if items.len() != total { return Err("Saved inventory evidence is incomplete".into()); }
    Ok((job, items.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_job_resumes_within_bounds() {
        let dir = std::env::temp_dir().join(format!("symbiot-assessment-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = dir.join("agent.db");
        let key = "a".repeat(64);
        let store = crate::store::EventStore::open(&db, &key).unwrap();
        let items: Vec<_> = (0..121).map(|n| json!({"pid": n})).collect();
        let job = start(&store.module(NS), "2026-01-01T00:00:00Z", &items, true, "observed").unwrap();
        let first = advance(&store.module(NS), job["id"].as_str().unwrap(), "t1").unwrap();
        assert_eq!(first["processed"], 50);
        drop(store);
        let store = crate::store::EventStore::open(&db, &key).unwrap();
        let resumed = store.module(NS).get(&job_key(job["id"].as_str().unwrap())).unwrap().unwrap();
        assert_eq!(resumed["cursor"], 50);
        let second = advance(&store.module(NS), job["id"].as_str().unwrap(), "t2").unwrap();
        assert_eq!(second["processed"], 100);
        let third = advance(&store.module(NS), job["id"].as_str().unwrap(), "t3").unwrap();
        assert_eq!(third["state"], "completed");
        assert_eq!(third["evidence_count"], 121);
        assert_eq!(third["assessment"], "inventory_only");
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn refuses_oversized_input_and_concurrency() {
        let dir = std::env::temp_dir().join(format!("symbiot-assessment-limit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"a".repeat(64)).unwrap();
        assert!(start(&store.module(NS), "t", &vec![json!({}); MAX_ITEMS + 1], true, "t").is_err());
        assert!(start(&store.module(NS), "t1", &[json!({"pid":1})], true, "t").is_ok());
        assert!(start(&store.module(NS), "t2", &[json!({"pid":2})], true, "t").is_ok());
        assert!(start(&store.module(NS), "t3", &[json!({"pid":3})], true, "t").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn truncated_program_record_keeps_completed_review_incomplete() {
        let dir = std::env::temp_dir().join(format!("symbiot-assessment-truncated-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"d".repeat(64)).unwrap();
        let item = json!({"pid":42,"name":"x".repeat(MAX_ITEM_BYTES * 2),
            "nested":{"payload":"y".repeat(MAX_ITEM_BYTES * 3)}});
        let admitted = start(&store.module(NS), "2026-10-20T10:00:00Z", &[item], true, "observed").unwrap();
        assert_eq!(admitted["source_completeness"], "complete");
        assert_eq!(admitted["truncated_item_count"], 1);
        let id = admitted["id"].as_str().unwrap();
        let finished = get(&store.module(NS), id).unwrap().unwrap();
        assert_eq!(finished["state"], "completed");
        assert_eq!(finished["result_completeness"], "incomplete");
        let retained = &finished["evidence_preview"][0]["observed"];
        assert_eq!(retained["truncated"], true);
        assert!(serde_json::to_vec(retained).unwrap().len() <= MAX_ITEM_BYTES);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn completed_jobs_are_pruned_to_retention_limit() {
        let dir = std::env::temp_dir().join(format!("symbiot-assessment-retain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"a".repeat(64)).unwrap();
        for n in 0..(MAX_JOBS + 2) {
            start(&store.module(NS), &format!("t{n}"), &[], true, "t").unwrap();
        }
        assert_eq!(list(&store.module(NS)).unwrap().len(), MAX_JOBS);
        let _ = std::fs::remove_dir_all(dir);
    }

}


#[cfg(test)]
mod batch_crash_boundary_tests {
    use super::*;

    #[test]
    fn missing_source_after_restart_persists_failed_incomplete_job() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-assessment-source-loss-{}", std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = dir.join("agent.db");
        let key = "c".repeat(64);
        let items: Vec<_> = (0..121).map(|pid| json!({"pid":pid})).collect();
        let job_id;
        {
            let store = crate::store::EventStore::open(&db, &key).unwrap();
            let module = store.module(NS);
            let job = start(&module, "2026-10-20T10:00:00Z", &items, true, "observed").unwrap();
            job_id = job["id"].as_str().unwrap().to_owned();
            let first = advance(&module, &job_id, "2026-10-20T10:00:01Z").unwrap();
            assert_eq!(first["processed"], BATCH_ITEMS);
            start(&module, "2026-10-20T10:00:02Z", &[json!({"pid":999})], true, "observed").unwrap();
            module.delete(&source_key(&job_id)).unwrap();
        }
        {
            let store = crate::store::EventStore::open(&db, &key).unwrap();
            let module = store.module(NS);
            let failed = get(&module, &job_id).unwrap().unwrap();
            assert_eq!(failed["state"], "failed");
            assert_eq!(failed["result_completeness"], "incomplete");
            assert_eq!(failed["failure"]["code"], "SOURCE_UNAVAILABLE");
            assert_eq!(failed["processed"], BATCH_ITEMS);
            assert_eq!(failed["evidence_count"], BATCH_ITEMS);
            assert_eq!(get(&module, &job_id).unwrap().unwrap()["processed"], BATCH_ITEMS);
            assert_eq!(module.get(&job_key(&job_id)).unwrap().unwrap()["state"], "failed");
            // A failed review releases its active slot for a fresh human review.
            assert!(start(&module, "2026-10-20T10:00:03Z", &[json!({"pid":1000})], true, "observed").is_ok());
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn restart_after_batch_data_before_cursor_commits_exactly_one_batch() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-assessment-batch-crash-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = dir.join("agent.db");
        let key = "b".repeat(64);
        let items: Vec<_> = (0..121).map(|n| json!({"pid":n,"name":format!("p{n}")})).collect();
        let job_id;
        {
            let store = crate::store::EventStore::open(&db, &key).unwrap();
            let module = store.module(NS);
            let job = start(&module, "2026-10-20T10:00:00Z", &items, true, "observed").unwrap();
            job_id = job["id"].as_str().unwrap().to_owned();
            // Match the durable writes before advance() publishes its cursor.
            // A crash here leaves the original queued job and these partial
            // rows committed; replay must overwrite them idempotently.
            module.put(&source_key(&job_id), &json!(items)).unwrap();
            module.put(&batch_key(&job_id, 0), &json!((0..BATCH_ITEMS).collect::<Vec<_>>())).unwrap();
        }
        {
            let store = crate::store::EventStore::open(&db, &key).unwrap();
            let module = store.module(NS);
            let recovered = advance(&module, &job_id, "2026-10-20T10:01:00Z").unwrap();
            assert_eq!(recovered["cursor"], BATCH_ITEMS);
            assert_eq!(recovered["processed"], BATCH_ITEMS);
            let preview = response_view(&module, recovered, true).unwrap();
            assert_eq!(preview["evidence_preview"].as_array().unwrap().len(), 20);
            assert_eq!(preview["evidence_preview"][0]["index"], 30);
            assert_eq!(preview["evidence_preview"][19]["index"], 49);
            let intermediate = advance(&module, &job_id, "2026-10-20T10:02:00Z").unwrap();
            assert_eq!(intermediate["processed"], 100);
            let final_job = advance(&module, &job_id, "2026-10-20T10:03:00Z").unwrap();
            assert_eq!(final_job["state"], "completed");
            assert_eq!(final_job["evidence_count"], items.len());
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
