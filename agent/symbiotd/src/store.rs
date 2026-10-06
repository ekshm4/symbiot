//! Encrypted storage — `03-agent/01-runtime/encrypted-storage`, behaviours
//! 1, 2, 3, 4 and 8 (increment 0's subset: key, encryption, migrations, crash
//! safety).
//!
//! S6 established the engine choices this relies on: WAL, `synchronous=NORMAL`,
//! batched commits, and that the mandated ten-index set is the dominant cost
//! (`10-discovery/FEASIBILITY-SPIKES.md` §3.1 item 19). Its §7 also established
//! that a size cap cannot be enforced by `DELETE` alone, so
//! `auto_vacuum=INCREMENTAL` is set **at creation** here — it cannot be turned
//! on later without a full rewrite.

use rusqlite::{params, Connection};
use serde_json::Value;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Behaviour 1: a 256-bit random key.
pub const KEY_BYTES: usize = 32;

#[derive(Debug)]
pub enum StoreError {
    /// Behaviour 2: the key file is readable by more than its owner.
    KeyPermissions { path: PathBuf, mode: u32 },
    Io { path: PathBuf, source: io::Error },
    Db(String),
    /// Behaviour 4: a migration failed; startup aborts naming the number.
    Migration { number: u32, message: String },
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::KeyPermissions { path, mode } => write!(
                f,
                "storage key permissions too open: {} is {:04o}, must be 0600",
                path.display(), mode & 0o7777
            ),
            StoreError::Io { path, source } => write!(f, "{}: {source}", path.display()),
            StoreError::Db(m) => write!(f, "storage error: {m}"),
            StoreError::Migration { number, message } => {
                write!(f, "migration {number} failed: {message}")
            }
        }
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Db(e.to_string())
    }
}

/// One numbered migration. Behaviour 4: registered, run once, in order, inside
/// a transaction; a failure aborts startup with its number and error.
pub struct Migration {
    pub number: u32,
    pub name: &'static str,
    pub sql: &'static str,
}

/// The increment 0 schema. `events` carries the ten indexed fields
/// `storage-api.md` §4 mandates — S6 measured them as the dominant write cost,
/// which is a contract question (item 19) and not something to quietly drop here.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        number: 1,
        name: "events table",
        sql: "CREATE TABLE IF NOT EXISTS events(
                 id TEXT PRIMARY KEY, seq INTEGER NOT NULL, ts TEXT NOT NULL,
                 category TEXT NOT NULL, etype TEXT NOT NULL, module TEXT NOT NULL,
                 pname TEXT, pid INTEGER, dip TEXT, dnsname TEXT, fpath TEXT,
                 labtrain INTEGER, doc TEXT NOT NULL)",
    },
    Migration {
        number: 2,
        name: "mandated index set (storage-api.md §4)",
        sql: "CREATE INDEX IF NOT EXISTS i_ts ON events(ts);
              CREATE INDEX IF NOT EXISTS i_cat ON events(category);
              CREATE INDEX IF NOT EXISTS i_type ON events(etype);
              CREATE INDEX IF NOT EXISTS i_mod ON events(module);
              CREATE INDEX IF NOT EXISTS i_pname ON events(pname);
              CREATE INDEX IF NOT EXISTS i_pid ON events(pid);
              CREATE INDEX IF NOT EXISTS i_dip ON events(dip);
              CREATE INDEX IF NOT EXISTS i_dns ON events(dnsname);
              CREATE INDEX IF NOT EXISTS i_fpath ON events(fpath);
              CREATE INDEX IF NOT EXISTS i_lab ON events(labtrain)",
    },
];

/// Create or read the storage key.
///
/// Behaviour 1: 256 random bits at 0600 in a 0700 directory. Behaviour 2: a key
/// whose permissions are wider than 0600 means the Agent REFUSES to open
/// storage — a key anyone can read is not a key, and continuing would be
/// pretending the data is encrypted.
pub fn load_or_create_key(key_path: &Path) -> Result<String, StoreError> {
    if let Some(dir) = key_path.parent() {
        fs::create_dir_all(dir).map_err(|e| StoreError::Io {
            path: dir.to_path_buf(), source: e,
        })?;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }

    if key_path.exists() {
        let meta = fs::metadata(key_path).map_err(|e| StoreError::Io {
            path: key_path.to_path_buf(), source: e,
        })?;
        let mode = meta.permissions().mode();
        if mode & 0o077 != 0 {
            return Err(StoreError::KeyPermissions {
                path: key_path.to_path_buf(), mode,
            });
        }
        let hex = fs::read_to_string(key_path).map_err(|e| StoreError::Io {
            path: key_path.to_path_buf(), source: e,
        })?;
        return Ok(hex.trim().to_string());
    }

    // 256 bits from the OS. /dev/urandom keeps this dependency-free; a
    // userspace PRNG would be the wrong thing for a storage key.
    //
    // `read_exact` into a fixed buffer, and NEVER `fs::read`/`read_to_string`.
    // Those read to EOF, and a character device has no EOF: the earlier version
    // of this function called `fs::read("/dev/urandom").map(|v| v.take(32))`,
    // which grows a Vec until the machine is out of memory. It took this
    // laptop's desktop session down twice. The `.take(32)` reads as if it
    // bounds the work, which is why it survived being written and re-read — the
    // bound has to be on the READ, not on what comes back from it.
    use io::Read;
    let urandom = PathBuf::from("/dev/urandom");
    let mut f = fs::File::open(&urandom).map_err(|e| StoreError::Io {
        path: urandom.clone(), source: e,
    })?;
    let mut raw = [0u8; KEY_BYTES];
    f.read_exact(&mut raw).map_err(|e| StoreError::Io {
        path: urandom, source: e,
    })?;
    let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    debug_assert_eq!(hex.len(), KEY_BYTES * 2);

    fs::write(key_path, &hex).map_err(|e| StoreError::Io {
        path: key_path.to_path_buf(), source: e,
    })?;
    fs::set_permissions(key_path, fs::Permissions::from_mode(0o600)).map_err(|e| {
        StoreError::Io { path: key_path.to_path_buf(), source: e }
    })?;
    Ok(hex)
}

