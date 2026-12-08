//! Desktop AI credentials in the user's Secret Service keyring.
//! Only endpoint metadata crosses back to the webview; secrets are resolved
//! inside Rust at request time. A key is bound to its saved URL and API type.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use zbus::{
    zvariant::{OwnedObjectPath, OwnedValue, Value},
    Connection, Proxy,
};

const DEST: &str = "org.freedesktop.secrets";
const SERVICE_PATH: &str = "/org/freedesktop/secrets";
const SERVICE_IFACE: &str = "org.freedesktop.Secret.Service";
const COLLECTION_IFACE: &str = "org.freedesktop.Secret.Collection";
const ITEM_IFACE: &str = "org.freedesktop.Secret.Item";
const KEYRING_ERROR: &str =
    "The desktop keyring is unavailable or locked. Unlock it, then save the API key again.";

#[derive(Serialize, Deserialize)]
struct BoundSecret {
    url: String,
    kind: String,
    key: String,
}

impl BoundSecret {
    fn key_for(self, url: &str, kind: &str) -> Result<String, String> {
        if self.url != url || self.kind != kind {
            return Err("This endpoint changed since its API key was saved. Enter the key again in Settings.".into());
        }
        Ok(self.key)
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 200 && !id.chars().any(char::is_control)
}

fn attributes(id: &str) -> HashMap<&'static str, String> {
    HashMap::from([
        ("application", "io.symbiot.desktop".into()),
        ("purpose", "ai-endpoint".into()),
        ("endpoint", id.to_owned()),
    ])
}

async fn service(conn: &Connection) -> Result<Proxy<'_>, String> {
    Proxy::new(conn, DEST, SERVICE_PATH, SERVICE_IFACE)
        .await
        .map_err(|_| KEYRING_ERROR.into())
}

async fn find(conn: &Connection, id: &str) -> Result<Option<OwnedObjectPath>, String> {
    let service = service(conn).await?;
    let (unlocked, locked): (Vec<OwnedObjectPath>, Vec<OwnedObjectPath>) = service
        .call("SearchItems", &(attributes(id),))
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    if !locked.is_empty() {
        return Err(KEYRING_ERROR.into());
    }
    if unlocked.len() > 1 {
        return Err("More than one desktop key matches this endpoint. Remove the duplicate in your keyring.".into());
    }
    Ok(unlocked.into_iter().next())
}

async fn open_session(conn: &Connection) -> Result<OwnedObjectPath, String> {
    let service = service(conn).await?;
    let (_output, path): (OwnedValue, OwnedObjectPath) = service
        .call("OpenSession", &("plain", Value::from("")))
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    if path.as_str() == "/" {
        return Err(KEYRING_ERROR.into());
    }
    Ok(path)
}

async fn close_session(conn: &Connection, path: &OwnedObjectPath) {
    if let Ok(proxy) = Proxy::new(conn, DEST, path.clone(), "org.freedesktop.Secret.Session").await
    {
        let _: Result<(), _> = proxy.call("Close", &()).await;
    }
}

