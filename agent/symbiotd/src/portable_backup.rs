//! Portable encrypted Agent-store backup and same-Agent restore rehearsal.
//! The portable copy uses a separately entered SQLCipher passphrase; restore
//! retains the destination's Agent identity and refuses cross-Agent copies.
use rusqlite::{params, Connection};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub const MAX_BACKUP_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const MIN_PASSPHRASE_CHARS: usize = 12;

fn validate_passphrase(passphrase: &str) -> Result<(), String> {
    if passphrase.chars().count() < MIN_PASSPHRASE_CHARS
        || passphrase.len() > 1024
        || passphrase.contains('\0')
    {
        return Err(format!("Portable passphrase must be {MIN_PASSPHRASE_CHARS}–1024 characters and contain no NUL byte"));
    }
    Ok(())
}
fn regular_file(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!(
            "{} must be a regular file, not a symlink or special file",
            path.display()
        ));
    }
    Ok(())
}
fn open_keyed(path: &Path, key: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| format!("Cannot open encrypted store: {e}"))?;
    conn.pragma_update(None, "key", key)
        .map_err(|e| format!("Cannot unlock encrypted store: {e}"))?;
    Ok(conn)
}
fn checkpoint(conn: &Connection) -> Result<(), String> {
    let (busy, _, _): (i64, i64, i64) = conn
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .map_err(|e| format!("Cannot checkpoint Agent database: {e}"))?;
    if busy != 0 {
        return Err("Agent database is busy; stop symbiotd and close other local database users before retrying".into());
    }
    Ok(())
}
fn validate_schema(conn: &Connection) -> Result<(), String> {
    let latest = crate::store::MIGRATIONS
        .last()
        .map(|migration| migration.number)
        .unwrap_or(0);
    let maximum: u32 = conn
        .query_row(
            "SELECT COALESCE(MAX(number),0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|_| "Database has no supported Symbiot migration table".to_string())?;
    if maximum > latest {
        return Err(format!(
            "Backup schema version {maximum} is newer than this Agent supports ({latest})"
        ));
    }
    for migration in crate::store::MIGRATIONS {
        let present: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM schema_migrations WHERE number=?1",
                [migration.number],
                |row| row.get(0),
            )
            .map_err(|e| format!("Cannot validate database schema: {e}"))?;
        if present != 1 {
            return Err(format!(
                "Backup is missing Agent database migration {} ({})",
                migration.number, migration.name
            ));
        }
    }
    Ok(())
}

fn identity(conn: &Connection) -> Result<String, String> {
    let value: String = conn
        .query_row(
            "SELECT v FROM module_kv WHERE ns='runtime' AND k='agent_id'",
            [],
            |r| r.get(0),
        )
        .map_err(|_| "Database is missing its persisted Agent identity".to_string())?;
    let parsed: serde_json::Value = serde_json::from_str(&value)
        .map_err(|_| "Database Agent identity is malformed".to_string())?;
    parsed
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .map(str::to_owned)
        .ok_or_else(|| "Database Agent identity is malformed".into())
}
fn integrity(conn: &Connection) -> Result<(), String> {
    let result: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| format!("Database integrity check failed: {e}"))?;
    if result != "ok" {
        return Err(format!("Database integrity check failed: {result}"));
    }
    Ok(())
}
fn attach(conn: &Connection, path: &Path, alias: &str, passphrase: &str) -> Result<(), String> {
    conn.execute(
        &format!("ATTACH DATABASE ?1 AS {alias} KEY ?2"),
        params![path.to_string_lossy(), passphrase],
    )
    .map(|_| ())
    .map_err(|e| format!("Cannot open portable backup: {e}"))
}

