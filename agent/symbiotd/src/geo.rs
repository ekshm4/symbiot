//! Local-only MMDB enrichment. No downloading, IP discovery, or network lookups.
use maxminddb::Reader;
use serde_json::{json, Value};
use std::net::IpAddr;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
struct Databases {
    dir: PathBuf,
    city: Option<Reader<Vec<u8>>>,
    asn: Option<Reader<Vec<u8>>>,
    error: Option<String>,
    checked: std::time::Instant,
}
impl Databases {
    fn load(dir: PathBuf) -> Self {
        let mut error = None;
        let mut open = |names: &[&str]| {
            for name in names {
                let p = dir.join(name);
                if !p.exists() {
                    continue;
                }
                if std::fs::metadata(&p)
                    .map(|m| m.len() > 256 * 1024 * 1024)
                    .unwrap_or(true)
                {
                    error = Some("Database is unreadable or exceeds 256 MiB".into());
                    return None;
                }
                match Reader::open_readfile(&p) {
                    Ok(r) => return Some(r),
                    Err(_) => {
                        error = Some(format!(
                            "Could not read {} as a MaxMind database",
                            p.display()
                        ));
                        return None;
                    }
                }
            }
            None
        };
        let city = open(&["GeoLite2-City.mmdb", "GeoIP2-City.mmdb", "dbip-city-lite.mmdb"]);
        let asn = open(&["GeoLite2-ASN.mmdb", "GeoIP2-ASN.mmdb"]);
        Self {
            dir,
            city,
            asn,
            error,
            checked: std::time::Instant::now(),
        }
    }
}
/// Checked against the stdlib's own classification where it exists, because
/// hand-rolled range tables are how a "private" check misses a range and
/// starts geolocating someone's LAN.
pub fn is_private(ip: &str) -> bool {
    match ip.parse::<IpAddr>() {
        Ok(IpAddr::V4(a)) => {
            a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified()
        }
        Ok(IpAddr::V6(a)) => {
            a.is_loopback()
                || a.is_unspecified()
                // fc00::/7 unique-local and fe80::/10 link-local. The stdlib's
                // helpers for these are still unstable, so the prefixes are
                // written out.
                || (a.segments()[0] & 0xfe00) == 0xfc00
                || (a.segments()[0] & 0xffc0) == 0xfe80
        }
        Err(_) => false,
    }
}

#[cfg(unix)]
fn default_directory() -> PathBuf {
    PathBuf::from("/var/lib/symbiot/geo")
}

#[cfg(windows)]
fn default_directory() -> PathBuf {
    std::env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
        .join("Symbiot")
        .join("data")
        .join("geo")
}

