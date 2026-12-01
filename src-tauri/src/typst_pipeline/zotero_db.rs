//! Opening Zotero's database for reading while Zotero is running.
//!
//! Zotero keeps its database in SQLite's write-ahead-log mode with an exclusive
//! lock. New and changed items go first into the log file beside the database
//! (`zotero.sqlite-wal`) and only reach the main file when Zotero checkpoints,
//! which it does when the computer goes idle or Zotero quits. The exclusive
//! lock keeps other programs from opening the database normally, and opening
//! it with `immutable=1` (which skips locking) reads the main file alone, so
//! items still in the log are missing.
//!
//! So when the log has content, the main file and the log are copied into a
//! private temporary folder and the copy is opened, which lets SQLite apply the
//! log. Nothing is ever written to Zotero's own files.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OpenFlags};

/// How many times to retry the copy when Zotero changes the database while it
/// is being copied.
const COPY_ATTEMPTS: usize = 3;

/// The size and modification time of one file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileStamp {
    mtime: SystemTime,
    size: u64,
}

impl FileStamp {
    fn of(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        Some(Self {
            mtime: meta.modified().ok()?,
            size: meta.len(),
        })
    }
}

/// The state of a SQLite database's files at one moment: the main file and its
/// write-ahead log. Two equal stamps mean the database's contents are the same,
/// so a stamp can key a cache of what was read from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DbStamp {
    main: FileStamp,
    wal: Option<FileStamp>,
}

impl DbStamp {
    /// True when the log holds changes not yet in the main file.
    fn has_wal_content(&self) -> bool {
        self.wal.is_some_and(|wal| wal.size > 0)
    }
}

/// The current stamp of the database at `db_path`, or `None` if the main file
/// can't be read.
pub fn db_stamp(db_path: &Path) -> Option<DbStamp> {
    Some(DbStamp {
        main: FileStamp::of(db_path)?,
        wal: FileStamp::of(&wal_path(db_path)),
    })
}

/// A read-only connection to a SQLite database. Holds the private copy, when
/// one was made, for as long as the connection is open; the copy is deleted
/// when this is dropped.
pub struct ReadOnlyDb {
    // Declared before `_copy` so the connection closes before the folder is
    // deleted.
    conn: Connection,
    _copy: Option<tempfile::TempDir>,
}

impl std::ops::Deref for ReadOnlyDb {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.conn
    }
}

/// Open the database at `db_path` for reading, including changes still in its
/// write-ahead log. Works while another program (Zotero) holds the database's
/// exclusive lock, and never writes to the database's own files.
pub fn open_read_only(db_path: &Path) -> Result<ReadOnlyDb, String> {
    if db_stamp(db_path).is_some_and(|s| s.has_wal_content()) {
        match open_private_copy(db_path) {
            Ok(db) => return Ok(db),
            Err(e) => {
                log::warn!("Reading the database without its unsaved changes; the copy failed: {e}")
            }
        }
    }
    Ok(ReadOnlyDb {
        conn: open_immutable(db_path)?,
        _copy: None,
    })
}

/// Open the main file as it is on disk, without locking and without its log.
fn open_immutable(db_path: &Path) -> Result<Connection, String> {
    let uri = format!("file:{}?immutable=1", db_path.to_string_lossy());
    Connection::open_with_flags(
        &uri,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| e.to_string())
}