pub struct EventStore {
    conn: Connection,
}

impl EventStore {
    /// Open (creating if needed) the encrypted store.
    pub fn open(db: &Path, key_hex: &str) -> Result<Self, StoreError> {
        if let Some(dir) = db.parent() {
            fs::create_dir_all(dir).map_err(|e| StoreError::Io {
                path: dir.to_path_buf(), source: e,
            })?;
        }
        let fresh = !db.exists();
        let conn = Connection::open(db)?;
        // Must be the first statement on the connection.
        conn.pragma_update(None, "key", key_hex)?;
        if fresh {
            // S6 §7: auto_vacuum only takes effect before any table exists, and
            // enabling it later costs a full VACUUM. Setting it at creation is
            // free, so it is set here even though retention is a later
            // increment.
            conn.pragma_update(None, "auto_vacuum", 2i64)?;
        }
        conn.pragma_update(None, "journal_mode", "WAL")?;   // behaviour 8
        conn.pragma_update(None, "synchronous", "NORMAL")?; // S6 §4.3
        let me = Self { conn };
        me.migrate()?;
        Ok(me)
    }

    /// Behaviour 4: migrations run once, in order, each in a transaction.
    fn migrate(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations(
                 number INTEGER PRIMARY KEY, name TEXT NOT NULL, applied TEXT NOT NULL)",
        )?;
        for m in MIGRATIONS {
            let done: i64 = self.conn.query_row(
                "SELECT count(*) FROM schema_migrations WHERE number = ?1",
                params![m.number],
                |r| r.get(0),
            )?;
            if done > 0 {
                continue;
            }
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(m.sql).map_err(|e| StoreError::Migration {
                number: m.number, message: e.to_string(),
            })?;
            tx.execute(
                "INSERT INTO schema_migrations(number, name, applied)
                 VALUES(?1, ?2, datetime('now'))",
                params![m.number, m.name],
            )
            .map_err(|e| StoreError::Migration {
                number: m.number, message: e.to_string(),
            })?;
            tx.commit().map_err(|e| StoreError::Migration {
                number: m.number, message: e.to_string(),
            })?;
        }
        Ok(())
    }

    pub fn applied_migrations(&self) -> Result<Vec<u32>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT number FROM schema_migrations ORDER BY number")?;
        let rows = st.query_map([], |r| r.get::<_, i64>(0))?;
        Ok(rows.filter_map(Result::ok).map(|n| n as u32).collect())
    }

    /// The highest stored sequence, so the normalizer resumes across restarts
    /// (normalization behaviour 2).
    pub fn max_sequence(&self) -> Result<u64, StoreError> {
        let v: Option<i64> = self
            .conn
            .query_row("SELECT max(seq) FROM events", [], |r| r.get(0))?;
        Ok(v.unwrap_or(0) as u64)
    }

    /// Store a batch in one transaction (normalization behaviour 6's batching).
    pub fn insert_batch(&self, events: &[Value]) -> Result<usize, StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut st = tx.prepare_cached(
                "INSERT OR REPLACE INTO events
                 (id,seq,ts,category,etype,module,pname,pid,dip,dnsname,fpath,labtrain,doc)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            )?;
            for e in events {
                st.execute(params![
                    e["event"]["id"].as_str().unwrap_or(""),
                    e["event"]["sequence"].as_i64().unwrap_or(0),
                    e["@timestamp"].as_str().unwrap_or(""),
                    e["event"]["category"].as_str().unwrap_or(""),
                    e["event"]["type"].as_str().unwrap_or(""),
                    e["event"]["module"].as_str().unwrap_or(""),
                    e["process"]["name"].as_str(),
                    e["process"]["pid"].as_i64(),
                    e["destination"]["ip"].as_str(),
                    e["dns"]["question"]["name"].as_str(),
                    e["file"]["path"].as_str(),
                    e["symbiot"]["labels"]["training"].as_i64(),
                    serde_json::to_string(e).unwrap_or_default(),
                ])?;
            }
        }
        tx.commit()?;
        Ok(events.len())
    }

    /// `events.query` — newest first, capped at 1000 (tool-api.md §3).
    pub fn query(&self, limit: u64, after_sequence: u64) -> Result<Vec<Value>, StoreError> {
        let capped = limit.clamp(1, 1000) as i64;
        let mut st = self.conn.prepare_cached(
            "SELECT doc FROM events WHERE seq > ?1 ORDER BY seq DESC LIMIT ?2",
        )?;
        let rows = st.query_map(params![after_sequence as i64, capped], |r| {
            r.get::<_, String>(0)
        })?;
        Ok(rows
            .filter_map(Result::ok)
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect())
    }

    pub fn count(&self) -> Result<u64, StoreError> {
        let n: i64 = self
            .conn
            .query_row("SELECT count(*) FROM events", [], |r| r.get(0))?;
        Ok(n as u64)
    }

    /// Behaviour 8's check: the database opens cleanly with no corruption.
    pub fn integrity_ok(&self) -> Result<bool, StoreError> {
        let s: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        Ok(s == "ok")
    }
}
