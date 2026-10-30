//! Stable process identity and evidence-based app/service grouping, without argv.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{mpsc, Mutex, OnceLock};
struct Hashes {
    values: HashMap<String, Option<String>>,
    queue: mpsc::SyncSender<(String, String)>,
}
fn hashes() -> &'static Mutex<Hashes> {
    static CACHE: OnceLock<Mutex<Hashes>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<(String, String)>(512);
        std::thread::spawn(move || {
            while let Ok((key, path)) = rx.recv() {
                let fingerprint = |p: &str| {
                    std::fs::metadata(p).ok().map(|m| {
                        format!(
                            "{}:{}:{}:{}:{}",
                            m.dev(),
                            m.ino(),
                            m.mtime(),
                            m.mtime_nsec(),
                            m.len()
                        )
                    })
                };
                let value = if fingerprint(&path).as_ref() == Some(&key) {
                    let h = crate::exehash::hash_file(&path).ok();
                    if fingerprint(&path).as_ref() == Some(&key) {
                        h
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Ok(mut cache) = hashes().lock() {
                    cache.values.insert(key, value);
                }
            }
        });
        Mutex::new(Hashes {
            values: HashMap::new(),
            queue: tx,
        })
    })
}
fn executable_hash(path: &Path) -> Option<String> {
    let m = std::fs::metadata(path).ok()?;
    let key = format!(
        "{}:{}:{}:{}:{}",
        m.dev(),
        m.ino(),
        m.mtime(),
        m.mtime_nsec(),
        m.len()
    );
    let mut cache = hashes().lock().ok()?;
    if let Some(value) = cache.values.get(&key) {
        return value.clone();
    }
    if cache.values.len() > 4096 {
        cache.values.retain(|_, v| v.is_some());
        if cache.values.len() > 4096 {
            cache.values.clear();
        }
    }
    if cache
        .queue
        .try_send((key.clone(), path.to_string_lossy().into()))
        .is_ok()
    {
        cache.values.insert(key, None);
    }
    None
}
/// The most specific systemd app scope or service, independent of the cgroup mount path.
pub fn unit(cgroup: &str) -> Option<String> {
    cgroup
        .lines()
        .filter_map(|l| l.splitn(3, ':').nth(2))
        .flat_map(|p| p.split('/'))
        .filter(|s| s.ends_with(".scope") || s.ends_with(".service"))
        .last()
        .map(str::to_owned)
}
fn app_name(unit: &str) -> Option<(String, String)> {
    let app = unit.strip_prefix("app-")?.strip_suffix(".scope")?;
    let app = app.split("\\x").next().unwrap_or(app);
    let base = app
        .rsplit_once('-')
        .map(|(a, b)| {
            if b.len() >= 6 && b.chars().all(|c| c.is_ascii_hexdigit()) {
                a
            } else {
                app
            }
        })
        .unwrap_or(app);
    let base = base
        .strip_prefix("gnome-")
        .or_else(|| base.strip_prefix("KDE-"))
        .unwrap_or(base);
    if base.is_empty() {
        return None;
    }
    Some((unit.to_owned(), base.replace('-', " ")))
}
pub fn read(root: &Path, pid: u32) -> Value {
    let dir = root.join(pid.to_string());
    let first = std::fs::read_to_string(dir.join("stat"))
        .ok()
        .and_then(|s| crate::proctree::parse_stat(&s));
    let Some(p) = first else {
        return json!({"pid":pid,"identity_available":false});
    };
    let uid = std::fs::metadata(&dir).ok().map(|m| m.uid());
    let executable = std::fs::read_link(dir.join("exe"))
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    let cgroup = std::fs::read_to_string(dir.join("cgroup")).ok();
    let service = cgroup.as_deref().and_then(unit);
    let desktop = desktop_app(executable.as_deref(), uid);
    let application = desktop
        .clone()
        .or_else(|| service.as_deref().and_then(app_name));
    let hash = executable
        .as_ref()
        .and_then(|_| executable_hash(&dir.join("exe")));
    let last = std::fs::read_to_string(dir.join("stat"))
        .ok()
        .and_then(|s| crate::proctree::parse_stat(&s));
    if !last.is_some_and(|last| last.start_ticks == p.start_ticks) {
        return json!({"pid":pid,"identity_available":false});
    }
    json!({"pid":pid,"ppid":p.ppid,"name":p.name,"start_ms":p.start_ticks.saturating_mul(1000)/crate::proctree::ticks_per_second(),"identity_available":true,"owner_uid":uid,"executable":executable,"exe_hash":hash,"service_unit":service,"app_id":application.as_ref().map(|a|&a.0),"app_name":application.as_ref().map(|a|&a.1),"grouping_source":if desktop.is_some(){Some("desktop_entry")}else if application.is_some(){Some("systemd_app_scope")}else{None},"kind":if executable.is_none()&&uid==Some(0){"system"}else if service.as_deref().is_some_and(|s|s.ends_with(".service")&&!s.starts_with("user@")){"service"}else{"program"}})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_specific_service() {
        assert_eq!(unit("0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-org.mozilla.firefox-abcd1234.scope").as_deref(),Some("app-org.mozilla.firefox-abcd1234.scope"));
        assert!(app_name("app-org.mozilla.firefox-abcd1234.scope")
            .unwrap()
            .1
            .contains("firefox"));
    }
    #[test]
    fn missing_pid_is_unknown() {
        assert_eq!(
            read(Path::new("/nonexistent"), 123)["identity_available"],
            false
        );
    }
}

