use crate::store::ModuleStore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    ffi::CString,
    fs,
    os::unix::{ffi::OsStrExt, io::RawFd},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, UNIX_EPOCH},
};
pub const MAX_ROOTS: usize = 8;
pub const MAX_FILES: usize = 2000;
pub const MAX_DEPTH: usize = 12;
pub const MAX_SCAN: Duration = Duration::from_millis(500);
const KEY: &str = "active";
const WATCH_KEY: &str = "watcher";
const MAX_WATCH_DIRS: usize = 4096;
const MAX_WATCH_ENTRIES: usize = 20_000;
const MAX_WATCH_SCAN: Duration = Duration::from_millis(500);
fn walk(
    path: &Path,
    depth: usize,
    deadline: Instant,
    max_files: usize,
    out: &mut BTreeMap<String, Value>,
    complete: &mut bool,
) {
    if out.len() >= max_files || Instant::now() >= deadline {
        *complete = false;
        return;
    }
    let entries = match fs::read_dir(path) {
        Ok(v) => v,
        Err(_) => {
            *complete = false;
            return;
        }
    };
    for entry in entries {
        if out.len() >= max_files || Instant::now() >= deadline {
            *complete = false;
            break;
        }
        let Ok(entry) = entry else {
            *complete = false;
            continue;
        };
        let p = entry.path();
        let Ok(ty) = fs::symlink_metadata(&p).map(|m| m.file_type()) else {
            *complete = false;
            continue;
        };
        if ty.is_symlink() {
            continue;
        }
        if ty.is_dir() {
            if depth < MAX_DEPTH {
                walk(&p, depth + 1, deadline, max_files, out, complete)
            } else {
                *complete = false;
            }
            continue;
        }
        if !ty.is_file() {
            continue;
        }
        let Ok(meta) = fs::metadata(&p) else {
            *complete = false;
            continue;
        };
        let modified = meta
            .modified()
            .ok()
            .and_then(|v| v.duration_since(UNIX_EPOCH).ok())
            .map(|v| v.as_nanos().to_string())
            .unwrap_or_default();
        out.insert(
            p.to_string_lossy().to_string(),
            json!({"size":meta.len(),"modified_ns":modified}),
        );
    }
}
pub fn reconcile(
    store: &ModuleStore<'_>,
    roots: &[String],
    gap_detected: bool,
    now: &str,
) -> Result<Value, String> {
    reconcile_with_limits(store, roots, gap_detected, now, MAX_FILES, MAX_SCAN)
}
fn reconcile_with_limits(
    store: &ModuleStore<'_>,
    roots: &[String],
    gap_detected: bool,
    now: &str,
    max_files: usize,
    max_scan: Duration,
) -> Result<Value, String> {
    if roots.is_empty() || roots.len() > MAX_ROOTS {
        return Err(format!("Choose between 1 and {MAX_ROOTS} folders."));
    }
    let mut canonical = Vec::<PathBuf>::new();
    for root in roots {
        let p = PathBuf::from(root);
        if !p.is_absolute() {
            return Err("Each folder must be an absolute path.".into());
        }
        let md = fs::symlink_metadata(&p)
            .map_err(|_| format!("Folder is unavailable: {}", p.display()))?;
        if md.file_type().is_symlink() || !md.is_dir() {
            return Err("Each selected root must be a real folder, not a symlink or file.".into());
        }
        canonical.push(
            p.canonicalize()
                .map_err(|_| "Could not resolve a selected folder")?,
        );
    }
    canonical.sort();
    canonical.dedup();
    let mut current = BTreeMap::new();
    let mut complete = true;
    let deadline = Instant::now() + max_scan;
    for root in &canonical {
        walk(root, 0, deadline, max_files, &mut current, &mut complete);
    }
    let mut prior = store.get(KEY).map_err(|e| e.to_string())?;
    let old = prior
        .as_ref()
        .and_then(|v| v["entries"].as_object())
        .cloned()
        .unwrap_or_default();
    let mut added = 0;
    let mut changed = 0;
    let mut removed = 0;
    for (path, meta) in &current {
        match old.get(path) {
            None => added += 1,
            Some(prev) if prev != meta => changed += 1,
            _ => {}
        }
    }
    for path in old.keys() {
        if !current.contains_key(path) {
            removed += 1;
        }
    }
    let digest = serde_json::to_vec(&current).map_err(|e| e.to_string())?;
    let generation = format!("sha256:{:x}", Sha256::digest(digest));
    let prior_uncertain = prior.as_ref().is_some_and(|v| v["uncertain"] == true);
    let first = prior.is_none();
    let gap_unresolved = first && gap_detected;
    let uncertain = !complete || gap_unresolved;
    let reconciled_gap = !first && (gap_detected || prior_uncertain);
    if complete {
        store.put(KEY,&json!({"generation":generation,"observed_at":now,"roots":canonical.iter().map(|p|p.display().to_string()).collect::<Vec<_>>(),"root_count":canonical.len(),"entries":current,"counts":{"observed":current.len(),"added":added,"changed":changed,"removed":removed},"uncertain":gap_unresolved})).map_err(|e|e.to_string())?;
    } else if let Some(ref mut old) = prior {
        old["uncertain"] = json!(true);
        old["last_attempt_at"] = json!(now);
        store.put(KEY, &old).map_err(|e| e.to_string())?;
    }
    Ok(
        json!({"generation":if complete{generation}else{prior.as_ref().and_then(|v|v["generation"].as_str()).unwrap_or("").to_string()},"observed_at":now,"status":if uncertain{"incomplete"}else if reconciled_gap{"reconciled_after_gap"}else{"complete"},"uncertain":uncertain,"gap_detected":gap_detected,"gap_reconciled":reconciled_gap&&complete,"initial_baseline":first,"source_completeness":if complete{"complete"}else{"incomplete"},"counts":{"observed":current.len(),"added":added,"changed":changed,"removed":removed},"limits":{"max_roots":MAX_ROOTS,"max_files":MAX_FILES,"max_depth":MAX_DEPTH,"max_scan_ms":MAX_SCAN.as_millis()},"continuous_watching":store.get(WATCH_KEY).ok().flatten().is_some_and(|v|v["continuous_watching"]==true),"paths_returned":false}),
    )
}
fn collect_watch_dirs(roots: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    let mut stack = roots
        .iter()
        .cloned()
        .map(|root| (root, 0usize))
        .collect::<Vec<_>>();
    let deadline = Instant::now() + MAX_WATCH_SCAN;
    let mut entries_seen = 0usize;
    while let Some((path, depth)) = stack.pop() {
        if Instant::now() >= deadline || entries_seen >= MAX_WATCH_ENTRIES {
            return Err("File watcher directory discovery exceeded its time or entry limit".into());
        }
        if dirs.len() >= MAX_WATCH_DIRS {
            return Err(format!(
                "File watcher reached its {MAX_WATCH_DIRS} directory limit"
            ));
        }
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| format!("Cannot watch {}: {e}", path.display()))?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        if !metadata.is_dir() {
            continue;
        }
        dirs.push(path.clone());
        let entries = fs::read_dir(&path)
            .map_err(|e| format!("Cannot enumerate {} for file watching: {e}", path.display()))?;
        for entry in entries {
            entries_seen += 1;
            if Instant::now() >= deadline || entries_seen > MAX_WATCH_ENTRIES {
                return Err(
                    "File watcher directory discovery exceeded its time or entry limit".into(),
                );
            }
            let entry = entry.map_err(|e| {
                format!("Cannot enumerate {} for file watching: {e}", path.display())
            })?;
            let child = entry.path();
            let metadata = fs::symlink_metadata(&child).map_err(|e| {
                format!("Cannot inspect {} for file watching: {e}", child.display())
            })?;
            if metadata.is_dir() && !metadata.file_type().is_symlink() {
                if depth >= MAX_DEPTH {
                    return Err(format!(
                        "File watcher reached the maximum depth of {MAX_DEPTH}"
                    ));
                }
                stack.push((child, depth + 1));
            }
        }
    }
    Ok(dirs)
}
fn add_watch_dirs(fd: RawFd, dirs: &[PathBuf]) -> Result<(), String> {
    let mask = libc::IN_ATTRIB
        | libc::IN_CLOSE_WRITE
        | libc::IN_CREATE
        | libc::IN_DELETE
        | libc::IN_DELETE_SELF
        | libc::IN_MODIFY
        | libc::IN_MOVED_FROM
        | libc::IN_MOVED_TO
        | libc::IN_MOVE_SELF;
    for path in dirs {
        let c = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| "File watcher path contains a NUL byte")?;
        if unsafe { libc::inotify_add_watch(fd, c.as_ptr(), mask) } < 0 {
            return Err(format!(
                "Cannot watch {}: {}",
                path.display(),
                std::io::Error::last_os_error()
            ));
        }
    }
    Ok(())
}
fn current_baseline(
    store: &Arc<Mutex<crate::store::EventStore>>,
) -> Result<Option<(String, Vec<PathBuf>)>, String> {
    let guard = store.lock().map_err(|_| "Agent storage lock is poisoned")?;
    let module = guard.module("file.baseline");
    let Some(value) = module.get(KEY).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let generation = value["generation"].as_str().unwrap_or("").to_owned();
    let roots: Vec<PathBuf> = value["roots"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default();
    if roots.is_empty() {
        return Err("Stored file baseline has no roots".into());
    }
    Ok(Some((generation, roots)))
}
fn set_watcher_state(
    store: &Arc<Mutex<crate::store::EventStore>>,
    watching: bool,
    error: Option<&str>,
) {
    if let Ok(guard) = store.lock() {
        let module = guard.module("file.baseline");
        let state = json!({"continuous_watching":watching,"error":error});
        if module.get(WATCH_KEY).ok().flatten().as_ref() != Some(&state) {
            let _ = module.put(WATCH_KEY, &state);
        }
        if let Some(message) = error {
            if let Ok(Some(mut value)) = module.get(KEY) {
                value["uncertain"] = json!(true);
                value["watcher_error"] = json!(message);
                let _ = module.put(KEY, &value);
            }
        }
    }
}
fn watcher_rescan(
    store: &Arc<Mutex<crate::store::EventStore>>,
    gap: bool,
) -> Result<Value, String> {
    let guard = store.lock().map_err(|_| "Agent storage lock is poisoned")?;
    let module = guard.module("file.baseline");
    let roots = module
        .get(KEY)
        .map_err(|e| e.to_string())?
        .and_then(|v| v["roots"].as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect::<Vec<_>>();
    if roots.is_empty() {
        return Err("No active file baseline to reconcile".into());
    }
    reconcile(&module, &roots, gap, &crate::normalize::now_rfc3339())
}
fn audit_watcher_gap(
    write: &Arc<Mutex<crate::writeapi::WriteState>>,
    store: &Arc<Mutex<crate::store::EventStore>>,
    report: &Value,
) {
    let now = report["observed_at"].as_str().unwrap_or("").to_owned();
    let Ok(mut state) = write.lock() else {
        eprintln!("symbiotd: cannot lock audit state for file watcher gap");
        return;
    };
    let record = state.audit.append("file.baseline.gap_reconcile", report["generation"].as_str().unwrap_or(""), "system:file-watcher", &now, json!({"status":report["status"],"uncertain":report["uncertain"],"counts":report["counts"],"source":"inotify"}));
    let Ok(store) = store.lock() else {
        eprintln!("symbiotd: cannot lock storage to persist file watcher audit");
        return;
    };
    if let Err(error) = store.insert_audit(record["id"].as_str().unwrap_or(""), &now, &record) {
        eprintln!("symbiotd: could not persist file watcher gap audit: {error}");
    }
}
fn drain_inotify(fd: RawFd) -> Result<bool, String> {
    let mut changed = false;
    let mut overflow = false;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let n = unsafe { libc::read(fd, buffer.as_mut_ptr().cast(), buffer.len()) };
        if n == 0 {
            break;
        }
        if n < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::WouldBlock {
                break;
            }
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(format!("File watcher read failed: {error}"));
        }
        let mut offset = 0usize;
        let n = n as usize;
        while offset + std::mem::size_of::<libc::inotify_event>() <= n {
            let event = unsafe {
                std::ptr::read_unaligned(buffer.as_ptr().add(offset).cast::<libc::inotify_event>())
            };
            let total = std::mem::size_of::<libc::inotify_event>() + event.len as usize;
            if offset + total > n {
                return Err("File watcher returned a malformed event frame".into());
            }
            changed = true;
            overflow |= event.mask & libc::IN_Q_OVERFLOW != 0;
            offset += total;
        }
    }
    Ok(overflow && changed)
}
pub fn run_watcher(
    store: Arc<Mutex<crate::store::EventStore>>,
    write: Arc<Mutex<crate::writeapi::WriteState>>,
    stopping: Arc<AtomicBool>,
) {
    set_watcher_state(&store, false, None);
    let startup_generation = current_baseline(&store)
        .ok()
        .flatten()
        .map(|(generation, _)| generation);
    let mut startup_check_pending = true;
    let mut watched_roots: Vec<PathBuf> = Vec::new();
    while !stopping.load(Ordering::Relaxed) {
        let baseline = match current_baseline(&store) {
            Ok(Some(value)) => value,
            Ok(None) => {
                watched_roots.clear();
                set_watcher_state(&store, false, None);
                thread::sleep(Duration::from_millis(500));
                continue;
            }
            Err(error) => {
                set_watcher_state(&store, false, Some(&error));
                thread::sleep(Duration::from_secs(1));
                continue;
            }
        };
        let (generation, roots) = baseline;
        if watched_roots != roots {
            let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
            if fd < 0 {
                let error = format!(
                    "Cannot start file watcher: {}",
                    std::io::Error::last_os_error()
                );
                set_watcher_state(&store, false, Some(&error));
                thread::sleep(Duration::from_secs(2));
                continue;
            }
            let registered = collect_watch_dirs(&roots)
                .and_then(|dirs| add_watch_dirs(fd, &dirs).map(|_| dirs.len()));
            let count = match registered {
                Ok(count) => count,
                Err(error) => {
                    unsafe {
                        libc::close(fd);
                    }
                    set_watcher_state(&store, false, Some(&error));
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };
            let startup_gap =
                startup_check_pending && startup_generation.as_deref() == Some(&generation);
            startup_check_pending = false;
            watched_roots = roots.clone();
            set_watcher_state(&store, true, None);
            let mut failure: Option<String> = None;
            if startup_gap {
                match watcher_rescan(&store, true) {
                    Ok(report) => audit_watcher_gap(&write, &store, &report),
                    Err(error) => failure = Some(error),
                }
            }
            eprintln!(
                "symbiotd: watching {count} directories for file baseline generation {generation}"
            );
            while failure.is_none() && !stopping.load(Ordering::Relaxed) {
                let current = current_baseline(&store).ok().flatten();
                if current.as_ref().map(|x| &x.1) != Some(&roots) {
                    break;
                }
                let mut pfd = libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                };
                let rc = unsafe { libc::poll(&mut pfd, 1, 500) };
                if rc < 0 {
                    let error = std::io::Error::last_os_error();
                    if error.kind() == std::io::ErrorKind::Interrupted {
                        continue;
                    }
                    failure = Some(format!("File watcher poll failed: {error}"));
                    break;
                }
                if rc == 0 {
                    continue;
                }
                if pfd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
                    failure =
                        Some("File watcher received an invalid inotify descriptor state".into());
                    break;
                }
                match drain_inotify(fd) {
                    Ok(overflow) if pfd.revents & libc::POLLIN != 0 => {
                        match watcher_rescan(&store, overflow) {
                            Ok(report) if overflow => audit_watcher_gap(&write, &store, &report),
                            Ok(_) => {}
                            Err(error) => {
                                failure = Some(error);
                                break;
                            }
                        }
                        match collect_watch_dirs(&roots)
                            .and_then(|dirs| add_watch_dirs(fd, &dirs).map(|_| ()))
                        {
                            Ok(()) => set_watcher_state(&store, true, None),
                            Err(error) => {
                                if let Ok(report) = watcher_rescan(&store, true) {
                                    audit_watcher_gap(&write, &store, &report);
                                }
                                failure = Some(error);
                                break;
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(error) => {
                        if let Ok(report) = watcher_rescan(&store, true) {
                            audit_watcher_gap(&write, &store, &report);
                        }
                        failure = Some(error);
                        break;
                    }
                }
            }
            unsafe {
                libc::close(fd);
            }
            set_watcher_state(&store, false, failure.as_deref());
            if failure.is_some() {
                watched_roots.clear();
            }
            if !stopping.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(50));
            }
        } else {
            thread::sleep(Duration::from_millis(500));
        }
    }
    set_watcher_state(&store, false, None);
}

