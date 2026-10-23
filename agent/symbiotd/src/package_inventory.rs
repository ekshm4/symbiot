//! Bounded, local installed-package evidence for assessment jobs.
//! Only dpkg status is supported here. Unsupported or unreadable systems are
//! reported as unavailable; neither case is a clean vulnerability assessment.
use serde_json::{json, Value};
use std::io::Read;
use std::path::Path;

pub const MAX_STATUS_BYTES: u64 = 16 * 1024 * 1024;
const MAX_OS_RELEASE_BYTES: u64 = 64 * 1024;
pub const MAX_PACKAGES: usize = 5_000;

#[derive(Debug)]
pub struct PackageInventory {
    pub items: Vec<Value>,
    pub complete: bool,
    pub source: &'static str,
    pub reason: Option<String>,
    pub skipped: usize,
}

fn read_bounded(path: &Path, max_bytes: u64) -> Result<String, ()> {
    let file = std::fs::File::open(path).map_err(|_| ())?;
    let mut bytes = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    if bytes.len() as u64 > max_bytes {
        return Err(());
    }
    String::from_utf8(bytes).map_err(|_| ())
}

fn os_release_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name == key).then(|| value.trim().trim_matches('"').to_ascii_lowercase())
    })
}

pub fn collect(os_release: &Path, dpkg_status: &Path) -> PackageInventory {
    let unavailable = |reason: &str| PackageInventory {
        items: Vec::new(),
        complete: false,
        source: "dpkg_status",
        reason: Some(reason.to_owned()),
        skipped: 0,
    };
    let Ok(os_text) = read_bounded(os_release, MAX_OS_RELEASE_BYTES) else {
        return unavailable("Operating-system identity is unreadable");
    };
    let id = os_release_value(&os_text, "ID").unwrap_or_default();
    let like = os_release_value(&os_text, "ID_LIKE").unwrap_or_default();
    if !matches!(id.as_str(), "debian" | "ubuntu")
        && !like
            .split_whitespace()
            .any(|word| word == "debian" || word == "ubuntu")
    {
        return unavailable("Installed-package inventory is not supported for this distribution");
    }
    let Ok(text) = read_bounded(dpkg_status, MAX_STATUS_BYTES) else {
        return unavailable(
            "dpkg status is unreadable or exceeds the bounded inventory input limit",
        );
    };
    parse_dpkg_status(&text)
}

pub fn parse_dpkg_status(text: &str) -> PackageInventory {
    let mut items = Vec::new();
    let mut skipped = 0;
    let mut complete = true;
    for stanza in text
        .split(
            "

",
        )
        .filter(|s| !s.trim().is_empty())
    {
        let mut package = None;
        let mut version = None;
        let mut architecture = None;
        let mut status = None;
        for line in stanza
            .lines()
            .filter(|line| !line.starts_with(' ') && !line.starts_with('\t'))
        {
            if let Some((name, value)) = line.split_once(':') {
                let value = value.trim();
                match name {
                    "Package" => package = Some(value),
                    "Version" => version = Some(value),
                    "Architecture" => architecture = Some(value),
                    "Status" => status = Some(value),
                    _ => {}
                }
            }
        }
        let state = status.map(|value| value.split_whitespace().collect::<Vec<_>>());
        let Some(state) = state else {
            continue;
        };
        if state.len() != 3 {
            complete = false;
            skipped += 1;
            continue;
        }
        if state[2] != "installed" {
            continue;
        }
        if state[1] != "ok" {
            complete = false;
            skipped += 1;
            continue;
        }
        let (Some(package), Some(version), Some(architecture)) = (package, version, architecture)
        else {
            complete = false;
            skipped += 1;
            continue;
        };
        if package.is_empty()
            || package.len() > 256
            || version.is_empty()
            || version.len() > 256
            || architecture.is_empty()
            || architecture.len() > 64
        {
            complete = false;
            skipped += 1;
            continue;
        }
        if items.len() >= MAX_PACKAGES {
            complete = false;
            skipped += 1;
            continue;
        }
        items.push(json!({"package":package,"version":version,
            "architecture":architecture,"ecosystem":"apt"}));
    }
    if items.is_empty() {
        complete = false;
    }
    items.sort_by(|a, b| {
        a["package"]
            .as_str()
            .cmp(&b["package"].as_str())
            .then(a["architecture"].as_str().cmp(&b["architecture"].as_str()))
    });
    PackageInventory {
        items,
        complete,
        source: "dpkg_status",
        skipped,
        reason: (!complete).then(|| "Installed-package evidence was incomplete".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_dpkg_rows_only_and_partial_rows_cannot_pass() {
        let status = "Package: a
Status: install ok installed
Architecture: amd64
Version: 1:2.0-3
Description: secret
 continuation

Package: removed
Status: deinstall ok config-files
Architecture: amd64
Version: 1

Package: held
Status: hold ok installed
Architecture: amd64
Version: 7

Package: broken
Status: install ok installed
Architecture: amd64

";
        let report = parse_dpkg_status(status);
        assert_eq!(
            report.items,
            vec![
                json!({"package":"a","version":"1:2.0-3",
            "architecture":"amd64","ecosystem":"apt"}),
                json!({"package":"held","version":"7","architecture":"amd64","ecosystem":"apt"})
            ]
        );
        assert!(!report.complete);
        assert_eq!(report.skipped, 1);
        assert!(!report.items[0].to_string().contains("secret"));
    }
    #[test]
    fn bounded_reader_stops_at_limit_even_if_file_is_larger() {
        let path = std::env::temp_dir().join(format!("symbiot-dpkg-bound-{}", std::process::id()));
        std::fs::write(&path, b"abcdef").unwrap();
        assert_eq!(read_bounded(&path, 6).unwrap(), "abcdef");
        assert!(read_bounded(&path, 5).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn empty_dpkg_status_is_not_a_complete_inventory() {
        let report = parse_dpkg_status("");
        assert!(report.items.is_empty());
        assert!(!report.complete);
        assert!(report.reason.is_some());
    }
    #[test]
    fn unsupported_distro_never_reads_status_as_a_clean_inventory() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-package-inventory-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("os-release"), "ID=fedora\n").unwrap();
        std::fs::write(
            dir.join("status"),
            "Package: a\nStatus: install ok installed\nArchitecture: amd64\nVersion: 1\n",
        )
        .unwrap();
        let report = collect(&dir.join("os-release"), &dir.join("status"));
        assert!(!report.complete);
        assert!(report.items.is_empty());
        assert!(report.reason.unwrap().contains("not supported"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