struct DesktopCatalog {
    checked: std::time::Instant,
    apps: HashMap<String, (String, String)>,
}
fn desktop_app(executable: Option<&str>, uid: Option<u32>) -> Option<(String, String)> {
    let executable = executable?;
    let canonical = std::fs::canonicalize(executable)
        .ok()?
        .to_string_lossy()
        .into_owned();
    static CATALOG: OnceLock<Mutex<HashMap<u32, DesktopCatalog>>> = OnceLock::new();
    let cache = CATALOG.get_or_init(|| Mutex::new(HashMap::new()));
    let mut catalogs = cache.lock().ok()?;
    let catalog = catalogs
        .entry(uid.unwrap_or(u32::MAX))
        .or_insert_with(|| DesktopCatalog {
            checked: std::time::Instant::now() - std::time::Duration::from_secs(61),
            apps: HashMap::new(),
        });
    if catalog.checked.elapsed() > std::time::Duration::from_secs(60) {
        let mut dirs = vec![
            std::path::PathBuf::from("/usr/share/applications"),
            std::path::PathBuf::from("/usr/local/share/applications"),
        ];
        if let Some(uid) = uid {
            if let Ok(passwd) = std::fs::read_to_string("/etc/passwd") {
                if let Some(home) = passwd.lines().find_map(|line| {
                    let fields: Vec<_> = line.split(':').collect();
                    if fields.get(2).and_then(|s| s.parse::<u32>().ok()) == Some(uid) {
                        fields.get(5).copied()
                    } else {
                        None
                    }
                }) {
                    dirs.push(Path::new(home).join(".local/share/applications"));
                }
            }
        }
        let mut apps = HashMap::new();
        for dir in dirs {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten().take(5000) {
                if entry.path().extension().and_then(|s| s.to_str()) != Some("desktop") {
                    continue;
                }
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.len() > 64 * 1024 {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(entry.path()) else {
                    continue;
                };
                let mut name = None;
                let mut executable = None;
                let mut section = false;
                for line in text.lines() {
                    if line.starts_with('[') {
                        section = line == "[Desktop Entry]";
                        continue;
                    }
                    if !section {
                        continue;
                    }
                    if let Some(v) = line.strip_prefix("Name=") {
                        name = Some(v.to_owned());
                    }
                    if let Some(v) = line.strip_prefix("Exec=") {
                        let first = if let Some(v) = v.strip_prefix('"') {
                            v.split('"').next().unwrap_or("")
                        } else {
                            v.split_whitespace().next().unwrap_or("")
                        };
                        let path = if first.starts_with('/') {
                            std::path::PathBuf::from(first)
                        } else {
                            Path::new("/usr/bin").join(first)
                        };
                        executable = std::fs::canonicalize(path)
                            .ok()
                            .map(|p| p.to_string_lossy().into_owned());
                    }
                }
                if let (Some(name), Some(exe)) = (name, executable) {
                    apps.entry(exe)
                        .or_insert((entry.file_name().to_string_lossy().into_owned(), name));
                }
            }
        }
        catalog.apps = apps;
        catalog.checked = std::time::Instant::now();
    }
    catalog.apps.get(&canonical).cloned()
}

#[cfg(test)]mod stable_identity_tests{use super::*;
 #[test]fn process_start_time_changes_when_pid_is_reused(){let root=std::env::temp_dir().join(format!("symbiot-gpt-identity-{}",std::process::id()));let dir=root.join("42");std::fs::create_dir_all(&dir).unwrap();let stat=|start:&str|{let mut fields=vec!["0";20];fields[0]="S";fields[1]="1";fields[17]="1";fields[19]=start;format!("42 (program) {}",fields.join(" "))};std::fs::write(dir.join("stat"),stat("100")).unwrap();let a=read(&root,42);std::fs::write(dir.join("stat"),stat("200")).unwrap();let b=read(&root,42);assert_eq!(a["identity_available"],true);assert_ne!(a["start_ms"],b["start_ms"]);std::fs::remove_dir_all(root).unwrap();}
}
