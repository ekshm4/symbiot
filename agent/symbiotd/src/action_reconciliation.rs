use serde_json::{json,Value};
use crate::store::ModuleStore;
pub const MAX_RECORDS:usize=100;
pub fn begin(store: &ModuleStore<'_>, plan: &str, step: Option<&str>, now: &str) -> Result<(), String> {
    if plan.is_empty() || plan.len() > 128 || step.is_some_and(|s| s.is_empty() || s.len() > 128) {
        return Err("Action identity is missing or exceeds its limit".into());
    }
    // An uncertain step blocks the whole plan, not only a retry of that exact
    // step. Otherwise a different step ID could proceed after a partial effect.
    let prefix = format!("action:{plan}:");
    for candidate in store.keys().map_err(|e| e.to_string())? {
        if !candidate.starts_with(&prefix) { continue; }
        if let Some(existing) = store.get(&candidate).map_err(|e| e.to_string())? {
            if existing["state"] == "unknown" {
                return Err(format!(
                    "This action has an unresolved outcome ({}). Inspect action reconciliation and audit evidence before taking any further action.",
                    existing["updated_at"].as_str().unwrap_or("unknown time")
                ));
            }
        }
    }
    prune(store)?;
    let key = format!("action:{plan}:{}", step.unwrap_or("next"));
    let rec = json!({"plan_id":plan,"step_id":step,"state":"unknown","started_at":now,
        "updated_at":now,"guidance":"Outcome may be unknown after a restart; do not repeat until inspected."});
    store.put(&key, &rec).map_err(|e| format!("Could not persist action intent; no action was run: {e}"))?;
    Ok(())
}
pub fn finish(store:&ModuleStore<'_>,plan:&str,step:Option<&str>,now:&str,result:&Result<Value,crate::writeapi::WriteError>)->Result<(),String>{let key=format!("action:{plan}:{}",step.unwrap_or("next"));let mut rec=store.get(&key).map_err(|e|e.to_string())?.unwrap_or(json!({"plan_id":plan,"step_id":step,"started_at":now}));rec["updated_at"]=json!(now);match result{Ok(v)=>{rec["state"]=json!("observed");rec["outcome"]=compact(v);},Err(e)=>{rec["state"]=json!(if matches!(e.code,"INTERNAL"|"TRANSPORT"|"TIMEOUT"|"SERVICE_ERROR"|"OUTCOME_UNKNOWN"){"unknown"}else{"failed"});rec["error_code"]=json!(e.code);rec["message"]=json!(e.message);}}store.put(&key,&rec).map_err(|e|e.to_string())?;Ok(())}
fn compact(v:&Value)->Value{let mut out=json!({});if let Some(plan)=v.get("plan"){out["plan_state"]=plan["state"].clone();let steps=plan["steps"].as_array().map(|a|a.iter().map(|s|json!({"id":s["id"],"state":s["state"],"tool":s["tool"]})).collect::<Vec<_>>()).unwrap_or_default();out["steps"]=json!(steps);}if let Some(ran)=v.get("ran"){let rows=ran.as_array().map(|a|a.iter().map(|s|json!({"step":s["step"],"tool":s["tool"],"ok":s["ok"],"applied":s["applied"]})).collect::<Vec<_>>()).unwrap_or_default();out["ran"]=json!(rows);}out}
pub fn list(store:&ModuleStore<'_>)->Result<Vec<Value>,String>{let mut rows=Vec::new();for key in store.keys().map_err(|e|e.to_string())?{if key.starts_with("action:"){if let Some(v)=store.get(&key).map_err(|e|e.to_string())?{rows.push(v);}}}rows.sort_by(|a,b|a["started_at"].as_str().cmp(&b["started_at"].as_str()));Ok(rows)}
fn prune(store:&ModuleStore<'_>)->Result<(),String>{let mut keys=store.keys().map_err(|e|e.to_string())?.into_iter().filter(|k|k.starts_with("action:")).collect::<Vec<_>>();keys.sort();while keys.len()>=MAX_RECORDS{let mut remove=None;for key in &keys{let row=store.get(key).map_err(|e|e.to_string())?;if row.as_ref().is_some_and(|v|v["state"]!="unknown"){remove=Some(key.clone());break;}}if let Some(key)=remove{store.delete(&key).map_err(|e|e.to_string())?;keys.retain(|k|k!=&key);}else{return Err("Action reconciliation is full of unresolved outcomes; inspect them before confirming another action.".into());}}Ok(())}

#[cfg(test)] mod tests { use super::*; #[test] fn intent_survives_restart_and_unknown_is_never_restarted(){let dir=std::env::temp_dir().join(format!("symbiot-gpt-action-journal-{}",std::process::id()));let _=std::fs::remove_dir_all(&dir);std::fs::create_dir_all(&dir).unwrap();let db=dir.join("agent.db");{let store=crate::store::EventStore::open(&db,&"d".repeat(64)).unwrap();let ns=store.module("action.reconciliation");begin(&ns,"p-1",Some("s-1"),"2026-01-01T00:00:00Z").unwrap();} {let store=crate::store::EventStore::open(&db,&"d".repeat(64)).unwrap();let ns=store.module("action.reconciliation");let rows=list(&ns).unwrap();assert_eq!(rows[0]["state"],"unknown");assert!(begin(&ns,"p-1",Some("s-1"),"2026-01-01T00:01:00Z").is_err());}let _=std::fs::remove_dir_all(dir); } }


#[cfg(test)]
mod effect_crash_boundary_tests {
    use super::*;

    #[test]
    fn effect_persisted_before_result_stays_unknown_and_is_never_replayed() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-gpt-action-effect-crash-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("agent.db");
        let key = "e".repeat(64);
        {
            let store = crate::store::EventStore::open(&db, &key).unwrap();
            let journal = store.module("action.reconciliation");
            begin(&journal, "p-effect", Some("s-effect"), "2026-10-20T10:00:00Z")
                .unwrap();
            // This durable marker stands for an effect that committed outside
            // the outcome journal. Dropping here models a process crash before
            // finish() can record the observed result.
            store.module("test.effect").put("applied", &json!({"count":1})).unwrap();
        }
        {
            let store = crate::store::EventStore::open(&db, &key).unwrap();
            let effect = store.module("test.effect").get("applied").unwrap().unwrap();
            assert_eq!(effect["count"], 1, "the simulated effect committed once");
            let journal = store.module("action.reconciliation");
            let record = list(&journal).unwrap().pop().unwrap();
            assert_eq!(record["state"], "unknown");
            assert!(begin(&journal, "p-effect", Some("s-effect"), "2026-10-20T10:01:00Z").is_err());
            assert_eq!(store.module("test.effect").get("applied").unwrap().unwrap()["count"], 1,
                "a retry admission must not repeat the effect");
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod outcome_classification_tests {
    use super::*;

    #[test]
    fn unknown_step_blocks_every_other_step_of_the_same_plan() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-action-plan-wide-unknown-{}", std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"f".repeat(64)).unwrap();
        let journal = store.module("action.reconciliation");
        begin(&journal, "one-plan", Some("s1"), "t0").unwrap();
        assert!(begin(&journal, "one-plan", Some("s2"), "t1").is_err());
        assert!(begin(&journal, "one-plan", None, "t1").is_err());
        assert!(begin(&journal, "another-plan", Some("s1"), "t1").is_ok());
        finish(&journal, "one-plan", Some("s1"), "t2", &Ok(json!({}))).unwrap();
        assert!(begin(&journal, "one-plan", Some("s2"), "t3").is_ok());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn service_failure_remains_unknown_but_denial_is_known_failed() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-action-outcome-classification-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"e".repeat(64)).unwrap();
        let journal = store.module("action.reconciliation");
        begin(&journal, "service-plan", None, "t0").unwrap();
        finish(&journal, "service-plan", None, "t1", &Err(crate::writeapi::WriteError {
            message: "The service stopped after admission".into(),
            code: "SERVICE_ERROR",
            step: None,
        })).unwrap();
        let uncertain = list(&journal).unwrap().into_iter()
            .find(|row| row["plan_id"] == "service-plan").unwrap();
        assert_eq!(uncertain["state"], "unknown");
        assert!(begin(&journal, "service-plan", None, "t2").is_err());

        begin(&journal, "denied-plan", None, "t0").unwrap();
        finish(&journal, "denied-plan", None, "t1", &Err(crate::writeapi::WriteError {
            message: "Profile denied the step".into(),
            code: "DENIED_BY_PROFILE",
            step: None,
        })).unwrap();
        let denied = list(&journal).unwrap().into_iter()
            .find(|row| row["plan_id"] == "denied-plan").unwrap();
        assert_eq!(denied["state"], "failed");
        let _ = std::fs::remove_dir_all(dir);
    }
}
