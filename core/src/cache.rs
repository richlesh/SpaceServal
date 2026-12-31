//! Persistent checksum cache.
//!
//! Stores, per file path, the size, modified time (nanoseconds since the Unix
//! epoch) and the partial / full BLAKE3 hashes. An entry is only reused when
//! path, size and mtime all still match, so an edited file is re-hashed.
//! Every failure here is non-fatal: callers fall back to hashing.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

/// A cached hash record. `partial`/`full` are 32-byte BLAKE3 digests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cached {
    pub partial: Option<[u8; 32]>,
    pub full: Option<[u8; 32]>,
}

/// One pending write, flushed in a transaction by [`HashCache::flush`].
struct Pending {
    path: String,
    size: u64,
    mtime_ns: i64,
    partial: Option<[u8; 32]>,
    full: Option<[u8; 32]>,
}

pub struct HashCache {
    conn: Connection,
    pending: Vec<Pending>,
}

/// Default location: `<config dir>/glowingcat/spaceserval-hashes.sqlite`,
/// next to the app's settings file (`~/.config/glowingcat` on every OS, as the
/// settings file uses; falls back to the OS config dir).
pub fn default_path() -> Option<PathBuf> {
    let base = dirs::home_dir()
        .map(|h| h.join(".config"))
        .or_else(dirs::config_dir)?;
    Some(base.join("glowingcat").join("spaceserval-hashes.sqlite"))
}

impl HashCache {
    /// Open (creating if needed) the cache at `path`.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        Self::from_conn(Connection::open(path)?)
    }

    /// In-memory cache, for tests.
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::from_conn(Connection::open_in_memory()?)
    }

    fn from_conn(conn: Connection) -> rusqlite::Result<Self> {
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS files (
                path     TEXT PRIMARY KEY,
                size     INTEGER NOT NULL,
                mtime_ns INTEGER NOT NULL,
                partial  BLOB,
                full     BLOB
            ) WITHOUT ROWID;",
        )?;
        Ok(Self {
            conn,
            pending: Vec::new(),
        })
    }

    /// Look up `path`; returns hashes only if size and mtime still match.
    pub fn get(&self, path: &Path, size: u64, mtime_ns: i64) -> Option<Cached> {
        let key = path.to_string_lossy();
        type Row = (i64, i64, Option<Vec<u8>>, Option<Vec<u8>>);
        let row: Option<Row> = self
            .conn
            .query_row(
                "SELECT size, mtime_ns, partial, full FROM files WHERE path = ?1",
                params![key.as_ref()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .ok()
            .flatten();
        let (s, m, p, f) = row?;
        if s as u64 != size || m != mtime_ns {
            return None;
        }
        Some(Cached {
            partial: p.and_then(to_digest),
            full: f.and_then(to_digest),
        })
    }

    /// Queue a record (merged with any cached hashes of the same size+mtime
    /// at flush time). Call [`flush`](Self::flush) to persist.
    pub fn put(&mut self, path: &Path, size: u64, mtime_ns: i64, c: &Cached) {
        self.pending.push(Pending {
            path: path.to_string_lossy().into_owned(),
            size,
            mtime_ns,
            partial: c.partial,
            full: c.full,
        });
        if self.pending.len() >= 500 {
            self.flush();
        }
    }

    /// Write queued records in one transaction. Errors are logged and dropped.
    pub fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let pending = std::mem::take(&mut self.pending);
        let res: rusqlite::Result<()> = (|| {
            let tx = self.conn.transaction()?;
            {
                // COALESCE keeps an already-stored hash when the same
                // size+mtime is written with only the other hash.
                let mut st = tx.prepare(
                    "INSERT INTO files (path, size, mtime_ns, partial, full)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(path) DO UPDATE SET
                        partial = CASE WHEN size = excluded.size AND mtime_ns = excluded.mtime_ns
                                       THEN COALESCE(excluded.partial, partial) ELSE excluded.partial END,
                        full    = CASE WHEN size = excluded.size AND mtime_ns = excluded.mtime_ns
                                       THEN COALESCE(excluded.full, full) ELSE excluded.full END,
                        size = excluded.size, mtime_ns = excluded.mtime_ns",
                )?;
                for p in &pending {
                    st.execute(params![
                        p.path,
                        p.size as i64,
                        p.mtime_ns,
                        p.partial.as_ref().map(|d| d.as_slice()),
                        p.full.as_ref().map(|d| d.as_slice()),
                    ])?;
                }
            }
            tx.commit()
        })();
        if let Err(e) = res {
            tracing::warn!("hash cache write failed: {e}");
        }
    }

    /// Number of stored rows (for tests / diagnostics).
    pub fn len(&self) -> usize {
        self.conn
            .query_row("SELECT COUNT(*) FROM files", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Drop for HashCache {
    fn drop(&mut self) {
        self.flush();
    }
}

fn to_digest(v: Vec<u8>) -> Option<[u8; 32]> {
    v.try_into().ok()
}
