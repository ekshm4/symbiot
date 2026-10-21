//! The documented crash claim needs SIGKILL, not dropping a healthy connection.
use serde_json::json;
use std::{fs,process::{Command,Stdio},time::{Duration,Instant}};
use symbiotd::store::{EventStore,load_or_create_key};
#[test]#[ignore="child writer used only by the parent crash acceptance test"]
fn crash_writer(){
 let dir=std::path::PathBuf::from(std::env::var("SYMBIOT_CRASH_FIXTURE").expect("parent fixture required"));
 let key=load_or_create_key(&dir.join("storage.key")).unwrap();let store=EventStore::open(&dir.join("events.db"),&key).unwrap();
 let mut seq=0u64;
 loop{let mut events=Vec::new();for _ in 0..64{seq+=1;events.push(json!({"@timestamp":"2026-10-19T12:00:00Z","event":{"id":format!("crash-{seq}"),"sequence":seq,"category":"process","type":"start","module":"test"},"process":{"pid":42,"name":"controlled-test","command_line":"x".repeat(4096)}}));}store.insert_batch(&events).unwrap();if seq==64{fs::write(dir.join("writing"),b"committed").unwrap();}}
}
#[test]
fn sigkill_during_continuous_writes_preserves_committed_records_and_integrity(){
 let dir=std::env::temp_dir().join(format!("symbiot-gpt-crash-{}",std::process::id()));let _=fs::remove_dir_all(&dir);fs::create_dir_all(&dir).unwrap();
 let mut child=Command::new(std::env::current_exe().unwrap()).args(["--exact","crash_writer","--ignored"]).env("SYMBIOT_CRASH_FIXTURE",&dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
 let started=Instant::now();while !dir.join("writing").exists(){if let Some(status)=child.try_wait().unwrap(){panic!("crash writer exited before writing: {status}")}if started.elapsed()>Duration::from_secs(60){let _=child.kill();let _=child.wait();panic!("crash writer startup timed out")}std::thread::sleep(Duration::from_millis(10));}
 std::thread::sleep(Duration::from_millis(30));child.kill().expect("SIGKILL actual writer");let status=child.wait().unwrap();use std::os::unix::process::ExitStatusExt;assert_eq!(status.signal(),Some(9));
 let key=load_or_create_key(&dir.join("storage.key")).unwrap();let store=EventStore::open(&dir.join("events.db"),&key).expect("opens after SIGKILL");assert!(store.integrity_ok().unwrap());assert!(store.count().unwrap()>=64,"committed batch survives");drop(store);fs::remove_dir_all(dir).unwrap();
}
