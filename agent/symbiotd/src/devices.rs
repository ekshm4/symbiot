//! USB/block kernel uevents and bounded sysfs NIC state monitoring.
//! Camera/microphone opens require the separate file capture source.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read},
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};

const MAX_DEVICES: usize = 2048;
const MAX_DATAGRAM: usize = 16 * 1024;
const DRAIN_MAX: usize = 256;
const RESCAN: Duration = Duration::from_secs(30);
const NIC_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub path: String,
    pub fields: Value,
}

/// Only the kernel's NUL-separated format is accepted. Never interpret a
/// DEVPATH as a host path before checking every component and its real path.
#[derive(Debug)]
pub struct Uevent {
    pub action: String,
    pub path: String,
    pub subsystem: String,
    pub devtype: String,
}
pub fn parse_uevent(bytes: &[u8]) -> Option<Uevent> {
    if bytes.len() > MAX_DATAGRAM || !bytes.ends_with(&[0]) {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let mut parts = text.split('\0');
    let header = parts.next()?;
    let (action, path) = header.split_once('@')?;
    if !matches!(action, "add" | "remove" | "change" | "bind" | "unbind") || !valid_path(path) {
        return None;
    }
    let mut fields = BTreeMap::new();
    for part in parts.filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=')?;
        if fields.insert(k, v).is_some() {
            return None;
        }
    }
    if fields.get("ACTION") != Some(&action) || fields.get("DEVPATH") != Some(&path) {
        return None;
    }
    Some(Uevent {
        action: action.into(),
        path: path.into(),
        subsystem: fields.get("SUBSYSTEM")?.to_string(),
        devtype: fields.get("DEVTYPE").unwrap_or(&"").to_string(),
    })
}
fn valid_path(p: &str) -> bool {
    p.starts_with("/devices/")
        && p.len() <= 2048
        && !p.chars().any(char::is_control)
        && !p.split('/').any(|v| v == "." || v == "..")
        && Path::new(p)
            .components()
            .all(|c| matches!(c, Component::RootDir | Component::Normal(_)))
}
fn attribute(p: &Path, name: &str) -> Option<String> {
    let mut b = Vec::new();
    fs::File::open(p.join(name))
        .ok()?
        .take(1025)
        .read_to_end(&mut b)
        .ok()?;
    if b.len() > 1024 {
        return None;
    }
    Some(
        String::from_utf8_lossy(&b)
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .collect(),
    )
}
fn entries(p: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for e in fs::read_dir(p)? {
        out.push(e?.path());
        if out.len() > MAX_DEVICES {
            return Err(io::Error::other("device inventory exceeds 2048 entries"));
        }
    }
    out.sort();
    Ok(out)
}
fn class_name(s: &str) -> &str {
    match s {
        "01" => "audio",
        "02" => "communications",
        "03" => "hid",
        "08" => "storage",
        "09" => "hub",
        "0e" => "video",
        "e0" => "wireless",
        _ => s,
    }
}
fn device_at(root: &Path, p: &Path, kind: &str) -> Option<Device> {
    let canonical = fs::canonicalize(p).ok()?;
    let relative = canonical.strip_prefix(root).ok()?;
    let path = format!("/{}", relative.to_str()?);
    if !valid_path(&path) {
        return None;
    }
    let mut fields = json!({"type":kind,"path":path});
    if kind == "usb" {
        fields["vendor_id"] = json!(attribute(&canonical, "idVendor")?);
        fields["product_id"] = json!(attribute(&canonical, "idProduct")?);
        for (key, attr) in [
            ("name", "product"),
            ("manufacturer", "manufacturer"),
            ("serial", "serial"),
        ] {
            if let Some(v) = attribute(&canonical, attr).filter(|s| !s.is_empty()) {
                fields[key] = json!(v);
            }
        }
        let mut classes = Vec::new();
        if let Some(c) = attribute(&canonical, "bDeviceClass").filter(|c| c != "00") {
            classes.push(class_name(&c).to_string());
        }
        if let Ok(children) = entries(&canonical) {
            for child in children {
                if let Some(c) = attribute(&child, "bInterfaceClass") {
                    classes.push(class_name(&c).to_string());
                }
            }
        }
        classes.sort();
        classes.dedup();
        fields["interface_classes"] = json!(classes);
    } else {
        fields["name"] = json!(canonical.file_name()?.to_str()?);
        if let Some(dev) = attribute(&canonical, "dev") {
            fields["number"] = json!(dev);
        }
        fields["subtype"] = json!(if canonical.join("partition").exists() {
            "partition"
        } else {
            "disk"
        });
    }
    Some(Device { path, fields })
}
pub fn inventory(root: &Path) -> io::Result<BTreeMap<String, Device>> {
    let root = fs::canonicalize(root)?;
    let mut out = BTreeMap::new();
    for (dir, kind) in [("bus/usb/devices", "usb"), ("class/block", "block")] {
        let paths = match entries(&root.join(dir)) {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        for p in paths {
            if let Some(d) = device_at(&root, &p, kind) {
                out.insert(d.path.clone(), d);
                if out.len() > MAX_DEVICES {
                    return Err(io::Error::other("device inventory exceeds 2048 entries"));
                }
            }
        }
    }
    Ok(out)
}
#[derive(Clone, Debug, PartialEq)]
struct Nic {
    name: String,
    index: u32,
    flags: u32,
    state: String,
}
fn nics(root: &Path) -> io::Result<BTreeMap<u32, Nic>> {
    let mut out = BTreeMap::new();
    for p in entries(&root.join("class/net"))? {
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let (Some(index), Some(flags), Some(state)) = (
            attribute(&p, "ifindex").and_then(|s| s.parse().ok()),
            attribute(&p, "flags")
                .and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok()),
            attribute(&p, "operstate"),
        ) else {
            continue;
        };
        if flags & 8 != 0 {
            continue;
        } // loopback
        out.insert(
            index,
            Nic {
                name: name.into(),
                index,
                flags,
                state,
            },
        );
    }
    Ok(out)
}
fn redact_value(value: &mut Value, path: &str, ledger: &mut Vec<Value>) {
    match value {
        Value::String(s) => {
            let (clean, found) = if let Some((name, value)) = s
                .split_once(':')
                .filter(|(name, _)| crate::redact::header_is_secret(name.trim()))
            {
                crate::redact::redact_header(path, name.trim(), value)
            } else {
                crate::redact::redact_str(path, s)
            };
            *s = clean;
            ledger.extend(
                found
                    .into_iter()
                    .map(|r| json!({"field":r.field,"reason":r.reason})),
            );
        }
        Value::Object(o) => {
            for (k, v) in o {
                redact_value(v, &format!("{path}.{k}"), ledger)
            }
        }
        Value::Array(a) => {
            for (i, v) in a.iter_mut().enumerate() {
                redact_value(v, &format!("{path}.{i}"), ledger)
            }
        }
        _ => {}
    }
}
pub fn device_event(d: &Device, ty: &str, state: bool, source: &str, now: &str) -> Value {
    let mut fields = d.fields.clone();
    let mut ledger = Vec::new();
    redact_value(&mut fields, "device", &mut ledger);
    json!({"@timestamp":now,"event":{"kind":if state{"state"}else{"event"},"category":"device","type":ty,"action":if state{"inventory"}else if ty=="end"{"unplug"}else{"plug_in"},"module":"capture.device","outcome":"success"},"device":fields,"symbiot":{"capture_source":source,"redactions":ledger}})
}
fn nic_event(n: &Nic, ty: &str, action: &str, state: bool, tags: Vec<&str>, now: &str) -> Value {
    let d = Device {
        path: format!("/class/net/{}", n.name),
        fields: json!({"type":"nic","name":n.name,"path":format!("/sys/class/net/{}",n.name),"interface_index":n.index,"state":n.state,"promiscuous":n.flags&0x100!=0}),
    };
    let mut e = device_event(&d, ty, state, "sysfs_poll", now);
    e["event"]["action"] = json!(action);
    e["symbiot"]["tags"] = json!(tags);
    e
}