pub async fn set(id: &str, url: &str, kind: &str, key: &str) -> Result<(), String> {
    if !valid_id(id) || url.len() > 2048 || !matches!(kind, "ollama" | "openai" | "anthropic") {
        return Err("Invalid AI endpoint reference.".into());
    }
    let key = key.trim();
    if key.is_empty() || key.len() > 8192 || key.contains('\0') {
        return Err("Enter an API key smaller than 8 KiB.".into());
    }
    let conn = Connection::session()
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    let service = service(&conn).await?;
    let collection: OwnedObjectPath = service
        .call("ReadAlias", &("default",))
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    if collection.as_str() == "/" {
        return Err(
            "No default desktop keyring is available. Create or unlock one, then retry.".into(),
        );
    }
    let session = open_session(&conn).await?;
    let result = async {
        let attrs = attributes(id);
        let properties: HashMap<&str, Value<'_>> = HashMap::from([
            (
                "org.freedesktop.Secret.Item.Label",
                Value::from("Symbiot AI endpoint"),
            ),
            ("org.freedesktop.Secret.Item.Attributes", Value::from(attrs)),
        ]);
        let payload = serde_json::to_vec(&BoundSecret {
            url: url.to_owned(),
            kind: kind.to_owned(),
            key: key.to_owned(),
        })
        .map_err(|_| "Could not prepare the API key for the desktop keyring.")?;
        let collection = Proxy::new(&conn, DEST, collection, COLLECTION_IFACE)
            .await
            .map_err(|_| KEYRING_ERROR.to_string())?;
        let (item, prompt): (OwnedObjectPath, OwnedObjectPath) = collection
            .call(
                "CreateItem",
                &(
                    properties,
                    (
                        session.clone(),
                        Vec::<u8>::new(),
                        payload,
                        "application/json",
                    ),
                    true,
                ),
            )
            .await
            .map_err(|_| KEYRING_ERROR.to_string())?;
        if item.as_str() == "/" || prompt.as_str() != "/" {
            return Err(KEYRING_ERROR.into());
        }
        Ok(())
    }
    .await;
    close_session(&conn, &session).await;
    result
}

pub async fn lookup(id: &str, url: &str, kind: &str) -> Result<Option<String>, String> {
    if !valid_id(id) {
        return Err("Invalid AI endpoint reference.".into());
    }
    let conn = Connection::session()
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    let Some(path) = find(&conn, id).await? else {
        return Ok(None);
    };
    let session = open_session(&conn).await?;
    let result = async {
        let item = Proxy::new(&conn, DEST, path, ITEM_IFACE)
            .await
            .map_err(|_| KEYRING_ERROR.to_string())?;
        let (secret_session, _params, bytes, _content_type): (
            OwnedObjectPath,
            Vec<u8>,
            Vec<u8>,
            String,
        ) = item
            .call("GetSecret", &(session.clone(),))
            .await
            .map_err(|_| KEYRING_ERROR.to_string())?;
        if secret_session != session || bytes.len() > 12_000 {
            return Err("The saved API key is invalid. Replace it in Settings.".into());
        }
        let secret: BoundSecret = serde_json::from_slice(&bytes)
            .map_err(|_| "The saved API key is invalid. Replace it in Settings.")?;
        Ok(Some(secret.key_for(url, kind)?))
    }
    .await;
    close_session(&conn, &session).await;
    result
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
    let conn = Connection::session()
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    let Some(path) = find(&conn, id).await? else {
        return Ok(());
    };
    let item = Proxy::new(&conn, DEST, path, ITEM_IFACE)
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    let prompt: OwnedObjectPath = item
        .call("Delete", &())
        .await
        .map_err(|_| KEYRING_ERROR.to_string())?;
    if prompt.as_str() != "/" {
        return Err(KEYRING_ERROR.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_and_bound_payloads_do_not_contain_credentials_in_attributes() {
        assert!(valid_id("4ba6c963-6a3a-44d7-a6f5-19fd3a8e91ba"));
        assert!(valid_id("imported/other"));
        assert!(!valid_id("bad\nreference"));
        assert!(!valid_id(""));
        let attrs = attributes("endpoint-1");
        assert_eq!(attrs["endpoint"], "endpoint-1");
        assert!(!format!("{attrs:?}").contains("test-api-key"));
        let payload = serde_json::to_vec(&BoundSecret {
            url: "https://openrouter.ai/api/v1".into(),
            kind: "openai".into(),
            key: "test-api-key".into(),
        })
        .unwrap();
        let decoded: BoundSecret = serde_json::from_slice(&payload).unwrap();
        assert!(serde_json::from_slice::<BoundSecret>(&payload)
            .unwrap()
            .key_for("https://elsewhere.example/v1", "openai")
            .is_err());
        assert!(serde_json::from_slice::<BoundSecret>(&payload)
            .unwrap()
            .key_for("https://openrouter.ai/api/v1", "anthropic")
            .is_err());
        assert_eq!(
            decoded
                .key_for("https://openrouter.ai/api/v1", "openai")
                .unwrap(),
            "test-api-key"
        );
    }
}
