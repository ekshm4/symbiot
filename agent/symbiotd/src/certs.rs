//! The Agent's own certificate — `pairing-and-auth` behaviour 4.
//!
//! ECDSA P-256, ten years, self-signed, generated on FIRST PAIRING and not at
//! install: a machine nobody pairs with never needs one, and a key that
//! exists is a key that can leak.
//!
//! There is no CA here and there will not be one. Trust comes from the
//! fingerprint a human reads off `symbiot pair` and compares in the App, and
//! from the client fingerprints this Agent stored when they paired. A public
//! CA would mean trusting a third party to say who your own laptop is.

use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::pairing::CertStore;

/// The files, under `pairing::KEY_DIR` in production.
pub struct FileCertStore {
    dir: PathBuf,
    hostname: String,
    fingerprint: Option<String>,
}

impl FileCertStore {
    pub fn new(dir: impl Into<PathBuf>, hostname: impl Into<String>) -> Self {
        let mut store = Self {
            dir: dir.into(),
            hostname: hostname.into(),
            fingerprint: None,
        };
        // A certificate already on disk keeps its fingerprint across a
        // restart: every App that paired pinned THIS one, and generating a
        // second would lock all of them out with no message.
        if let Ok(der) = std::fs::read(store.cert_file()) {
            store.fingerprint = Some(fingerprint_of(&der));
        }
        store
    }

    pub fn cert_file(&self) -> PathBuf {
        self.dir.join("agent.der")
    }
    pub fn key_file(&self) -> PathBuf {
        self.dir.join("agent.key")
    }

    /// The DER the TLS server presents, and the key that proves it.
    pub fn material(&self) -> Result<(Vec<u8>, Vec<u8>), String> {
        let cert = std::fs::read(self.cert_file()).map_err(|e| e.to_string())?;
        let key = std::fs::read(self.key_file()).map_err(|e| e.to_string())?;
        Ok((cert, key))
    }
}

/// SHA-256 of the DER, lowercase hex — the same shape a client sees, so the
/// two ends compare the same string.
pub fn fingerprint_of(der: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(der);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

impl CertStore for FileCertStore {
    fn exists(&self) -> bool {
        self.cert_file().exists() && self.key_file().exists()
    }

    fn generate(&mut self) -> Result<String, String> {
        if self.exists() {
            return self
                .fingerprint()
                .ok_or_else(|| "a certificate exists but could not be read".to_string());
        }
        std::fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        std::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(self.dir_mode()))
            .map_err(|e| format!("{}: {e}", self.dir.display()))?;

        let mut params = rcgen::CertificateParams::new(vec![self.hostname.clone()])
            .map_err(|e| e.to_string())?;
        params
            .distinguished_name
            .push(rcgen::DnType::CommonName, self.hostname.clone());
        // Ten years. The alternative is an Agent that stops answering one
        // morning for a reason nobody connects to a certificate.
        let now = std::time::SystemTime::now();
        params.not_before = now.into();
        params.not_after = (now + std::time::Duration::from_secs(
            crate::pairing::CERT_VALID_YEARS as u64 * 365 * 24 * 3600,
        ))
        .into();

        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256)
            .map_err(|e| e.to_string())?;
        let cert = params.self_signed(&key).map_err(|e| e.to_string())?;

        // The key first, with its mode set BY `create_new` rather than after:
        // a world-readable moment between create and chmod is a moment the
        // key can be copied.
        write_private(&self.key_file(), key.serialize_pem().as_bytes(), self.key_mode())?;
        let der = cert.der().to_vec();
        std::fs::write(self.cert_file(), &der)
            .map_err(|e| format!("{}: {e}", self.cert_file().display()))?;

        let fp = fingerprint_of(&der);
        self.fingerprint = Some(fp.clone());
        Ok(fp)
    }

    fn fingerprint(&self) -> Option<String> {
        self.fingerprint.clone()
    }

    fn key_path(&self) -> String {
        self.key_file().display().to_string()
    }
}

fn write_private(path: &Path, bytes: &[u8], mode: u32) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // `mode` on OpenOptions applies only at creation; an existing file keeps
    // whatever it had, so say it again.
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("symbiot-certs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn generates_a_p256_certificate_with_the_documented_permissions() {
        let dir = tmp("perms");
        let mut store = FileCertStore::new(&dir, "ek-laptop");
        assert!(!store.exists());
        let fp = store.generate().unwrap();

        assert_eq!(fp.len(), 64, "sha-256 hex");
        assert!(store.exists());
        let key_mode = std::fs::metadata(store.key_file()).unwrap().permissions().mode() & 0o777;
        let dir_mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(key_mode, 0o600, "the private key must not be readable by the group");
        assert_eq!(dir_mode, 0o700);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_fingerprint_survives_a_restart() {
        // Every App that paired pinned THIS certificate. A second one would
        // lock all of them out with no message anyone could read.
        let dir = tmp("restart");
        let mut first = FileCertStore::new(&dir, "ek-laptop");
        let fp = first.generate().unwrap();

        let second = FileCertStore::new(&dir, "ek-laptop");
        assert_eq!(second.fingerprint(), Some(fp.clone()));

        // And generating again is a no-op rather than a new identity.
        let mut third = FileCertStore::new(&dir, "ek-laptop");
        assert_eq!(third.generate().unwrap(), fp);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_fingerprint_is_of_the_certificate_the_server_presents() {
        let dir = tmp("material");
        let mut store = FileCertStore::new(&dir, "ek-laptop");
        let fp = store.generate().unwrap();
        let (der, key) = store.material().unwrap();
        assert_eq!(fingerprint_of(&der), fp, "a client pins what it is shown");
        assert!(String::from_utf8_lossy(&key).contains("PRIVATE KEY"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