/// Export a stopped Agent database to a new passphrase-protected SQLCipher file.
pub fn create(db: &Path, key_hex: &str, output: &Path, passphrase: &str) -> Result<String, String> {
    validate_passphrase(passphrase)?;
    regular_file(db)?;
    let source_size = fs::metadata(db).map_err(|e| e.to_string())?.len();
    if source_size == 0 || source_size > MAX_BACKUP_BYTES {
        return Err("Agent database is empty or exceeds the 2 GiB backup limit".into());
    }
    let parent = output.parent().unwrap_or_else(|| Path::new("."));
    if !parent.is_dir() {
        return Err(format!("Backup folder {} does not exist", parent.display()));
    }
    use std::os::unix::fs::OpenOptionsExt;
    let reservation = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(output)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                format!("Refusing to overwrite existing backup {}", output.display())
            } else {
                format!("Cannot create backup {}: {e}", output.display())
            }
        })?;
    drop(reservation);
    let result = create_reserved(db, key_hex, output, passphrase);
    if result.is_err() {
        let _ = fs::remove_file(output);
    }
    result
}
fn create_reserved(
    db: &Path,
    key_hex: &str,
    output: &Path,
    passphrase: &str,
) -> Result<String, String> {
    let parent = output.parent().unwrap_or_else(|| Path::new("."));
    let conn = open_keyed(db, key_hex)?;
    integrity(&conn)?;
    validate_schema(&conn)?;
    let agent = identity(&conn)?;
    checkpoint(&conn)?;
    attach(&conn, output, "portable", passphrase)?;
    let _: Option<i64> = conn
        .query_row("SELECT sqlcipher_export('portable')", [], |r| r.get(0))
        .map_err(|e| format!("Cannot encrypt portable backup: {e}"))?;
    conn.execute_batch("DETACH DATABASE portable")
        .map_err(|e| format!("Cannot finalize portable backup: {e}"))?;
    let file = fs::File::open(output).map_err(|e| format!("Cannot open completed backup: {e}"))?;
    file.sync_all()
        .map_err(|e| format!("Cannot sync completed backup: {e}"))?;
    fs::File::open(parent)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| format!("Cannot sync backup folder: {e}"))?;
    regular_file(output)?;
    let size = fs::metadata(output).map_err(|e| e.to_string())?.len();
    if size == 0 || size > MAX_BACKUP_BYTES {
        return Err("Portable backup is empty or exceeds the 2 GiB limit".into());
    }
    let verify = open_keyed(output, passphrase)?;
    integrity(&verify)?;
    validate_schema(&verify)?;
    if identity(&verify)? != agent {
        return Err("Portable backup identity verification failed".into());
    }
    Ok(agent)
}