/// Copy the main file and its log into a private temporary folder and open the
/// copy. The copy is kept only if the database's stamp is the same before and
/// after copying, so the two files belong together; otherwise it is retried.
fn open_private_copy(db_path: &Path) -> Result<ReadOnlyDb, String> {
    let mut last_error = String::from("the database kept changing while it was copied");
    for _ in 0..COPY_ATTEMPTS {
        let before = db_stamp(db_path);
        let dir = tempfile::Builder::new()
            .prefix("inkycap-db-read-")
            .tempdir()
            .map_err(|e| format!("Failed to create a temporary folder: {e}"))?;
        let copy = dir.path().join("database.sqlite");
        let copied = std::fs::copy(db_path, &copy)
            .and_then(|_| std::fs::copy(wal_path(db_path), wal_path(&copy)));
        if let Err(e) = copied {
            last_error = format!("Failed to copy the database: {e}");
            continue;
        }
        if before.is_none() || db_stamp(db_path) != before {
            continue;
        }
        // Read-write on the copy, because applying the log needs SQLite's
        // index file beside it; `query_only` then refuses any write.
        let opened = Connection::open_with_flags(
            &copy,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .and_then(|conn| {
            conn.pragma_update(None, "query_only", true)?;
            // Reading the schema makes SQLite apply the log now, so a damaged
            // copy fails here rather than in the caller's queries.
            conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))?;
            Ok(conn)
        });
        match opened {
            Ok(conn) => {
                return Ok(ReadOnlyDb {
                    conn,
                    _copy: Some(dir),
                })
            }
            Err(e) => last_error = format!("Failed to open the copy: {e}"),
        }
    }
    Err(last_error)
}

/// The write-ahead log beside a database: its path with `-wal` appended.
fn wal_path(db_path: &Path) -> PathBuf {
    let mut path = db_path.as_os_str().to_owned();
    path.push("-wal");
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database in write-ahead-log mode, held open with an exclusive lock
    /// the way Zotero holds it, with `committed` rows in the main file and
    /// `in_log` rows still only in the log.
    fn locked_database(path: &Path, committed: &[i64], in_log: &[i64]) -> Connection {
        let conn = Connection::open(path).unwrap();
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        conn.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
        conn.pragma_update(None, "locking_mode", "EXCLUSIVE")
            .unwrap();
        conn.execute("CREATE TABLE items (id INTEGER)", []).unwrap();
        for id in committed {
            conn.execute("INSERT INTO items VALUES (?)", [id]).unwrap();
        }
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .unwrap();
        for id in in_log {
            conn.execute("INSERT INTO items VALUES (?)", [id]).unwrap();
        }
        conn
    }

    fn ids(db: &ReadOnlyDb) -> Vec<i64> {
        let mut stmt = db.prepare("SELECT id FROM items ORDER BY id").unwrap();
        let rows = stmt.query_map([], |row| row.get(0)).unwrap();
        rows.map(|r| r.unwrap()).collect()
    }

    #[test]
    fn reads_rows_still_in_the_log_while_locked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zotero.sqlite");
        let _zotero = locked_database(&path, &[1], &[2]);

        assert!(db_stamp(&path).unwrap().has_wal_content());
        let db = open_read_only(&path).unwrap();
        assert_eq!(ids(&db), vec![1, 2]);
    }

    #[test]
    fn reads_the_main_file_directly_when_the_log_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zotero.sqlite");
        let _zotero = locked_database(&path, &[1, 2], &[]);

        let db = open_read_only(&path).unwrap();
        assert!(db._copy.is_none());
        assert_eq!(ids(&db), vec![1, 2]);
    }

    #[test]
    fn leaves_the_original_files_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zotero.sqlite");
        let _zotero = locked_database(&path, &[1], &[2]);
        let before = db_stamp(&path);

        drop(open_read_only(&path).unwrap());
        assert_eq!(db_stamp(&path), before);
    }

    #[test]
    fn stamp_changes_when_only_the_log_grows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zotero.sqlite");
        let zotero = locked_database(&path, &[1], &[]);
        let before = db_stamp(&path);

        zotero.execute("INSERT INTO items VALUES (2)", []).unwrap();
        assert_ne!(db_stamp(&path), before);
    }

    #[test]
    fn deletes_the_copy_when_closed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zotero.sqlite");
        let _zotero = locked_database(&path, &[1], &[2]);

        let db = open_read_only(&path).unwrap();
        let copy_dir = db._copy.as_ref().unwrap().path().to_path_buf();
        drop(db);
        assert!(!copy_dir.exists());
    }
}