struct Monitor(OwnedFd);
impl Monitor {
    fn open() -> io::Result<Self> {
        // OwnedFd closes on every error path. Port id 0 asks the kernel for a
        // unique id, allowing independent Agents without sharing a receiver.
        let fd = unsafe {
            libc::socket(
                libc::AF_NETLINK,
                libc::SOCK_DGRAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
                libc::NETLINK_KOBJECT_UEVENT,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let mut address: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
        address.nl_family = libc::AF_NETLINK as u16;
        address.nl_groups = 1;
        let result = unsafe {
            libc::bind(
                fd.as_raw_fd(),
                &address as *const _ as *const libc::sockaddr,
                std::mem::size_of_val(&address) as _,
            )
        };
        if result < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(fd))
    }
    fn drain(&self) -> (Vec<Uevent>, u64, Option<String>) {
        let mut out = Vec::new();
        let mut lost = 0;
        let mut bytes = [0u8; MAX_DATAGRAM];
        for _ in 0..DRAIN_MAX {
            let mut from: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
            let mut size = std::mem::size_of_val(&from) as libc::socklen_t;
            let n = unsafe {
                libc::recvfrom(
                    self.0.as_raw_fd(),
                    bytes.as_mut_ptr().cast(),
                    bytes.len(),
                    libc::MSG_DONTWAIT | libc::MSG_TRUNC,
                    &mut from as *mut _ as *mut libc::sockaddr,
                    &mut size,
                )
            };
            if n < 0 {
                let e = io::Error::last_os_error();
                match e.raw_os_error() {
                    Some(libc::EAGAIN) => break,
                    Some(libc::EINTR) => continue,
                    Some(libc::ENOBUFS) => {
                        lost += 1;
                        continue;
                    }
                    _ => return (out, lost, Some(e.to_string())),
                }
            }
            // Multicast payloads are untrusted. Userspace senders are never
            // allowed to manufacture a device event, even if fields look valid.
            if size as usize != std::mem::size_of_val(&from)
                || from.nl_family != libc::AF_NETLINK as u16
                || from.nl_pid != 0
            {
                continue;
            }
            if n as usize > bytes.len() {
                lost += 1;
                continue;
            }
            if let Some(e) = parse_uevent(&bytes[..n as usize]) {
                out.push(e);
            }
        }
        (out, lost, None)
    }
}

pub struct DeviceSource {
    root: PathBuf,
    monitor: Option<Monitor>,
    monitor_error: Option<String>,
    scan_error: Option<String>,
    known: BTreeMap<String, Device>,
    nics: BTreeMap<u32, Nic>,
    primed: bool,
    last_scan: Instant,
    last_nic: Instant,
    pub lost: u64,
}
impl DeviceSource {
    pub fn start(root: impl Into<PathBuf>) -> Self {
        let (monitor, monitor_error) = match Monitor::open() {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(e.to_string())),
        };
        let now = Instant::now();
        Self {
            root: root.into(),
            monitor,
            monitor_error,
            scan_error: None,
            known: BTreeMap::new(),
            nics: BTreeMap::new(),
            primed: false,
            last_scan: now,
            last_nic: now,
            lost: 0,
        }
    }
    pub fn status(&self) -> Value {
        json!({"id":"capture.device","enabled":true,"health":if self.scan_error.is_some()||self.monitor_error.is_some(){"degraded"}else{"ok"},"note":if self.monitor.is_some(){"Kernel USB/disk notifications; network interface state polled once per second. Camera/microphone opens are not captured."}else{"USB/disk inventory polled every 30 seconds; network interfaces once per second. Short-lived devices may be missed. Camera/microphone opens are not captured."},"monitor_error":self.monitor_error,"scan_error":self.scan_error,"device_count":self.known.len()+self.nics.len(),"notification_loss_incidents":self.lost})
    }
    fn reconcile(&mut self, now: &str, baseline: bool) -> Vec<Value> {
        let mut out = Vec::new();
        match inventory(&self.root) {
            Ok(current) => {
                self.scan_error = None;
                for (p, d) in &current {
                    if baseline || !self.known.contains_key(p) {
                        out.push(device_event(
                            d,
                            "connection",
                            baseline,
                            "sysfs_inventory",
                            now,
                        ));
                    }
                }
                if !baseline {
                    for (p, d) in &self.known {
                        if !current.contains_key(p) {
                            out.push(device_event(d, "end", false, "sysfs_inventory", now));
                        }
                    }
                }
                self.known = current;
            }
            Err(e) => self.scan_error = Some(e.to_string()),
        }
        self.last_scan = Instant::now();
        out
    }
    /// Public for replay tests; production calls this only with kernel messages.
    pub fn observe(&mut self, e: &Uevent, now: &str) -> Vec<Value> {
        if !valid_path(&e.path) {
            return Vec::new();
        }
        let kind = match e.subsystem.as_str() {
            "usb" if e.devtype == "usb_device" => "usb",
            "block" => "block",
            _ => return Vec::new(),
        };
        if e.action == "remove" {
            return self
                .known
                .remove(&e.path)
                .map(|d| vec![device_event(&d, "end", false, "kernel_uevent", now)])
                .unwrap_or_default();
        }
        if !matches!(e.action.as_str(), "add" | "change" | "bind") {
            return Vec::new();
        }
        let Ok(root) = fs::canonicalize(&self.root) else {
            return Vec::new();
        };
        if let Some(d) = device_at(&root, &root.join(e.path.trim_start_matches('/')), kind) {
            let new = !self.known.contains_key(&d.path);
            if self.known.len() >= MAX_DEVICES && new {
                self.scan_error = Some("device inventory exceeds 2048 entries".into());
                return Vec::new();
            }
            self.known.insert(d.path.clone(), d.clone());
            if new {
                return vec![device_event(&d, "connection", false, "kernel_uevent", now)];
            }
        }
        Vec::new()
    }
    fn poll_nics(&mut self, now: &str, baseline: bool) -> Vec<Value> {
        let current = match nics(&self.root) {
            Ok(v) => v,
            Err(e) => {
                self.scan_error = Some(e.to_string());
                return Vec::new();
            }
        };
        let mut out = Vec::new();
        for (index, n) in &current {
            match self.nics.get(index) {
                None => out.push(nic_event(
                    n,
                    "connection",
                    if baseline {
                        "inventory"
                    } else {
                        "interface_added"
                    },
                    baseline,
                    vec![],
                    now,
                )),
                Some(old) => {
                    let promisc = (old.flags ^ n.flags) & 0x100 != 0;
                    if promisc
                        || old.state != n.state
                        || old.name != n.name
                        || ((old.flags ^ n.flags) & 1 != 0)
                    {
                        out.push(nic_event(
                            n,
                            "access",
                            if promisc {
                                "promiscuous_mode"
                            } else {
                                "interface_changed"
                            },
                            false,
                            if promisc {
                                vec![if n.flags & 0x100 != 0 {
                                    "promiscuous_on"
                                } else {
                                    "promiscuous_off"
                                }]
                            } else {
                                vec![]
                            },
                            now,
                        ));
                    }
                }
            }
        }
        if !baseline {
            for (index, n) in &self.nics {
                if !current.contains_key(index) {
                    out.push(nic_event(n, "end", "interface_removed", false, vec![], now));
                }
            }
        }
        self.nics = current;
        self.last_nic = Instant::now();
        out
    }
    pub fn poll(&mut self, now: &str) -> Vec<Value> {
        let (messages, lost, error) = self.monitor.as_ref().map(|m| m.drain()).unwrap_or_default();
        self.lost += lost;
        if let Some(e) = error {
            self.monitor_error = Some(e);
            self.monitor = None;
        }
        if !self.primed {
            // Drain before baseline: never relabel an old queued notification
            // as a new plug after startup or after capture was paused.
            self.primed = true;
            let mut out = self.reconcile(now, true);
            self.nics.clear();
            out.extend(self.poll_nics(now, true));
            return out;
        }
        let mut out = Vec::new();
        for e in messages {
            out.extend(self.observe(&e, now));
        }
        if lost > 0 || self.last_scan.elapsed() >= RESCAN {
            out.extend(self.reconcile(now, false));
        }
        if self.last_nic.elapsed() >= NIC_INTERVAL {
            out.extend(self.poll_nics(now, false));
        }
        out
    }
    pub fn discard_pending(&mut self) {
        if let Some(m) = &self.monitor {
            let (_, lost, _) = m.drain();
            self.lost += lost;
        }
        self.primed = false;
    }
}

pub fn disabled_status() -> Value {
    json!({"id":"capture.device","enabled":false,"health":"disabled","note":"Device capture is disabled by capture.device.enabled."})
}
