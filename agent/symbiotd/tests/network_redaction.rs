use serde_json::json;
use symbiotd::{normalize::Normalizer,redact::{Rules,CustomRule}};
#[test]fn custom_rules_protect_cache_metadata_and_final_storage_without_double_counting(){
 let n=Normalizer::new("agent","1","host",0);n.set_rules(Rules::compile(&[CustomRule{name:"staff".into(),regex:"EMP-[0-9]{6}".into(),reason:"staff identifier".into()}]).unwrap());
 let raw=json!({"@timestamp":"now","event":{"kind":"event","category":"network","type":"connection","action":"start","module":"capture.network"},"process":{"pid":42,"executable":"/tmp/EMP-123456/program"},"destination":{"ip":"203.0.113.9"}});
 let mut early=raw.clone();n.redact_producer(&mut early);assert!(!early.to_string().contains("EMP-123456"));assert_eq!(early["symbiot"]["redactions"][0]["stage"],"producer_redaction");
 let stored=n.normalize(early,"now").unwrap();assert!(!stored.to_string().contains("EMP-123456"));assert_eq!(n.late_redactions().0,0,"already-masked metadata is not a second redaction");
 let final_only=n.normalize(raw,"now").unwrap();assert!(!final_only.to_string().contains("EMP-123456"));assert_eq!(n.late_redactions().0,1,"final safety net also applies configured rules");
}

#[test]
fn arrays_and_literal_object_keys_cannot_bypass_redaction_or_the_text_size_limit(){
 let n=Normalizer::new("agent","1","host",0);n.set_rules(Rules::compile(&[CustomRule{name:"staff".into(),regex:"EMP-[0-9]{6}".into(),reason:"staff identifier".into()}]).unwrap());
 let mut raw=json!({"@timestamp":"now","event":{"kind":"event","category":"process","type":"start","action":"exec","module":"capture.process"},"process":{"args":["deploy","EMP-123456","AKIAIOSFODNN7EXAMPLE"],"nested":[["EMP-654321"]]},"captured":{"literal.key":"EMP-111111","bracket[0]":"EMP-222222","slash~/key":"EMP-333333"}});
 n.redact_producer(&mut raw);let encoded=raw.to_string();
 for secret in ["EMP-123456","EMP-654321","EMP-111111","EMP-222222","EMP-333333","AKIAIOSFODNN7EXAMPLE"]{assert!(!encoded.contains(secret),"secret in arrays or literal object keys survived");}
 assert_eq!(raw["process"]["args"][0],"deploy");assert_eq!(raw["symbiot"]["redactions"].as_array().unwrap().len(),6);
 let mut only_final=raw.clone();only_final["process"]["args"]=json!(["EMP-444444"]);assert!(!n.normalize(only_final,"now").unwrap().to_string().contains("EMP-444444"));
 raw["process"]["args"]=json!(["x".repeat(80000),"keep"]);let bounded=n.normalize(raw,"now").unwrap();
 assert!(serde_json::to_vec(&bounded).unwrap().len()<=symbiotd::normalize::MAX_EVENT_BYTES);
 assert_eq!(bounded["process"]["args"][1],"keep");assert!(bounded["process"]["args"][0].as_str().unwrap().ends_with("…[truncated]"));
}