/// Restore only onto the same persisted Agent identity. Build and validate a
/// replacement first, then preserve the old database before an atomic rename.
pub fn restore(
    db: &Path,
    key_hex: &str,
    input: &Path,
    passphrase: &str,
) -> Result<PathBuf, String> {
    restore_with_hook(db, key_hex, input, passphrase, || Ok(()))
}
fn restore_with_hook(
    db: &Path,
    key_hex: &str,
    input: &Path,
    passphrase: &str,
    before_swap: impl FnOnce() -> Result<(), String>,
) -> Result<PathBuf, String> {
    validate_passphrase(passphrase)?;
    regular_file(db)?;
    regular_file(input)?;
    let size = fs::metadata(input).map_err(|e| e.to_string())?.len();
    if size == 0 || size > MAX_BACKUP_BYTES {
        return Err("Portable backup is empty or exceeds the 2 GiB limit".into());
    }
    let current = open_keyed(db, key_hex)?;
    integrity(&current)?;
    validate_schema(&current)?;
    let current_id = identity(&current)?;
    let portable = open_keyed(input, passphrase)?;
    integrity(&portable)?;
    validate_schema(&portable)?;
    let portable_id = identity(&portable)?;
    if portable_id != current_id {
        return Err("This backup belongs to a different Agent identity; restore was refused to prevent identity duplication".into());
    }
    drop(portable);
    checkpoint(&current).map_err(|e| format!("{e}; current data remains unchanged"))?;
    let _: String = current
        .query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))
        .map_err(|e| format!("Cannot finalize current database journal: {e}"))?;
    drop(current);

    let parent = db.parent().unwrap_or_else(|| Path::new("."));
    let stage = sibling(db, &format!("restore-{}.tmp", std::process::id()));
    let rollback = sibling(db, &format!("pre-restore-{}.db", timestamp()));
    if stage.exists() || rollback.exists() {
        return Err(
            "A restore staging or recovery file already exists; inspect it before retrying".into(),
        );
    }
    use std::os::unix::fs::OpenOptionsExt;
    let stage_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&stage)
        .map_err(|e| format!("Cannot reserve restore staging file: {e}"))?;
    drop(stage_file);
    let result = (|| {
        let target = open_keyed(&stage, key_hex)?;
        attach(&target, input, "portable", passphrase)?;
        target
            .query_row::<Option<i64>, _, _>("SELECT sqlcipher_export('main','portable')", [], |r| {
                r.get(0)
            })
            .map_err(|e| format!("Cannot stage restored database: {e}"))?;
        target
            .execute_batch("DETACH DATABASE portable")
            .map_err(|e| format!("Cannot finalize restored database: {e}"))?;
        integrity(&target)?;
        validate_schema(&target)?;
        if identity(&target)? != current_id {
            return Err("Restored Agent identity did not match the current installation".into());
        }
        let _: String = target
            .query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))
            .map_err(|e| format!("Cannot finalize restore journal: {e}"))?;
        drop(target);
        fs::set_permissions(&stage, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Cannot secure staged database: {e}"))?;
        fs::File::open(&stage)
            .and_then(|file| file.sync_all())
            .map_err(|e| format!("Cannot sync staged database: {e}"))?;
        fs::copy(db, &rollback).map_err(|e| format!("Cannot preserve current database: {e}"))?;
        fs::set_permissions(&rollback, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Cannot secure recovery copy: {e}"))?;
        fs::File::open(&rollback)
            .and_then(|file| file.sync_all())
            .map_err(|e| format!("Cannot sync recovery copy: {e}"))?;
        before_swap()?;
        fs::rename(&stage, db).map_err(|e| format!("Cannot atomically install restored database; current data remains at {} and its recovery copy is at {}: {e}", db.display(), rollback.display()))?;
        let dir = fs::File::open(parent)
            .map_err(|e| format!("Restore installed, but cannot sync its directory: {e}"))?;
        dir.sync_all()
            .map_err(|e| format!("Restore installed, but directory sync failed: {e}"))?;
        Ok(rollback.clone())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&stage);
    }
    result
}
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("events.db");
    path.with_file_name(format!(".{name}.{suffix}"))
}
fn timestamp() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}

