//! API keys in the current Windows user's Credential Manager vault.
//! The credential target is an opaque endpoint ID; the secret binds the URL
//! and provider type so editing endpoint metadata cannot reuse an old key.

use serde::{Deserialize, Serialize};
use std::ptr;
use windows_sys::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_MAX_CREDENTIAL_BLOB_SIZE,
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};

#[derive(Serialize, Deserialize)]
struct BoundSecret {
    url: String,
    kind: String,
    key: String,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 200 && !id.chars().any(char::is_control)
}

fn target(id: &str) -> Vec<u16> {
    format!("Symbiot:AI:{id}")
        .encode_utf16()
        .chain([0])
        .collect()
}

fn vault_error() -> String {
    format!(
        "Windows Credential Manager failed: {}",
        std::io::Error::last_os_error()
    )
}

fn read(id: &str) -> Result<Option<BoundSecret>, String> {
    if !valid_id(id) {
        return Err("Invalid AI endpoint reference.".into());
    }
    let target = target(id);
    let mut raw: *mut CREDENTIALW = ptr::null_mut();
    // SAFETY: target is NUL terminated and raw is freed by CredFree on success.
    if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut raw) } == 0 {
        if std::io::Error::last_os_error().raw_os_error() == Some(1168) {
            return Ok(None);
        }
        return Err(vault_error());
    }
    // SAFETY: CredReadW returned a valid CREDENTIALW and its blob lives until
    // CredFree. Copy into an owned value before releasing the API allocation.
    let result = unsafe {
        let item = &*raw;
        if item.CredentialBlobSize > CRED_MAX_CREDENTIAL_BLOB_SIZE || item.CredentialBlob.is_null()
        {
            Err("The saved API key is invalid. Replace it in Settings.".to_string())
        } else {
            let bytes =
                std::slice::from_raw_parts(item.CredentialBlob, item.CredentialBlobSize as usize);
            serde_json::from_slice(bytes)
                .map_err(|_| "The saved API key is invalid. Replace it in Settings.".to_string())
        }
    };
    unsafe { CredFree(raw.cast()) };
    result.map(Some)
}

pub async fn set(id: &str, url: &str, kind: &str, key: &str) -> Result<(), String> {
    if !valid_id(id) || url.len() > 2048 || !matches!(kind, "ollama" | "openai" | "anthropic") {
        return Err("Invalid AI endpoint reference.".into());
    }
    let key = key.trim();
    if key.is_empty() || key.len() > 8192 || key.contains('\0') {
        return Err("Enter an API key smaller than 8 KiB.".into());
    }
    let target = target(id);
    let mut blob = serde_json::to_vec(&BoundSecret {
        url: url.into(),
        kind: kind.into(),
        key: key.into(),
    })
    .map_err(|_| "Could not prepare the API key for Credential Manager.")?;
    if blob.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
        blob.fill(0);
        return Err(
            "The API key and endpoint URL exceed Windows Credential Manager's 2.5 KiB limit."
                .into(),
        );
    }
    let mut credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_ptr() as *mut u16,
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: all pointers remain valid for the synchronous call and Windows
    // copies the target/blob into the user's vault.
    let result = if unsafe { CredWriteW(&mut credential, 0) } == 0 {
        Err(vault_error())
    } else {
        Ok(())
    };
    blob.fill(0);
    result
}

pub async fn lookup(id: &str, url: &str, kind: &str) -> Result<Option<String>, String> {
    let Some(secret) = read(id)? else {
        return Ok(None);
    };
    if secret.url != url || secret.kind != kind {
        return Err(
            "This endpoint changed since its API key was saved. Enter the key again in Settings."
                .into(),
        );
    }
    Ok(Some(secret.key))
}

pub async fn has(id: &str, url: &str, kind: &str) -> Result<bool, String> {
    match lookup(id, url, kind).await {
        Ok(Some(_)) => Ok(true),
        Ok(None) => Ok(false),
        Err(error) if error.starts_with("This endpoint changed") => Ok(false),
        Err(error) => Err(error),
    }
}

pub async fn delete(id: &str) -> Result<(), String> {
    if !valid_id(id) {
        return Err("Invalid AI endpoint reference.".into());
    }
    let target = target(id);
    // SAFETY: target is NUL terminated and valid throughout this call.
    if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
        if std::io::Error::last_os_error().raw_os_error() != Some(1168) {
            return Err(vault_error());
        }
    }
    Ok(())
}