fn state() -> &'static Mutex<Databases> {
    static GEO: OnceLock<Mutex<Databases>> = OnceLock::new();
    GEO.get_or_init(|| {
        Mutex::new(Databases::load(
            std::env::var_os("SYMBIOT_GEO_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(default_directory),
        ))
    })
}
#[cfg(unix)]
pub fn configure(dir: &Path) -> Result<(), String> {
    if !dir.is_absolute() {
        return Err("Choose an absolute directory path".into());
    }
    let next = Databases::load(dir.to_path_buf());
    if next.city.is_none() {
        return Err(next.error.unwrap_or_else(|| {
            "No GeoLite2-City.mmdb, GeoIP2-City.mmdb or dbip-city-lite.mmdb was found in this folder".into()
        }));
    }
    *state().lock().map_err(|e| e.to_string())? = next;
    Ok(())
}
#[cfg(unix)]
pub fn initialize(path: Option<&Path>) {
    if let Some(path) = path {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(v) = text.parse::<toml::Value>() {
                if let Some(dir) = v
                    .get("enrichment")
                    .and_then(|e| e.get("geo_dir"))
                    .and_then(|d| d.as_str())
                {
                    if std::env::var_os("SYMBIOT_GEO_DIR").is_none() {
                        *state().lock().expect("geo") = Databases::load(PathBuf::from(dir));
                    }
                }
            }
        }
    }
}
fn database_status(db: &Databases) -> Value {
    let metadata = db.city.as_ref().map(|reader| reader.metadata());
    let provider = metadata.map(|m| {
        let kind = m.database_type.to_ascii_lowercase();
        if kind.starts_with("dbip") || kind.starts_with("db-ip") { "DB-IP" }
        else if kind.starts_with("geoip") || kind.starts_with("geolite") { "MaxMind" }
        else { "MMDB" }
    });
    let attribution = if provider == Some("DB-IP") {
        json!({"text":"IP Geolocation by DB-IP","url":"https://db-ip.com/","license":"CC BY 4.0"})
    } else { Value::Null };
    json!({"available":db.city.is_some(),"directory":db.dir,"asn_available":db.asn.is_some(),"error":db.error,
        "provider":provider,"database_type":metadata.map(|m| &m.database_type),"build_epoch":metadata.map(|m| m.build_epoch),"attribution":attribution,
        "note":"IP locations are approximate. Lookups stay on this machine. Supported City databases: GeoLite2, GeoIP2 and DB-IP Lite. No data is downloaded automatically."})
}
#[cfg(unix)]
pub fn validate_home(value: &Value) -> Result<Value, String> {
    let latitude = value["latitude"].as_f64().filter(|v| v.is_finite() && (-90.0..=90.0).contains(v)).ok_or("Latitude must be between -90 and 90")?;
    let longitude = value["longitude"].as_f64().filter(|v| v.is_finite() && (-180.0..=180.0).contains(v)).ok_or("Longitude must be between -180 and 180")?;
    let label = value["label"].as_str().map(str::trim).filter(|s| !s.is_empty() && s.len() <= 120).ok_or("A location label is required (120 characters maximum)")?;
    let source = value["source"].as_str().unwrap_or("manual");
    if !["manual", "public_ip"].contains(&source) {return Err("Unknown location source".into());}
    Ok(json!({"latitude":latitude,"longitude":longitude,"label":label,"source":source,"approximate":true}))
}
pub fn status() -> Value {
    database_status(&state().lock().expect("geo"))
}
pub fn enrich(record: &mut Value) {
    let Some(ip) = record["ip"].as_str().map(str::to_owned) else {
        return;
    };
    if is_private(&ip)
        || record["aggregate"] == true
        || ip.starts_with("local network")
    {
        record["location_kind"] = json!("local");
        return;
    }
    let Ok(ip) = ip.parse::<std::net::IpAddr>() else {
        return;
    };
    let mut db = state().lock().expect("geo");
    if db.checked.elapsed() > std::time::Duration::from_secs(30) {
        *db = Databases::load(db.dir.clone());
    }
    let city = db
        .city
        .as_ref()
        .and_then(|r| r.lookup(ip).ok())
        .and_then(|r| r.decode::<Value>().ok().flatten());
    if let Some(c) = city {
        record["geo"]["city"] = c["city"]["names"]["en"].clone();
        record["geo"]["country"] = c["country"]["iso_code"].clone();
        let lat = c["location"]["latitude"].as_f64();
        let lon = c["location"]["longitude"].as_f64();
        if lat.is_some_and(|v| v.is_finite() && (-90.0..=90.0).contains(&v))
            && lon.is_some_and(|v| v.is_finite() && (-180.0..=180.0).contains(&v))
        {
            record["geo"]["latitude"] = json!(lat);
            record["geo"]["longitude"] = json!(lon);
            record["geo"]["accuracy_radius_km"] = c["location"]["accuracy_radius"].clone();
            record["location_kind"] = json!("approximate");
        }
    }
    if let Some(a) = db
        .asn
        .as_ref()
        .and_then(|r| r.lookup(ip).ok())
        .and_then(|r| r.decode::<Value>().ok().flatten())
    {
        record["as"] = json!({"number":a["autonomous_system_number"],"org":a["autonomous_system_organization"]});
    }
    if record["location_kind"].is_null() {
        record["location_kind"] = json!("unknown");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_and_unknown_never_get_invented_coordinates() {
        let mut a = json!({"ip":"192.168.1.1","geo":{}});
        enrich(&mut a);
        assert_eq!(a["location_kind"], "local");
        assert!(a["geo"]["latitude"].is_null());
        let mut b = json!({"ip":"invalid","geo":{}});
        enrich(&mut b);
        assert!(b["geo"]["longitude"].is_null());
    }
    #[test]
    fn invalid_directory_is_refused() {
        assert!(configure(Path::new("relative")).is_err());
        assert!(configure(Path::new("/nonexistent-symbiot-geo")).is_err());
    }
}

#[cfg(test)]mod database_test {
 use super::*;
 // A minimal MMDB built in memory for tests, with reserved example addresses.
 // Encoding follows the MaxMind DB binary format; never loaded by production.
 fn encode(v:&Value)->Vec<u8>{match v {
 Value::String(s)=>{assert!(s.len()<29);let mut b=vec![64|s.len() as u8];b.extend(s.as_bytes());b},
 Value::Object(map)=>{assert!(map.len()<29);let mut b=vec![224|map.len() as u8];for(k,v)in map{b.extend(encode(&json!(k)));if ["binary_format_major_version","binary_format_minor_version","ip_version","record_size"].contains(&k.as_str()){b.push(162);b.extend((v.as_u64().unwrap() as u16).to_be_bytes());}else if k=="build_epoch"{b.extend([8,2]);b.extend(v.as_u64().unwrap().to_be_bytes());}else{b.extend(encode(v));}}b},
 Value::Array(a)=>{let mut b=vec![a.len() as u8,4];for v in a{b.extend(encode(v));}b},
 Value::Number(n) if n.is_u64()=>{let x=n.as_u64().unwrap() as u32;let mut b=vec![196];b.extend(x.to_be_bytes());b},
 Value::Number(n)=>{let mut b=vec![104];b.extend(n.as_f64().unwrap().to_be_bytes());b},
 _=>panic!("unsupported fixture value")}}
 #[test]fn decodes_coordinates_from_a_real_mmdb_reader(){
 let previous=state().lock().unwrap().dir.clone();let dir=std::env::temp_dir().join(format!("symbiot-gpt-mmdb-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
 let mut bytes=vec![0,0,17,0,0,17];bytes.extend([0;16]);bytes.extend(encode(&json!({"city":{"names":{"en":"Test city"}},"country":{"iso_code":"ZZ"},"location":{"latitude":12.25,"longitude":45.5,"accuracy_radius":25}})));bytes.extend([171,205,239]);bytes.extend(b"MaxMind.com");bytes.extend(encode(&json!({"binary_format_major_version":2,"binary_format_minor_version":0,"build_epoch":0,"database_type":"GeoIP2-City","description":{"en":"Test database"},"ip_version":4,"languages":["en"],"node_count":1,"record_size":24})));
 std::fs::write(dir.join("GeoIP2-City.mmdb"),bytes).unwrap();Reader::open_readfile(dir.join("GeoIP2-City.mmdb")).unwrap();configure(&dir).unwrap();let mut record=json!({"ip":"192.0.2.50","geo":{}});enrich(&mut record);assert_eq!(record["geo"]["latitude"],12.25);assert_eq!(record["geo"]["longitude"],45.5);assert_eq!(record["location_kind"],"approximate");*state().lock().unwrap()=Databases::load(previous);std::fs::remove_dir_all(dir).unwrap();
 }
 #[test]fn loads_dbip_filename_and_reports_provider_attribution(){
 let dir=std::env::temp_dir().join(format!("symbiot-gpt-dbip-mmdb-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
 let mut bytes=vec![0,0,17,0,0,17];bytes.extend([0;16]);bytes.extend(encode(&json!({"city":{"names":{"en":"Test city"}},"country":{"iso_code":"ZZ"},"location":{"latitude":12.25,"longitude":45.5,"accuracy_radius":25}})));bytes.extend([171,205,239]);bytes.extend(b"MaxMind.com");bytes.extend(encode(&json!({"binary_format_major_version":2,"binary_format_minor_version":0,"build_epoch":0,"database_type":"DBIP-City-Lite","description":{"en":"Test database"},"ip_version":4,"languages":["en"],"node_count":1,"record_size":24})));
 std::fs::write(dir.join("dbip-city-lite.mmdb"),bytes).unwrap();
 let db=Databases::load(dir.clone());let report=database_status(&db);
 assert_eq!(report["available"],true);assert_eq!(report["provider"],"DB-IP");assert_eq!(report["database_type"],"DBIP-City-Lite");assert_eq!(report["attribution"]["url"],"https://db-ip.com/");assert_eq!(report["attribution"]["license"],"CC BY 4.0");
 let city=db.city.as_ref().unwrap().lookup("192.0.2.50".parse().unwrap()).unwrap().decode::<Value>().unwrap().unwrap();assert_eq!(city["location"]["latitude"],12.25);
 std::fs::remove_dir_all(dir).unwrap();
 }

}