/// Read the existing local SQLCipher key without creating a replacement key.
pub fn read_local_key(key_path: &Path) -> Result<String, String> {
    let meta = fs::symlink_metadata(&key_path).map_err(|e| {
        format!(
            "Cannot read local Agent key {}: {e}; restore requires the original key",
            key_path.display()
        )
    })?;
    if !meta.file_type().is_file() || meta.permissions().mode() & 0o777 != 0o600 {
        return Err(format!(
            "Local Agent key {} must be a regular file with mode 0600",
            key_path.display()
        ));
    }
    let key =
        fs::read_to_string(&key_path).map_err(|e| format!("Cannot read local Agent key: {e}"))?;
    let key = key.trim();
    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Local Agent key has an invalid format".into());
    }
    Ok(key.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::EventStore;

    fn seed(path: &Path, key: &str, agent: &str, marker: &str) {
        let store = EventStore::open(path, key).unwrap();
        store
            .module("runtime")
            .put("agent_id", &serde_json::json!(agent))
            .unwrap();
        store
            .module("test.backup")
            .put("marker", &serde_json::json!(marker))
            .unwrap();
    }

    #[test]
    fn portable_backup_authenticates_and_restores_only_to_same_agent() {
        let dir =
            std::env::temp_dir().join(format!("symbiot-portable-backup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let local_key = "ab".repeat(32);
        let source = dir.join("source.db");
        let portable = dir.join("portable.db");
        seed(&source, &local_key, "agent-1", "source-state");
        assert_eq!(
            create(&source, &local_key, &portable, "portable passphrase 2026").unwrap(),
            "agent-1"
        );
        assert_eq!(
            fs::metadata(&portable).unwrap().permissions().mode() & 0o777,
            0o600
        );

        let target = dir.join("target.db");
        seed(&target, &local_key, "agent-1", "pre-restore-state");
        assert!(restore(&target, &local_key, &portable, "incorrect passphrase").is_err());
        assert_eq!(
            EventStore::open(&target, &local_key)
                .unwrap()
                .module("test.backup")
                .get("marker")
                .unwrap()
                .unwrap(),
            "pre-restore-state"
        );

        let corrupt = dir.join("corrupt.db");
        fs::copy(&portable, &corrupt).unwrap();
        let mut bytes = fs::read(&corrupt).unwrap();
        let index = bytes.len() / 2;
        bytes[index] ^= 0x40;
        fs::write(&corrupt, bytes).unwrap();
        assert!(restore(&target, &local_key, &corrupt, "portable passphrase 2026").is_err());
        assert_eq!(
            EventStore::open(&target, &local_key)
                .unwrap()
                .module("test.backup")
                .get("marker")
                .unwrap()
                .unwrap(),
            "pre-restore-state"
        );

        let other_agent = dir.join("other-agent.db");
        seed(&other_agent, &local_key, "agent-2", "other-state");
        assert!(restore(
            &other_agent,
            &local_key,
            &portable,
            "portable passphrase 2026"
        )
        .unwrap_err()
        .contains("different Agent identity"));
        assert_eq!(
            EventStore::open(&other_agent, &local_key)
                .unwrap()
                .module("test.backup")
                .get("marker")
                .unwrap()
                .unwrap(),
            "other-state"
        );

        let interrupted = restore_with_hook(
            &target,
            &local_key,
            &portable,
            "portable passphrase 2026",
            || Err("simulated interruption before atomic swap".into()),
        );
        assert!(interrupted.unwrap_err().contains("simulated interruption"));
        assert_eq!(
            EventStore::open(&target, &local_key)
                .unwrap()
                .module("test.backup")
                .get("marker")
                .unwrap()
                .unwrap(),
            "pre-restore-state"
        );
        let recovery_copy = fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains("pre-restore"))
            })
            .expect("interrupted restore keeps a recovery copy");
        assert_eq!(
            EventStore::open(&recovery_copy, &local_key)
                .unwrap()
                .module("test.backup")
                .get("marker")
                .unwrap()
                .unwrap(),
            "pre-restore-state"
        );

        let rollback = restore(&target, &local_key, &portable, "portable passphrase 2026").unwrap();
        assert!(
            rollback.exists(),
            "pre-restore database must remain recoverable"
        );
        let restored = EventStore::open(&target, &local_key).unwrap();
        assert_eq!(
            restored.module("runtime").get("agent_id").unwrap().unwrap(),
            "agent-1"
        );
        assert_eq!(
            restored
                .module("test.backup")
                .get("marker")
                .unwrap()
                .unwrap(),
            "source-state"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_short_passphrases_and_missing_local_key() {
        assert!(validate_passphrase("short").is_err());
        let dir =
            std::env::temp_dir().join(format!("symbiot-backup-no-key-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let key_path = dir.join("storage.key");
        assert!(read_local_key(&key_path)
            .unwrap_err()
            .contains("requires the original key"));
        fs::write(&key_path, "ab".repeat(32)).unwrap();
        fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(read_local_key(&key_path).unwrap(), "ab".repeat(32));
        fs::set_permissions(&key_path, fs::Permissions::from_mode(0o640)).unwrap();
        assert!(read_local_key(&key_path).unwrap_err().contains("mode 0600"));
        let _ = fs::remove_dir_all(dir);
    }
}