pub fn stop_watching(store: &ModuleStore<'_>) -> Result<Value, String> {
    let previous = store.get(KEY).map_err(|e| e.to_string())?;
    store.delete(KEY).map_err(|e| e.to_string())?;
    store.delete(WATCH_KEY).map_err(|e| e.to_string())?;
    Ok(json!({"stopped":true,"generation":previous.as_ref().and_then(|v|v["generation"].as_str())}))
}
pub fn status(store: &ModuleStore<'_>) -> Result<Value, String> {
    match store.get(KEY).map_err(|e| e.to_string())? {
        Some(v) => Ok(
            json!({"available":true,"generation":v["generation"],"observed_at":v["observed_at"],"root_count":v["roots"].as_array().map_or(0,Vec::len),"uncertain":v["uncertain"],"continuous_watching":store.get(WATCH_KEY).ok().flatten().is_some_and(|v|v["continuous_watching"]==true),"counts":v["counts"],"watcher_error":store.get(WATCH_KEY).ok().flatten().and_then(|v|v["error"].as_str().map(str::to_owned))}),
        ),
        None => Ok(
            json!({"available":false,"uncertain":true,"continuous_watching":false,"root_count":0,"counts":{"observed":0,"added":0,"changed":0,"removed":0},"watcher_error":store.get(WATCH_KEY).ok().flatten().and_then(|v|v["error"].as_str().map(str::to_owned))}),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(tag: &str) -> (PathBuf, crate::store::EventStore) {
        let d = std::env::temp_dir().join(format!(
            "symbiot-file-recovery-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let st = crate::store::EventStore::open(&d.join("agent.db"), &"e".repeat(64)).unwrap();
        (d, st)
    }
    #[test]
    fn inotify_watcher_tracks_new_files_and_surfaces_live_state() {
        let (d, st) = setup("watcher");
        let root = d.join("watched");
        fs::create_dir_all(&root).unwrap();
        reconcile(
            &st.module("file.baseline"),
            &[root.display().to_string()],
            false,
            "initial",
        )
        .unwrap();
        let store = Arc::new(Mutex::new(st));
        let stopping = Arc::new(AtomicBool::new(false));
        let write = Arc::new(Mutex::new(crate::writeapi::WriteState::default()));
        let handle = {
            let store = store.clone();
            let write = write.clone();
            let stop = stopping.clone();
            thread::spawn(move || run_watcher(store, write, stop))
        };
        let began = Instant::now();
        let active = loop {
            let state = status(&store.lock().unwrap().module("file.baseline")).unwrap();
            if state["continuous_watching"] == true {
                break true;
            }
            if began.elapsed() > Duration::from_secs(3) {
                break false;
            }
            thread::sleep(Duration::from_millis(20));
        };
        assert!(active, "watcher did not become active");
        let before =
            status(&store.lock().unwrap().module("file.baseline")).unwrap()["generation"].clone();
        fs::write(root.join("new.txt"), "metadata only").unwrap();
        let began = Instant::now();
        let changed = loop {
            let now = status(&store.lock().unwrap().module("file.baseline")).unwrap();
            if now["generation"] != before && now["continuous_watching"] == true {
                break true;
            }
            if began.elapsed() > Duration::from_secs(3) {
                break false;
            }
            thread::sleep(Duration::from_millis(20));
        };
        stopping.store(true, Ordering::Relaxed);
        handle.join().unwrap();
        assert!(
            changed,
            "file change did not advance the baseline while retaining its watcher"
        );
        assert!(
            store.lock().unwrap().audit_count().unwrap() >= 1,
            "startup gap reconciliation should be audited"
        );
        drop(store);
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn bounded_reconciliation_reports_diff_and_gap_without_claiming_watching() {
        let (d, st) = setup("diff");
        let root = d.join("root");
        fs::create_dir_all(&root).unwrap();
        let a = root.join("a.txt");
        let b = root.join("b.txt");
        fs::write(&a, "a").unwrap();
        fs::write(&b, "b").unwrap();
        let ns = st.module("file.baseline");
        let first = reconcile(&ns, &[root.display().to_string()], false, "t1").unwrap();
        assert_eq!(first["initial_baseline"], true);
        fs::write(&a, "changed").unwrap();
        fs::remove_file(&b).unwrap();
        fs::write(root.join("c.txt"), "c").unwrap();
        let next = reconcile(&ns, &[root.display().to_string()], true, "t2").unwrap();
        assert_eq!(next["status"], "reconciled_after_gap");
        assert_eq!(next["counts"]["added"], 1);
        assert_eq!(next["counts"]["changed"], 1);
        assert_eq!(next["counts"]["removed"], 1);
        assert_eq!(next["gap_reconciled"], true);
        assert_eq!(next["continuous_watching"], false);
        assert_eq!(next["paths_returned"], false);
        let status = status(&ns).unwrap();
        assert_eq!(status["uncertain"], false);
        drop(st);
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn truncated_reconcile_keeps_generation_and_marks_it_uncertain() {
        let (d, st) = setup("truncated");
        let root = d.join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a"), "a").unwrap();
        let first = reconcile_with_limits(
            &st.module("file.baseline"),
            &[root.display().to_string()],
            false,
            "t1",
            10,
            Duration::from_secs(1),
        )
        .unwrap();
        let prior = first["generation"].clone();
        fs::write(root.join("b"), "b").unwrap();
        let result = reconcile_with_limits(
            &st.module("file.baseline"),
            &[root.display().to_string()],
            true,
            "t2",
            1,
            Duration::from_secs(1),
        )
        .unwrap();
        assert_eq!(result["status"], "incomplete");
        assert_eq!(result["uncertain"], true);
        assert_eq!(result["gap_reconciled"], false);
        assert_eq!(result["generation"], prior);
        assert_eq!(
            status(&st.module("file.baseline")).unwrap()["uncertain"],
            true
        );
        drop(st);
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn a_gap_without_a_prior_baseline_stays_uncertain_until_a_followup_scan() {
        let (d, st) = setup("first-gap");
        let root = d.join("root");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a"), "a").unwrap();
        let roots = [root.display().to_string()];
        let first = reconcile(&st.module("file.baseline"), &roots, true, "t1").unwrap();
        assert_eq!(first["uncertain"], true);
        assert_eq!(first["gap_reconciled"], false);
        let second = reconcile(&st.module("file.baseline"), &roots, false, "t2").unwrap();
        assert_eq!(second["status"], "reconciled_after_gap");
        assert_eq!(second["gap_reconciled"], true);
        assert_eq!(second["uncertain"], false);
        drop(st);
        let _ = fs::remove_dir_all(d);
    }
    #[test]
    fn refuses_symlink_roots_and_excessive_roots() {
        let (d, st) = setup("roots");
        let root = d.join("root");
        fs::create_dir(&root).unwrap();
        let link = d.join("link");
        std::os::unix::fs::symlink(&root, &link).unwrap();
        let ns = st.module("file.baseline");
        assert!(reconcile(&ns, &[link.display().to_string()], false, "t").is_err());
        assert!(reconcile(
            &ns,
            &vec![root.display().to_string(); MAX_ROOTS + 1],
            false,
            "t"
        )
        .is_err());
        drop(st);
        let _ = fs::remove_dir_all(d);
    }
}
