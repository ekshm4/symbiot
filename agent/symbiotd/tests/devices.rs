use serde_json::json;
use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};
use symbiotd::devices::{inventory, parse_uevent, DeviceSource};
const NOW: &str = "2026-10-15T12:00:00Z";
struct Fixture(PathBuf);
impl Fixture {
    fn new(tag: &str) -> Self {
        let p =
            std::env::temp_dir().join(format!("symbiot-gpt-devices-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        for d in ["bus/usb/devices", "class/block", "class/net"] {
            fs::create_dir_all(p.join(d)).unwrap();
        }
        Self(p)
    }
    fn usb(&self) -> PathBuf {
        let p = self.0.join("devices/pci0000/usb1/1-2");
        fs::create_dir_all(p.join("1-2:1.0")).unwrap();
        for (k, v) in [
            ("idVendor", "1234"),
            ("idProduct", "abcd"),
            ("product", "Test keyboard"),
            ("manufacturer", "Vendor"),
            ("serial", "unit-123"),
            ("bDeviceClass", "00"),
            ("1-2:1.0/bInterfaceClass", "03"),
        ] {
            fs::write(p.join(k), v).unwrap();
        }
        symlink(&p, self.0.join("bus/usb/devices/1-2")).unwrap();
        p
    }
    fn nic(&self, state: &str, flags: &str) {
        let p = self.0.join("class/net/eth0");
        fs::create_dir_all(&p).unwrap();
        for (k, v) in [("ifindex", "2"), ("operstate", state), ("flags", flags)] {
            fs::write(p.join(k), v).unwrap();
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn message(action: &str, path: &str, sub: &str, kind: &str) -> Vec<u8> {
    format!("{action}@{path}\0ACTION={action}\0DEVPATH={path}\0SUBSYSTEM={sub}\0DEVTYPE={kind}\0")
        .into_bytes()
}
fn source(f: &Fixture) -> DeviceSource {
    DeviceSource::start(&f.0)
}
#[test]
fn parser_refuses_traversal_mismatches_duplicates_and_unbounded_input() {
    let good = message("add", "/devices/usb1/1-2", "usb", "usb_device");
    assert_eq!(parse_uevent(&good).unwrap().subsystem, "usb");
    for bytes in [
        message("add", "/devices/../etc", "usb", "usb_device"),
        message("add", "/devices/./usb1", "usb", "usb_device"),
        message("add", "/class/block", "block", "disk"),
        message("run", "/devices/usb1", "usb", "usb_device"),
        b"add@/devices/usb1\0ACTION=remove\0DEVPATH=/devices/usb1\0SUBSYSTEM=usb\0".to_vec(),
        [good.clone(), b"ACTION=add\0".to_vec()].concat(),
        good[..good.len() - 1].to_vec(),
        vec![0; 16385],
    ] {
        assert!(parse_uevent(&bytes).is_none(), "accepted malformed message");
    }
}
#[test]
fn usb_baseline_is_state_then_one_unplug_preserves_identifiers() {
    let f = Fixture::new("baseline");
    let p = f.usb();
    let mut s = source(&f);
    let baseline = s.poll(NOW);
    assert_eq!(baseline.len(), 1);
    let e = &baseline[0];
    assert_eq!(e["event"]["kind"], "state");
    assert_eq!(e["device"]["interface_classes"], json!(["hid"]));
    assert_eq!(e["device"]["vendor_id"], "1234");
    assert!(s.poll(NOW).is_empty());
    fs::remove_dir_all(p).unwrap();
    let raw = message("remove", "/devices/pci0000/usb1/1-2", "usb", "usb_device");
    let e = parse_uevent(&raw).unwrap();
    let removed = s.observe(&e, NOW);
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0]["event"]["type"], "end");
    assert_eq!(removed[0]["device"], baseline[0]["device"]);
    assert!(s.observe(&e, NOW).is_empty());
}
#[test]
fn usb_add_is_deduplicated_and_interface_notifications_are_ignored() {
    let f = Fixture::new("add");
    let mut s = source(&f);
    assert!(s.poll(NOW).is_empty());
    f.usb();
    let e = parse_uevent(&message(
        "add",
        "/devices/pci0000/usb1/1-2",
        "usb",
        "usb_device",
    ))
    .unwrap();
    let added = s.observe(&e, NOW);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0]["event"]["action"], "plug_in");
    assert!(s.observe(&e, NOW).is_empty());
    let interface = parse_uevent(&message(
        "add",
        "/devices/pci0000/usb1/1-2/1-2:1.0",
        "usb",
        "usb_interface",
    ))
    .unwrap();
    assert!(s.observe(&interface, NOW).is_empty());
}
#[test]
fn block_disk_and_partition_are_real_sysfs_inventory() {
    let f = Fixture::new("disk");
    for (name, partition) in [("sda", false), ("sda1", true)] {
        let p = f.0.join(format!("devices/block/{name}"));
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("dev"), "8:1").unwrap();
        if partition {
            fs::write(p.join("partition"), "1").unwrap();
        }
        symlink(&p, f.0.join(format!("class/block/{name}"))).unwrap();
    }
    let current = inventory(&f.0).unwrap();
    assert_eq!(current.len(), 2);
    assert_eq!(
        current["/devices/block/sda1"].fields["subtype"],
        "partition"
    );
    let mut s = source(&f);
    assert_eq!(s.poll(NOW).len(), 2);
    let e = parse_uevent(&message("remove", "/devices/block/sda", "block", "disk")).unwrap();
    assert_eq!(s.observe(&e, NOW)[0]["event"]["action"], "unplug");
}
#[test]
fn symlink_outside_sysfs_is_not_followed_and_missing_root_is_degraded() {
    let f = Fixture::new("paths");
    symlink("/etc", f.0.join("bus/usb/devices/escaped")).unwrap();
    assert!(inventory(&f.0).unwrap().is_empty());
    let mut s = DeviceSource::start(f.0.join("missing"));
    assert!(s.poll(NOW).is_empty());
    assert_eq!(s.status()["health"], "degraded");
    assert!(s.status()["scan_error"].is_string());
}
#[test]
fn interface_state_and_promiscuous_transitions_are_reported() {
    let f = Fixture::new("nic");
    f.nic("up", "0x1003");
    let mut s = source(&f);
    let events = s.poll(NOW);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["device"]["type"], "nic");
    assert_eq!(events[0]["event"]["kind"], "state");
    f.nic("down", "0x1103");
    std::thread::sleep(std::time::Duration::from_millis(1050));
    let events = s.poll(NOW);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["device"]["promiscuous"], true);
    assert_eq!(events[0]["symbiot"]["tags"], json!(["promiscuous_on"]));
    f.nic("down", "0x1003");
    std::thread::sleep(std::time::Duration::from_millis(1050));
    assert_eq!(
        s.poll(NOW)[0]["symbiot"]["tags"],
        json!(["promiscuous_off"])
    );
    fs::remove_dir_all(f.0.join("class/net/eth0")).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1050));
    assert_eq!(s.poll(NOW)[0]["event"]["action"], "interface_removed");
}
#[test]
fn resume_uses_current_state_without_replaying_plugs_from_pause() {
    let f = Fixture::new("pause");
    let mut s = source(&f);
    s.poll(NOW);
    s.discard_pending();
    f.usb();
    let e = s.poll(NOW);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0]["event"]["kind"], "state");
    assert_eq!(e[0]["event"]["action"], "inventory");
}
#[test]
fn device_metadata_is_redacted_before_normalization_and_persisted() {
    let f = Fixture::new("persist");
    let p = f.usb();
    fs::write(p.join("product"), "Authorization: opaque-device-secret").unwrap();
    let mut s = source(&f);
    let events = s.poll(NOW);
    assert!(!events[0].to_string().contains("opaque-device-secret"));
    assert!(!events[0]["symbiot"]["redactions"]
        .as_array()
        .unwrap()
        .is_empty());
    let normalizer = symbiotd::normalize::Normalizer::new("agent", "test", "host", 0);
    let e = normalizer.normalize(events[0].clone(), NOW).unwrap();
    assert_eq!(normalizer.late_redactions().0, 0);
    let key = symbiotd::store::load_or_create_key(&f.0.join("key")).unwrap();
    let store = symbiotd::store::EventStore::open(&f.0.join("events.db"), &key).unwrap();
    store.insert_batch(&[e.clone()]).unwrap();
    assert_eq!(store.max_sequence().unwrap(), 1);
}
#[test]
fn device_config_is_enabled_by_default_and_can_be_disabled() {
    assert!(symbiotd::config::Config::default().capture.device_enabled);
    let cfg =
        symbiotd::config::parse("[capture.device]\nenabled=false", Path::new("test.toml")).unwrap();
    assert!(!cfg.capture.device_enabled);
    assert_eq!(
        symbiotd::config::snapshot(&cfg)["capture"]["device"]["enabled"],
        false
    );
    assert_eq!(symbiotd::devices::disabled_status()["health"], "disabled");
}
#[test]
fn real_host_sysfs_baseline_normalizes_and_reports_monitor_health() {
    let mut source = DeviceSource::start("/sys");
    let n = symbiotd::normalize::Normalizer::new("agent", "test", "host", 0);
    for event in source.poll(NOW) {
        assert_eq!(event["event"]["kind"], "state");
        n.normalize(event, NOW).unwrap();
    }
    let status = source.status();
    assert_eq!(status["id"], "capture.device");
    assert!(status["note"]
        .as_str()
        .unwrap()
        .contains("Camera/microphone opens are not captured"));
    assert!(status["device_count"].is_number());
    assert_ne!(status["health"], "failed");
}
