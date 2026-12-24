//! An app's own SQLite database, the one way: opened with the house pragmas, migrated by
//! `PRAGMA user_version`, used through one [`Db`] handle per process, backed up and restored
//! with SQLite's online backup.
//!
//! ```no_run
//! /// The schema, one entry per version: `MIGRATIONS[i]` takes the database from version `i`
//! /// to `i + 1`. Append only; never edit a shipped entry.
//! const MIGRATIONS: &[&str] = &[
//!     "CREATE TABLE tasks (id INTEGER PRIMARY KEY, user_id TEXT NOT NULL, title TEXT NOT NULL);",
//!     "ALTER TABLE tasks ADD COLUMN done_at TEXT;",
//! ];
//!
//! let conn = aba_kit::sqlite::open(std::path::Path::new("data/state.db"), MIGRATIONS)?;
//! # Ok::<(), anyhow::Error>(())
//! ```
//!
//! Every row of an app is keyed by the user id of [`crate::AbaUser`]. A server keeps its one
//! connection in a [`Db`], which runs the work on blocking threads and every write in an
//! `IMMEDIATE` transaction.
//!
//! - Open: [`open`] (creates and migrates), [`open_existing`] (for the `backup` and `restore`
//!   subcommands: no file is created, nothing is migrated).
//! - Use: [`Db`] in a server, [`read`] and [`write`] on a plain connection (a CLI that writes
//!   while the server runs), [`refuse_writes`] when the app runs without personal data.
//! - Copies: [`backup_to`] and [`restore_from`]; a checked copy before every schema upgrade;
//!   [`restore_over_damaged`] for the one case [`restore_from`] refuses, a damaged live database.
//! - Schema changes: one SQL step per version; a step that rebuilds a table starts with
//!   `PRAGMA foreign_keys = OFF;` and runs through [`with_foreign_keys_off`].

use std::{
    fs,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    thread,
    time::{Duration, SystemTime},
};

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior, backup::StepResult};

/// How many `<file>.pre-v<N>` copies (taken before a schema upgrade) are kept; the same number
/// of `<file>.pre-restore-<stamp>` copies (taken before a restore) is kept.
pub const KEEP_UPGRADE_BACKUPS: usize = 3;

/// How long a statement waits for another connection's lock (`busy_timeout`).
const BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// SQLite's side files of a database: not copies of their own.
const SIDE_FILES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// What a refusal of a damaged live database tells the operator: the way over it.
const REPLACE_DAMAGED: &str = "to restore over it anyway, keeping its files as they are, use \
    sqlite::restore_over_damaged (the subcommand: restore --from <file> --replace-damaged)";

/// Opens the database at `path`, creating it if needed, and brings it to the newest schema.
///
/// - Pragmas: a busy timeout of 10 seconds, `journal_mode = WAL`, `synchronous = NORMAL`,
///   `foreign_keys = ON`. WAL is checked: a database that cannot use it (an in-memory one, a
///   file system without shared memory such as a network share) is refused, because
///   `synchronous = NORMAL` is only safe in WAL and readers would block the writer.
/// - `migrations[i]` takes the database from schema version `i` to `i + 1`. Each one runs in
///   its own `IMMEDIATE` transaction together with its `PRAGMA user_version`, so a failed one
///   leaves the database at the version before it.
/// - A step whose first statement is `PRAGMA foreign_keys = OFF;` is a table rebuild (SQLite's
///   twelve steps for a table change): it runs through [`with_foreign_keys_off`], so dropping
///   the old table does not delete or orphan the rows that point at it. A step that sets
///   `PRAGMA foreign_keys` anywhere else is refused: SQLite ignores the pragma inside the
///   step's transaction.
/// - A database newer than `migrations` is refused: an old build must not write to it.
/// - Before an existing database is upgraded, a checked copy ([`backup_to`]) is written next
///   to it as `<file>.pre-v<new version>`, so the previous build can still start after a
///   rollback. The newest [`KEEP_UPGRADE_BACKUPS`] copies are kept, and always the one with the
///   oldest schema of this upgrade: when a later step fails and the server starts again and
///   again, the newer copies already hold the steps that worked. A failed copy, or one that
///   fails `quick_check`, stops the upgrade.
/// - Two programs may open the same old database at once: a step the other one has done
///   meanwhile is not run again.
pub fn open(path: &Path, migrations: &[&str]) -> Result<Connection> {
    let conn =
        Connection::open(path).with_context(|| format!("opening database {}", path.display()))?;
    configure(&conn, path)?;
    migrate(&conn, path, migrations).with_context(|| format!("migrating {}", path.display()))?;
    Ok(conn)
}

/// Opens the existing database at `path` with the house pragmas (WAL checked), but creates no
/// file and runs no migration: for the `backup` and `restore` subcommands, which may run with
/// a build older or newer than the database (a copy before a deploy is taken while the old
/// build still serves it). A file SQLite calls damaged ("not a database", "malformed") fails
/// with a message that names [`restore_over_damaged`].
pub fn open_existing(path: &Path) -> Result<Connection> {
    if !path.is_file() {
        bail!("there is no database at {}", path.display());
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_URI
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)
        .with_context(|| format!("opening database {}", path.display()))?;
    if let Err(error) = configure(&conn, path) {
        if is_damage(&error) {
            return Err(error.context(format!("{} is damaged; {REPLACE_DAMAGED}", path.display())));
        }
        return Err(error);
    }
    Ok(conn)
}

/// The house pragmas, with WAL checked by the mode the pragma answers.
fn configure(conn: &Connection, path: &Path) -> Result<()> {
    conn.busy_timeout(BUSY_TIMEOUT)?;
    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        bail!(
            "{} cannot use WAL (its journal mode stays {mode:?}): an in-memory database, or a \
             file system without shared memory such as a network share; put the database on a \
             local disk",
            path.display()
        );
    }
    conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
    Ok(())
}

/// The one connection of a server process, behind a mutex. Clone it into the app's state.
///
/// - [`Db::read`] runs a closure in a read transaction (one consistent state, even while
///   another process writes) with writes refused.
/// - [`Db::write`] runs a closure in an `IMMEDIATE` transaction: the write lock is taken first
///   (waiting up to the busy timeout for another writer), committed when the closure returns
///   `Ok` and rolled back when it returns `Err` or panics.
/// - [`Db::with`] hands over the connection itself, for what is neither (a backup, a restore).
///
/// Each runs on tokio's blocking threads; a panic in the closure reaches the caller as the same
/// panic. A connection left poisoned by such a panic is used on, and a transaction the closure
/// left open is rolled back first.
///
/// A second process that writes the same database while the server runs (a command-line
/// subcommand, a script) opens its own connection with [`open_existing`] (or [`open`]) and
/// uses the same helpers, [`write`] and [`read`]: SQLite's locks keep the two apart, and the
/// busy timeout makes each wait for the other's write instead of failing.
#[derive(Clone, Debug)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

impl Db {
    /// Wraps an opened connection, usually from [`open`].
    pub fn new(conn: Connection) -> Db {
        Db {
            conn: Arc::new(Mutex::new(conn)),
        }
    }

    /// [`open`] and [`Db::new`] in one.
    pub fn open(path: &Path, migrations: &[&str]) -> Result<Db> {
        open(path, migrations).map(Db::new)
    }

    /// The connection, on this thread: for start-up and tests. It blocks while a task uses the
    /// connection, so never call it from async code; use [`Db::with`] there.
    pub fn lock(&self) -> MutexGuard<'_, Connection> {
        lock(&self.conn)
    }

    /// Runs `f` with the connection on a blocking thread.
    pub async fn with<T, E, F>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut Connection) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: Send + 'static,
    {
        let conn = Arc::clone(&self.conn);
        match tokio::task::spawn_blocking(move || f(&mut lock(&conn))).await {
            Ok(outcome) => outcome,
            Err(error) => match error.try_into_panic() {
                Ok(panic) => std::panic::resume_unwind(panic),
                Err(error) => panic!("the database task did not finish: {error}"),
            },
        }
    }

    /// Runs `f` through [`read`] on a blocking thread.
    pub async fn read<T, E, F>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce(&Connection) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: From<rusqlite::Error> + Send + 'static,
    {
        self.with(move |conn| read(conn, f)).await
    }

    /// Runs `f` through [`write`] on a blocking thread.
    pub async fn write<T, E, F>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce(&Connection) -> Result<T, E> + Send + 'static,
        T: Send + 'static,
        E: From<rusqlite::Error> + Send + 'static,
    {
        self.with(move |conn| write(conn, f)).await
    }
}

/// Locks the connection; a poisoned lock (a task panicked while it held it) is taken over, and
/// a transaction left open on the connection is rolled back.
fn lock(conn: &Mutex<Connection>) -> MutexGuard<'_, Connection> {
    let guard = conn.lock().unwrap_or_else(|poisoned| {
        conn.clear_poison();
        tracing::warn!("a database task panicked earlier; the connection is used on");
        poisoned.into_inner()
    });
    if !guard.is_autocommit() {
        tracing::warn!("a transaction was left open on the database connection; rolled back");
        if let Err(error) = guard.execute_batch("ROLLBACK") {
            tracing::error!(%error, "cannot roll back the transaction left open");
        }
    }
    guard
}

/// Runs `f` in a read transaction (`BEGIN DEFERRED`, so several queries see one state) with
/// `PRAGMA query_only` on for its length: a write in `f` fails instead of slipping past
/// [`write`]'s `IMMEDIATE` transaction. The setting from before is put back afterwards, so a
/// connection that [`refuse_writes`] keeps refusing them.
pub fn read<T, E>(conn: &Connection, f: impl FnOnce(&Connection) -> Result<T, E>) -> Result<T, E>
where
    E: From<rusqlite::Error>,
{
    let _query_only = Flag::set(conn, "query_only", true)?;
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Deferred)?;
    let value = f(&tx)?;
    tx.commit()?;
    Ok(value)
}

/// Runs `f` in an `IMMEDIATE` transaction: the write lock is taken before `f` runs (waiting up
/// to the busy timeout while another connection or process writes), the transaction is
/// committed when `f` returns `Ok` and rolled back when it returns `Err` or panics.
pub fn write<T, E>(conn: &Connection, f: impl FnOnce(&Connection) -> Result<T, E>) -> Result<T, E>
where
    E: From<rusqlite::Error>,
{
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let value = f(&tx)?;
    tx.commit()?;
    Ok(value)
}

/// Makes `conn` refuse every write from now on (`PRAGMA query_only`, read back): the second
/// lock of an app that runs without personal data, behind routes that never reach the
/// database then. [`restore_from`] refuses such a connection too.
pub fn refuse_writes(conn: &Connection) -> Result<()> {
    conn.pragma_update(None, "query_only", true)?;
    let on: bool = conn.query_row("PRAGMA query_only", [], |r| r.get(0))?;
    if !on {
        bail!("PRAGMA query_only did not take effect; the connection would accept writes");
    }
    Ok(())
}

/// A boolean pragma set for a while; the value from before is put back when it is dropped,
/// also when the work in between returns early or panics.
struct Flag<'c> {
    conn: &'c Connection,
    name: &'static str,
    before: bool,
}

impl<'c> Flag<'c> {
    fn set(conn: &'c Connection, name: &'static str, value: bool) -> rusqlite::Result<Flag<'c>> {
        let before: bool = conn.query_row(&format!("PRAGMA {name}"), [], |r| r.get(0))?;
        conn.pragma_update(None, name, value)?;
        Ok(Flag { conn, name, before })
    }
}

impl Drop for Flag<'_> {
    fn drop(&mut self) {
        if let Err(error) = self.conn.pragma_update(None, self.name, self.before) {
            tracing::error!(%error, pragma = self.name, "cannot put the pragma back");
        }
    }
}

/// Runs `step` with foreign keys off, in an `IMMEDIATE` transaction, and runs
/// `PRAGMA foreign_key_check` before the commit: SQLite's twelve steps for a table change
/// (create the new table, copy the rows, drop the old one, rename the new one, recreate its
/// indexes, triggers and views). With foreign keys on, dropping the old table would delete
/// the rows that point at it (`ON DELETE CASCADE`) or fail.
///
/// A row that points nowhere after the step fails it, and nothing of the step is kept. Foreign
/// keys are back as they were afterwards. It cannot run inside a transaction (SQLite ignores
/// `PRAGMA foreign_keys` there), so it fails then. [`open`] runs a migration step through it
/// when the step starts with `PRAGMA foreign_keys = OFF;`.
pub fn with_foreign_keys_off<T>(
    conn: &Connection,
    step: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    if !conn.is_autocommit() {
        bail!(
            "a table rebuild cannot run inside a transaction: SQLite ignores PRAGMA foreign_keys there"
        );
    }
    let _foreign_keys = Flag::set(conn, "foreign_keys", false)?;
    let still_on: bool = conn.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    if still_on {
        bail!("PRAGMA foreign_keys = OFF did not take effect");
    }
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let value = step(&tx)?;
    if let Some(broken) = foreign_key_violations(&tx)? {
        bail!("{broken} after the step; nothing of it was kept");
    }
    tx.commit()?;
    Ok(value)
}

/// `PRAGMA foreign_key_check` in words: how many rows point nowhere, from which table to which
/// (never a value of a row). None when every row points somewhere.
fn foreign_key_violations(conn: &Connection) -> Result<Option<String>> {
    let rows: Vec<(String, String)> = conn
        .prepare("PRAGMA foreign_key_check")?
        .query_map([], |r| Ok((r.get(0)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut pairs: Vec<String> = rows
        .iter()
        .map(|(child, parent)| format!("{child} -> {parent}"))
        .collect();
    pairs.sort();
    pairs.dedup();
    Ok(Some(format!(
        "{} rows point nowhere ({})",
        rows.len(),
        pairs.join(", ")
    )))
}

/// The SQL without comments and whitespace, in lower case: what the two checks below look at.
fn squeezed(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut rest = sql;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("--") {
            rest = rest.find('\n').map_or("", |at| &rest[at..]);
        } else if let Some(body) = rest.strip_prefix("/*") {
            rest = body.find("*/").map_or("", |at| &body[at + 2..]);
        } else {
            if !c.is_whitespace() {
                out.extend(c.to_lowercase());
            }
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// Whether a migration step is a table rebuild: its first statement turns foreign keys off.
fn is_table_rebuild(sql: &str) -> bool {
    let squeezed = squeezed(sql);
    let first = squeezed.split(';').next().unwrap_or_default();
    matches!(
        first,
        "pragmaforeign_keys=off"
            | "pragmaforeign_keys=0"
            | "pragmaforeign_keys=false"
            | "pragmaforeign_keys=no"
    )
}

/// Whether a migration step sets `PRAGMA foreign_keys` anywhere.
fn sets_foreign_keys(sql: &str) -> bool {
    squeezed(sql).contains("pragmaforeign_keys")
}

/// The file name of `db`, for messages and for the names of its copies.
fn file_name(db: &Path) -> String {
    db.file_name().map_or_else(
        || "database".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// `path` with `suffix` appended to its file name: `state.db` and `-wal` give `state.db-wal`.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Whether something (a file, a folder, a link) is at `path`.
fn taken(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Removes `path` and its side files, as far as they are there.
fn remove_with_side_files(path: &Path) {
    let _ = fs::remove_file(path);
    for side in SIDE_FILES {
        let _ = fs::remove_file(with_suffix(path, side));
    }
}

/// `YYYYMMDDTHHMMSSZ` for `time` (UTC), as the copies' names carry it.
fn utc_stamp(time: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(time)
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// A free name next to `db` for a copy: `state.db.<label>-<UTC stamp>`, with `-1`, `-2`, ...
/// when two copies fall into the same second.
fn stamped_path(db: &Path, label: &str) -> PathBuf {
    free_name(db, label, &utc_stamp(SystemTime::now()))
}

/// `state.db.<label>-<stamp>`, with `-1`, `-2`, ... when that name, or that name with a side
/// file's suffix (`-wal`, `-shm`, `-journal`), is taken.
fn free_name(db: &Path, label: &str, stamp: &str) -> PathBuf {
    let name = file_name(db);
    let free = |path: &Path| {
        !taken(path)
            && SIDE_FILES
                .iter()
                .all(|side| !taken(&with_suffix(path, side)))
    };
    let mut candidate = db.with_file_name(format!("{name}.{label}-{stamp}"));
    let mut n = 1;
    while !free(&candidate) {
        candidate = db.with_file_name(format!("{name}.{label}-{stamp}-{n}"));
        n += 1;
    }
    candidate
}

/// The copy taken before upgrading `db` to schema `version`: `state.db.pre-v3`, or with a
/// timestamp when that name is taken (an earlier attempt, a restore and a second upgrade).
fn upgrade_backup_path(db: &Path, version: i64) -> PathBuf {
    let plain = db.with_file_name(format!("{}.pre-v{version}", file_name(db)));
    if !taken(&plain) {
        return plain;
    }
    stamped_path(db, &format!("pre-v{version}"))
}

/// Side files and unfinished copies (`.part`): not copies of their own.
fn is_side_file(name: &str) -> bool {
    name.ends_with(".part") || SIDE_FILES.iter().any(|side| name.ends_with(side))
}

/// Takes a checked copy of the database before a schema upgrade and keeps the newest
/// [`KEEP_UPGRADE_BACKUPS`] of them, and the [`way_back`] of this upgrade.
fn backup_before_upgrade(conn: &Connection, db: &Path, from: i64, to: i64) -> Result<()> {
    let target = upgrade_backup_path(db, to);
    let copy = backup_to(conn, &target).with_context(|| {
        format!(
            "backing up {} (schema {from}) before upgrading it to {to}; free some disk space \
             or take the copy by hand",
            file_name(db)
        )
    })?;
    tracing::info!(from, to, backup = %copy.path.display(), bytes = copy.bytes, "database backed up before the upgrade");
    prune_copies(db, "pre-v", way_back(db, to).as_deref());
    Ok(())
}

/// Of the copies taken before an upgrade to schema `to`, the one with the oldest schema (of
/// several, the newest). A step that worked stays when a later one fails, so after a restart
/// the next copy has a newer schema, which the previous build refuses.
fn way_back(db: &Path, to: i64) -> Option<PathBuf> {
    let label = format!("pre-v{to}");
    let plain = format!("{}.{label}", file_name(db));
    let stamped = format!("{plain}-");
    copies_of(db, &label)
        .into_iter()
        // The name of a `pre-v12` begins like a `pre-v1`.
        .filter(|copy| {
            let name = file_name(copy);
            name == plain || name.starts_with(&stamped)
        })
        .filter_map(|copy| {
            let schema = schema_version(&open_read_only(&copy).ok()?).ok()?;
            Some((schema, copy))
        })
        .min_by_key(|(schema, _)| *schema)
        .map(|(_, copy)| copy)
}

/// The `<file>.<label>*` copies next to `db`, the newest first.
fn copies_of(db: &Path, label: &str) -> Vec<PathBuf> {
    let Some(dir) = db.parent() else {
        return Vec::new();
    };
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let prefix = format!("{}.{label}", file_name(db));
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut copies: Vec<(SystemTime, PathBuf)> = entries
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.starts_with(&prefix) && !is_side_file(&name)
        })
        .filter_map(|e| {
            let modified = e.metadata().and_then(|m| m.modified()).ok()?;
            Some((modified, e.path()))
        })
        .collect();
    copies.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    copies.into_iter().map(|(_, path)| path).collect()
}

/// Deletes all but the newest [`KEEP_UPGRADE_BACKUPS`] `<file>.<label>*` copies next to `db`,
/// and never `kept`.
fn prune_copies(db: &Path, label: &str, kept: Option<&Path>) {
    for old in copies_of(db, label).into_iter().skip(KEEP_UPGRADE_BACKUPS) {
        if kept == Some(old.as_path()) {
            continue;
        }
        match fs::remove_file(&old) {
            Ok(()) => tracing::info!(path = %old.display(), "old copy removed"),
            Err(error) => tracing::warn!(path = %old.display(), %error, "cannot remove old copy"),
        }
        for side in SIDE_FILES {
            let _ = fs::remove_file(with_suffix(&old, side));
        }
    }
}

/// `PRAGMA user_version`: the schema version.
fn schema_version(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// What `PRAGMA quick_check` found when it did not answer `ok`: the database is damaged.
#[derive(Debug)]
struct Damaged {
    problems: usize,
    first: String,
}

impl std::fmt::Display for Damaged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "quick_check found {} problem(s), the first: {}",
            self.problems, self.first
        )
    }
}

impl std::error::Error for Damaged {}

/// Whether `error` says a database is damaged: `quick_check` found problems, or SQLite answered
/// "malformed" or "not a database".
fn is_damage(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause.is::<Damaged>()
            || cause
                .downcast_ref::<rusqlite::Error>()
                .and_then(rusqlite::Error::sqlite_error_code)
                .is_some_and(|code| {
                    matches!(
                        code,
                        rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase
                    )
                })
    })
}

/// `PRAGMA quick_check`: fails unless it answers exactly `ok`. The message names how many
/// problems there are and the first one (SQLite's words, which name pages and indexes, never a
/// value of a row).
fn quick_check(conn: &Connection) -> Result<()> {
    let found: Vec<String> = conn
        .prepare("PRAGMA quick_check")
        .and_then(|mut check| {
            check
                .query_map([], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()
        })
        .context("PRAGMA quick_check")?;
    if found != ["ok"] {
        return Err(Damaged {
            problems: found.len(),
            first: found.first().cloned().unwrap_or_else(|| "none".to_owned()),
        }
        .into());
    }
    Ok(())
}

/// Copies the main database of `from` into `to` with SQLite's online backup API, all pages in
/// one step: one read transaction on `from`, so the copy is one consistent state that includes
/// the rows still in its `-wal`, even while another process writes. A busy or locked step is
/// tried again a few times; each try already waits for the busy timeout of the connections.
/// When it fails, `to` is as it was (its write transaction is rolled back).
fn copy_pages(from: &Connection, to: &mut Connection) -> Result<()> {
    let backup = rusqlite::backup::Backup::new(from, to)?;
    let mut busy = 0;
    loop {
        match backup.step(-1)? {
            StepResult::Done => return Ok(()),
            StepResult::Busy | StepResult::Locked if busy < 3 => {
                busy += 1;
                thread::sleep(Duration::from_millis(100));
            }
            StepResult::Busy | StepResult::Locked => {
                bail!("the database stayed busy: another connection holds a lock on it")
            }
            _ => {}
        }
    }
}

/// What [`backup_to`] wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    /// The copy: one self-contained file.
    pub path: PathBuf,
    /// Its size in bytes.
    pub bytes: u64,
    /// Its schema version (`PRAGMA user_version`).
    pub schema: i64,
}

/// Writes a consistent copy of the database of `conn` to `target`, the one way every copy is
/// made (the `backup` subcommand, the copy before an upgrade, the copy before a restore):
///
/// - SQLite's online backup API, so the copy holds every committed row, also those still in the
///   `-wal`, and the database stays in use while it is taken.
/// - One self-contained file: the copy is switched to `journal_mode = DELETE`, so no `-wal` or
///   `-shm` belongs to it, and opening it later leaves none behind.
/// - `PRAGMA quick_check` on the copy; a copy that fails it is removed.
/// - Never overwrites: an existing `target` is an error. The copy is written as
///   `<target>.part` and only takes the name `target` once it is checked, so `target` is
///   never a half-written file. A missing folder is created.
pub fn backup_to(conn: &Connection, target: &Path) -> Result<Backup> {
    if taken(target) {
        bail!(
            "{} exists already; a backup never overwrites a file",
            target.display()
        );
    }
    if let Some(dir) = target.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(dir)
            .with_context(|| format!("creating the folder {}", dir.display()))?;
    }
    let part = with_suffix(target, ".part");
    remove_with_side_files(&part);
    let schema = match write_checked_copy(conn, &part) {
        Ok(schema) => schema,
        Err(error) => {
            remove_with_side_files(&part);
            return Err(error.context(format!(
                "backing up to {}; no copy was written",
                target.display()
            )));
        }
    };
    if let Err(error) = publish(&part, target) {
        remove_with_side_files(&part);
        return Err(error);
    }
    let bytes = fs::metadata(target)
        .with_context(|| format!("reading {}", target.display()))?
        .len();
    Ok(Backup {
        path: target.to_path_buf(),
        bytes,
        schema,
    })
}

/// The copy at `part`: pages copied, one file, checked. Returns its schema version.
fn write_checked_copy(conn: &Connection, part: &Path) -> Result<i64> {
    {
        let mut copy =
            Connection::open(part).with_context(|| format!("creating {}", part.display()))?;
        copy_pages(conn, &mut copy).context("copying the database")?;
    }
    // A fresh connection: the copied first page still says WAL, which this one reads.
    let copy = Connection::open(part).with_context(|| format!("opening {}", part.display()))?;
    let mode: String = copy.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))?;
    if !mode.eq_ignore_ascii_case("delete") {
        bail!("the copy's journal mode stays {mode:?}, not delete");
    }
    quick_check(&copy).context("checking the copy")?;
    let schema = schema_version(&copy)?;
    copy.close().map_err(|(_, error)| error)?;
    for side in SIDE_FILES {
        let file = with_suffix(part, side);
        if taken(&file) {
            bail!("{} is beside the copy", file.display());
        }
    }
    Ok(schema)
}

/// Gives the checked copy at `part` the name `target`, never over an existing file: a hard
/// link fails when `target` exists; a file system without hard links gets a rename after one
/// more look.
fn publish(part: &Path, target: &Path) -> Result<()> {
    let refused = || {
        anyhow::anyhow!(
            "{} appeared while the copy was taken; a backup never overwrites a file",
            target.display()
        )
    };
    match fs::hard_link(part, target) {
        Ok(()) => {
            if let Err(error) = fs::remove_file(part) {
                tracing::warn!(path = %part.display(), %error, "cannot remove the finished part file");
            }
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(refused()),
        Err(_) => {
            if taken(target) {
                return Err(refused());
            }
            fs::rename(part, target)
                .with_context(|| format!("moving the copy to {}", target.display()))?;
        }
    }
    sync_folder(target);
    Ok(())
}

/// Makes the new name of `file` durable (the folder's entry), where the system allows it.
#[cfg(unix)]
fn sync_folder(file: &Path) {
    let dir = file
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if let Err(error) = fs::File::open(dir).and_then(|dir| dir.sync_all()) {
        tracing::warn!(dir = %dir.display(), %error, "cannot sync the folder of the copy");
    }
}

#[cfg(not(unix))]
fn sync_folder(_file: &Path) {}

/// What [`restore_from`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restore {
    /// The schema version of the restored database (the source's).
    pub schema: i64,
    /// The copy of the live database taken just before, next to it: the way back.
    pub before: Backup,
}

/// What [`restore_from`] learned about its source.
struct Source {
    schema: i64,
    page_size: i64,
}

/// Replaces the database of `conn` by the copy at `source`, the one way every restore is done.
///
/// 1. The source is refused, and nothing changes, when it is not an SQLite file, is in WAL mode
///    (rows may sit in a `-wal` beside it: restore from a copy [`backup_to`] made), fails
///    `quick_check`, has no schema version, a newer one than `migrations` know, or another page
///    size than the live database. A connection that [`refuse_writes`] is refused too.
/// 2. A checked copy of the live database is written next to it first,
///    `<file>.pre-restore-<UTC stamp>` (with [`backup_to`], so the rows still in its `-wal` are
///    in it); the newest [`KEEP_UPGRADE_BACKUPS`] are kept. Without it, nothing is restored. A
///    damaged live database fails that copy's check, so it is refused, with a message that names
///    the way over it: [`restore_over_damaged`].
/// 3. The source is copied in through SQLite's backup API, in one write transaction, not as a
///    file copy: the live database keeps its `-wal` and `-shm` consistent and stays in WAL
///    mode, and another connection that has it open sees the restored state. When this step
///    fails (another writer holds the lock past the busy timeout), the live database is as it
///    was.
/// 4. `quick_check` and the schema version of the result. Should that fail, the copy from step
///    2 is put back the same way and the error says so.
///
/// An older schema is restored as it is; the next [`open`] migrates it (with its own
/// `.pre-v<N>` copy). Restore with the server stopped: a running server keeps its own idea of
/// what it last read.
pub fn restore_from(conn: &mut Connection, source: &Path, migrations: &[&str]) -> Result<Restore> {
    let db = match conn.path() {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => bail!("a restore needs a database file, not an in-memory database"),
    };
    let query_only: bool = conn.query_row("PRAGMA query_only", [], |r| r.get(0))?;
    if query_only {
        bail!("this connection refuses writes (refuse_writes); nothing was restored");
    }
    let found = check_source(source, migrations.len() as i64)
        .with_context(|| format!("{} is refused; nothing was restored", source.display()))?;
    let page_size: i64 = conn.query_row("PRAGMA page_size", [], |r| r.get(0))?;
    if found.page_size != page_size {
        bail!(
            "{} has pages of {} bytes, the live database {page_size}; nothing was restored",
            source.display(),
            found.page_size
        );
    }
    let before = match backup_to(conn, &stamped_path(&db, "pre-restore")) {
        Ok(copy) => copy,
        Err(error) if is_damage(&error) => {
            return Err(error.context(format!(
                "the live database {} is damaged: no checked copy of it can be kept, so nothing \
                 was restored; {REPLACE_DAMAGED}",
                file_name(&db)
            )));
        }
        Err(error) => {
            return Err(error.context(format!(
                "copying the live database {} before the restore; nothing was restored",
                file_name(&db)
            )));
        }
    };
    prune_copies(&db, "pre-restore-", None);
    {
        let from = open_read_only(source)?;
        copy_pages(&from, conn).with_context(|| {
            format!(
                "restoring from {}; the live database is as it was",
                source.display()
            )
        })?;
    }
    conn.flush_prepared_statement_cache();
    if let Err(error) = check_restored(conn, found.schema) {
        let put_back = open_read_only(&before.path).and_then(|from| copy_pages(&from, conn));
        return Err(match put_back {
            Ok(()) => error.context(format!(
                "the restored database failed its check; the database from before was put back \
                 from {}",
                before.path.display()
            )),
            Err(again) => error.context(format!(
                "the restored database failed its check, and putting back {} failed too \
                 ({again:#}): restore from that copy",
                before.path.display()
            )),
        });
    }
    tracing::info!(
        source = %source.display(),
        schema = found.schema,
        before = %before.path.display(),
        "database restored"
    );
    Ok(Restore {
        schema: found.schema,
        before,
    })
}

/// What [`restore_over_damaged`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamagedRestore {
    /// The schema version of the restored database (the source's).
    pub schema: i64,
    /// The damaged files as they were found, byte for byte, next to the database: first
    /// `<file>.damaged-<UTC stamp>`, then that name with `-wal`, `-shm` and `-journal` for each
    /// side file that was there. Not checked, by design, and never removed by aba-kit.
    pub kept: Vec<PathBuf>,
}

/// Restores the copy at `source` over the damaged database at `path`: the one case
/// [`restore_from`] refuses, because its checked copy of the live database fails `quick_check`.
/// An explicit opt-in (the subcommand's `--replace-damaged`), run with the app stopped. It works
/// on the path, not on a connection, so it also works when the file no longer opens; it never
/// opens the damaged database, so nothing of it is changed (a closing connection would fold its
/// `-wal` into it). It does not check that the database is damaged: on a sound one it works the
/// same, but [`restore_from`] is the way there, because its copy is checked.
///
/// 1. The source is checked as by [`restore_from`] (an SQLite file, not in WAL mode, passes
///    `quick_check`, a schema version this build knows); refused, nothing changes.
/// 2. The source is copied through SQLite's backup API into a fresh file next to the database,
///    `<file>.restore.part`, which must pass `quick_check` and carry the source's schema version.
/// 3. The live files are kept as found: byte copies of the database file and of its `-wal`,
///    `-shm` and `-journal` where they are there, as `<file>.damaged-<UTC stamp>` plus the side
///    file's suffix, flushed to disk. Never over an existing file: the name gets `-1`, `-2`, ...
///    when it or one of its side files' names is taken, and each copy is created new.
/// 4. The move: the live side files are set aside (`<file>.replaced-wal`, ...), the fresh file
///    takes the database's name in one rename, and what was set aside is removed, so no old
///    `-wal` is ever replayed into the restored file. When a step of the move fails (on Windows:
///    the app still has the files open), what was set aside is put back and the error says so.
/// 5. The database is opened with the house pragmas (WAL) and must pass `quick_check`.
///
/// When step 1, 2 or 3 fails, the live files are untouched and nothing of the attempt stays
/// behind (the copies of step 3 are removed again). From step 4 on, the copies of step 3 stay,
/// and the error names them.
pub fn restore_over_damaged(
    path: &Path,
    source: &Path,
    migrations: &[&str],
) -> Result<DamagedRestore> {
    if !path.is_file() {
        bail!(
            "there is no database at {}; nothing was restored",
            path.display()
        );
    }
    let found = check_source(source, migrations.len() as i64)
        .with_context(|| format!("{} is refused; nothing was restored", source.display()))?;
    let untouched = |error: anyhow::Error| {
        error.context(format!(
            "the files of {} are untouched; nothing was restored",
            file_name(path)
        ))
    };
    let part = with_suffix(path, ".restore.part");
    remove_with_side_files(&part);
    if let Err(error) = write_restored(source, &part, found.schema) {
        remove_with_side_files(&part);
        return Err(untouched(error.context(format!(
            "restoring {} into {}",
            source.display(),
            part.display()
        ))));
    }
    let kept = match keep_as_found(path) {
        Ok(kept) => kept,
        Err(error) => {
            remove_with_side_files(&part);
            return Err(untouched(
                error.context("keeping the damaged files as they were found"),
            ));
        }
    };
    let kept_at = kept[0].display().to_string();
    if let Err(error) = swap_in(&part, path) {
        remove_with_side_files(&part);
        return Err(error.context(format!(
            "putting the restored file in the place of {}; the damaged files as found are kept \
             at {kept_at} (and its side files)",
            file_name(path)
        )));
    }
    let checked = open_existing(path).and_then(|conn| check_restored(&conn, found.schema));
    if let Err(error) = checked {
        return Err(error.context(format!(
            "the restored database {} fails its check after the move; the damaged files as \
             found are kept at {kept_at} (and its side files)",
            file_name(path)
        )));
    }
    tracing::warn!(
        source = %source.display(),
        schema = found.schema,
        kept = %kept_at,
        "damaged database replaced by a restore; its files are kept as found"
    );
    Ok(DamagedRestore {
        schema: found.schema,
        kept,
    })
}

/// The source copied into the fresh file at `part` through SQLite's backup API, then checked:
/// `quick_check`, the source's schema version, nothing beside it.
fn write_restored(source: &Path, part: &Path, schema: i64) -> Result<()> {
    {
        let from = open_read_only(source)?;
        let mut fresh =
            Connection::open(part).with_context(|| format!("creating {}", part.display()))?;
        copy_pages(&from, &mut fresh).context("copying the source")?;
    }
    check_restored(&open_read_only(part)?, schema).context("checking the restored file")?;
    for side in SIDE_FILES {
        let file = with_suffix(part, side);
        if taken(&file) {
            bail!("{} is beside the restored file", file.display());
        }
    }
    Ok(())
}

/// Byte copies of the live files of `db` (the file, then each side file that is there) under a
/// free `<file>.damaged-<UTC stamp>` name, flushed to disk. When one fails, the copies made so
/// far are removed again.
fn keep_as_found(db: &Path) -> Result<Vec<PathBuf>> {
    let stem = stamped_path(db, "damaged");
    let mut kept = Vec::new();
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let live = with_suffix(db, suffix);
        if !suffix.is_empty() && !taken(&live) {
            continue;
        }
        let copy = with_suffix(&stem, suffix);
        if let Err(error) = copy_bytes(&live, &copy) {
            for done in &kept {
                let _ = fs::remove_file(done);
            }
            return Err(error);
        }
        kept.push(copy);
    }
    sync_folder(&stem);
    Ok(kept)
}

/// Copies the bytes of `from` into the new file `to` and flushes it; never over an existing
/// file. A copy that fails half way is removed.
fn copy_bytes(from: &Path, to: &Path) -> Result<()> {
    let mut source = fs::File::open(from).with_context(|| format!("reading {}", from.display()))?;
    let mut target = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .with_context(|| format!("creating {} (a copy never overwrites a file)", to.display()))?;
    if let Err(error) = std::io::copy(&mut source, &mut target).and_then(|_| target.sync_all()) {
        drop(target);
        let _ = fs::remove_file(to);
        return Err(anyhow::Error::from(error).context(format!(
            "copying {} to {}",
            from.display(),
            to.display()
        )));
    }
    Ok(())
}

/// Puts the fresh file at `part` in the place of the database `db`: the live side files are set
/// aside as `<file>.replaced-wal`, ..., the fresh file takes the name in one rename, then what
/// was set aside is removed. When a step fails, what was set aside is put back.
fn swap_in(part: &Path, db: &Path) -> Result<()> {
    let aside = with_suffix(db, ".replaced");
    for side in SIDE_FILES {
        let _ = fs::remove_file(with_suffix(&aside, side));
    }
    let mut set_aside = Vec::new();
    // The -shm first: SQLite rebuilds it from the -wal, so a stop right after it loses nothing.
    let moved = ["-shm", "-journal", "-wal"]
        .into_iter()
        .try_for_each(|side| {
            let live = with_suffix(db, side);
            if !taken(&live) {
                return Ok(());
            }
            fs::rename(&live, with_suffix(&aside, side)).with_context(|| {
                format!("setting {} aside (does the app still run?)", live.display())
            })?;
            set_aside.push(side);
            Ok(())
        })
        .and_then(|()| {
            fs::rename(part, db).with_context(|| {
                format!(
                    "moving {} to {} (does the app still run?)",
                    part.display(),
                    db.display()
                )
            })
        });
    let Err(error) = moved else {
        for side in set_aside {
            let old = with_suffix(&aside, side);
            if let Err(error) = fs::remove_file(&old) {
                tracing::warn!(path = %old.display(), %error, "cannot remove a side file set aside");
            }
        }
        sync_folder(db);
        return Ok(());
    };
    let stuck: Vec<String> = set_aside
        .iter()
        .rev()
        .filter_map(|side| {
            let old = with_suffix(&aside, side);
            fs::rename(&old, with_suffix(db, side))
                .err()
                .map(|again| format!("{}: {again}", old.display()))
        })
        .collect();
    if stuck.is_empty() {
        Err(error.context("the live files are as they were"))
    } else {
        Err(error.context(format!(
            "putting the side files set aside back failed too ({}): move them back by hand",
            stuck.join("; ")
        )))
    }
}

/// A read-only connection that creates nothing beside the file.
fn open_read_only(path: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_URI
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Connection::open_with_flags(path, flags).with_context(|| format!("opening {}", path.display()))
}

/// The checks of a restore's source, before anything is touched.
fn check_source(source: &Path, newest: i64) -> Result<Source> {
    let mut header = [0_u8; 100];
    let read = fs::File::open(source).and_then(|mut file| file.read_exact(&mut header));
    match read {
        Ok(()) if header.starts_with(b"SQLite format 3\0") => {}
        Ok(()) => bail!("it is not an SQLite database"),
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
            bail!("it is not an SQLite database (shorter than its header)")
        }
        Err(error) => return Err(anyhow::Error::from(error).context("reading it")),
    }
    // Bytes 18 and 19 of the header: 2 means WAL.
    if header[18] == 2 || header[19] == 2 {
        bail!(
            "it is in WAL mode, so rows may sit in a -wal beside it: restore from a copy made by \
             `backup --to`, or first run PRAGMA journal_mode = DELETE on it with sqlite3 (with \
             its -wal beside it)"
        );
    }
    let from = open_read_only(source)?;
    quick_check(&from)?;
    let schema = schema_version(&from)?;
    if schema > newest {
        bail!(
            "it has schema version {schema}, newer than this build ({newest}); restore it with \
             a newer build"
        );
    }
    if schema < 0 || (schema == 0 && newest > 0) {
        bail!("it has no schema version of this app (user_version {schema})");
    }
    let page_size: i64 = from.query_row("PRAGMA page_size", [], |r| r.get(0))?;
    Ok(Source { schema, page_size })
}

/// The checks after a restore: `quick_check`, and the source's schema version.
fn check_restored(conn: &Connection, schema: i64) -> Result<()> {
    quick_check(conn)?;
    let now = schema_version(conn)?;
    if now != schema {
        bail!("schema version {now} after the restore, the source has {schema}");
    }
    Ok(())
}

fn migrate(conn: &Connection, path: &Path, migrations: &[&str]) -> Result<()> {
    let newest = migrations.len() as i64;
    let version = schema_version(conn)?;
    if version > newest {
        bail!(
            "{} has schema version {version}, newer than this build ({newest}); \
             run a newer build or restore a backup",
            file_name(path)
        );
    }
    if version < 0 {
        bail!("{} has the schema version {version}", file_name(path));
    }
    // A fresh file (version 0) has nothing to lose; an existing one is copied first.
    if version > 0 && version < newest {
        backup_before_upgrade(conn, path, version, newest)?;
    }
    for (i, sql) in migrations.iter().enumerate().skip(version as usize) {
        let number = i + 1;
        let step = |conn: &Connection| -> Result<bool> {
            // Asked again under the write lock: another program that opened the database at the
            // same time may have done this step since the version was read above.
            if schema_version(conn)? >= number as i64 {
                return Ok(false);
            }
            conn.execute_batch(sql)
                .with_context(|| format!("migration {number}"))?;
            conn.execute_batch(&format!("PRAGMA user_version = {number}"))?;
            Ok(true)
        };
        let done = if is_table_rebuild(sql) {
            with_foreign_keys_off(conn, step)
                .with_context(|| format!("migration {number} (a table rebuild)"))?
        } else if sets_foreign_keys(sql) {
            bail!(
                "migration {number} sets PRAGMA foreign_keys inside its transaction, where SQLite \
                 ignores it; a table rebuild starts with PRAGMA foreign_keys = OFF;"
            );
        } else {
            write(conn, step)?
        };
        if done {
            tracing::info!(version = number, db = %file_name(path), "database migrated");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{Instant, UNIX_EPOCH};

    use super::*;

    const MIGRATIONS: &[&str] = &[
        "CREATE TABLE settings (user_id TEXT PRIMARY KEY, data TEXT NOT NULL);
         CREATE TABLE plans (id INTEGER PRIMARY KEY AUTOINCREMENT, user_id TEXT NOT NULL);
         CREATE TABLE plan_checks (
           plan_id INTEGER NOT NULL REFERENCES plans(id) ON DELETE CASCADE,
           path    TEXT NOT NULL,
           PRIMARY KEY (plan_id, path)
         );",
        "ALTER TABLE plan_checks ADD COLUMN mark TEXT NOT NULL DEFAULT 'bought';",
        "ALTER TABLE plans ADD COLUMN version INTEGER NOT NULL DEFAULT 0;",
    ];

    fn version_of(path: &Path) -> i64 {
        Connection::open(path)
            .unwrap()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap()
    }

    fn pragma<T: rusqlite::types::FromSql>(conn: &Connection, name: &str) -> T {
        conn.query_row(&format!("PRAGMA {name}"), [], |r| r.get(0))
            .unwrap()
    }

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    /// The rows of `table` in the file at `path`, read without changing anything there.
    fn count_at(path: &Path, table: &str) -> i64 {
        count(&open_read_only(path).unwrap(), table)
    }

    /// The user ids in `settings`, in order.
    fn users(conn: &Connection) -> Vec<String> {
        conn.prepare("SELECT user_id FROM settings ORDER BY user_id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    fn add_users(conn: &Connection, prefix: &str, n: usize) {
        for i in 0..n {
            conn.execute(
                "INSERT INTO settings (user_id, data) VALUES (?1, '{\"people\": 2}')",
                [format!("{prefix}-{i:02}")],
            )
            .unwrap();
        }
    }

    /// A database with `checkpointed` users in its main file and `in_wal` more that sit only in
    /// its `-wal`, with the connection that wrote them (still open, never checkpointing).
    fn wal_database(path: &Path, checkpointed: usize, in_wal: usize) -> Connection {
        {
            let conn = open(path, MIGRATIONS).unwrap();
            add_users(&conn, "old", checkpointed);
        } // The last connection to close checkpoints the -wal into the file.
        let conn = open(path, MIGRATIONS).unwrap();
        conn.execute_batch("PRAGMA wal_autocheckpoint = 0").unwrap();
        add_users(&conn, "new", in_wal);
        conn
    }

    fn side_files_of(path: &Path) -> Vec<String> {
        ["-wal", "-shm", "-journal", ".part"]
            .into_iter()
            .filter(|side| taken(&with_suffix(path, side)))
            .map(str::to_owned)
            .collect()
    }

    /// Overwrites the second page of the file with garbage.
    fn corrupt(path: &Path) {
        let mut bytes = fs::read(path).unwrap();
        assert!(bytes.len() >= 8192, "a second page to break");
        bytes[4096..8192].fill(0x5a);
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn migrates_once_and_reopens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let conn = open(&path, MIGRATIONS).unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), 3);
        conn.execute("INSERT INTO settings VALUES ('aba', '{}')", [])
            .unwrap();
        drop(conn);
        let conn = open(&path, MIGRATIONS).unwrap();
        let user: String = conn
            .query_row("SELECT user_id FROM settings", [], |r| r.get(0))
            .unwrap();
        assert_eq!(user, "aba");
        // The newest column is there.
        conn.execute("INSERT INTO plans (user_id, version) VALUES ('aba', 7)", [])
            .unwrap();
    }

    #[test]
    fn the_house_pragmas_are_set() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open(&dir.path().join("state.db"), MIGRATIONS).unwrap();
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<i64>(&conn, "synchronous"), 1, "NORMAL");
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1);
        assert_eq!(pragma::<i64>(&conn, "busy_timeout"), 10_000);
        // foreign_keys is on for real: a check of a plan that does not exist is refused.
        let orphan = conn.execute(
            "INSERT INTO plan_checks (plan_id, path) VALUES (99, 'x')",
            [],
        );
        assert!(orphan.is_err());
    }

    /// The WAL check: an in-memory database answers `memory` to `journal_mode = WAL`.
    #[test]
    fn a_database_that_cannot_use_wal_is_refused() {
        let error = open(Path::new(":memory:"), MIGRATIONS).unwrap_err();
        assert!(
            format!("{error:#}").contains("cannot use WAL (its journal mode stays \"memory\")"),
            "{error:#}"
        );
    }

    #[test]
    fn open_existing_creates_nothing_and_migrates_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let error = open_existing(&path).unwrap_err();
        assert!(format!("{error:#}").contains("there is no database at"));
        assert!(!taken(&path));
        drop(open(&path, &MIGRATIONS[..1]).unwrap());
        let conn = open_existing(&path).unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), 1, "not migrated");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<i64>(&conn, "busy_timeout"), 10_000);
    }

    #[test]
    fn refuses_a_newer_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA user_version = 999")
            .unwrap();
        let error = open(&path, MIGRATIONS).unwrap_err();
        assert!(format!("{error:#}").contains("newer than this build"));
        assert_eq!(version_of(&path), 999, "untouched");
    }

    #[test]
    fn a_failed_migration_leaves_the_version_before_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let broken = [
            MIGRATIONS[0],
            "CREATE TABLE half (id INTEGER); THIS IS NOT SQL;",
        ];
        let error = open(&path, &broken).unwrap_err();
        assert!(format!("{error:#}").contains("migration 2"), "{error:#}");
        assert_eq!(version_of(&path), 1);
        // Nothing of the failed step stays behind, so the fixed build starts cleanly.
        let conn = open(&path, MIGRATIONS).unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), 3);
        let half: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'half'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(half, 0);
    }

    /// A state.db at `version`, as an older build left it.
    fn create_at(path: &Path, version: usize) {
        let conn = Connection::open(path).unwrap();
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
            .unwrap();
        for sql in &MIGRATIONS[..version] {
            conn.execute_batch(sql).unwrap();
        }
        conn.execute_batch(&format!("PRAGMA user_version = {version}"))
            .unwrap();
        conn.execute(
            "INSERT INTO settings (user_id, data) VALUES ('default', '{\"people\": 5}')",
            [],
        )
        .unwrap();
    }

    fn copies(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .filter(|e| {
                let name = e
                    .as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .into_owned();
                name.starts_with("state.db.pre-v") && !is_side_file(&name)
            })
            .count()
    }

    /// An upgrade in place first takes a copy the previous build can start from.
    #[test]
    fn an_upgrade_backs_up_first_and_keeps_three() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        create_at(&path, 2);
        let conn = open(&path, MIGRATIONS).unwrap();
        assert_eq!(version_of(&path), 3);
        let data: String = conn
            .query_row("SELECT data FROM settings", [], |r| r.get(0))
            .unwrap();
        assert!(data.contains('5'), "the data came along");
        drop(conn);
        let backup = dir.path().join("state.db.pre-v3");
        assert!(backup.is_file());
        assert_eq!(version_of(&backup), 2, "the copy is the old schema");
        let old = Connection::open(&backup).unwrap();
        let data: String = old
            .query_row("SELECT data FROM settings", [], |r| r.get(0))
            .unwrap();
        assert!(data.contains('5'));
        drop(old);
        assert!(side_files_of(&backup).is_empty(), "the copy is one file");
        // Opening the current schema again takes no copy.
        open(&path, MIGRATIONS).unwrap();
        assert_eq!(copies(dir.path()), 1);
        // A fresh file needs none.
        let fresh = tempfile::tempdir().unwrap();
        open(&fresh.path().join("state.db"), MIGRATIONS).unwrap();
        assert_eq!(copies(fresh.path()), 0);
        // Repeated upgrades (restores): the newest three are kept.
        for _ in 0..4 {
            drop(Connection::open(&path).unwrap());
            fs::remove_file(&path).unwrap();
            let _ = fs::remove_file(dir.path().join("state.db-wal"));
            let _ = fs::remove_file(dir.path().join("state.db-shm"));
            create_at(&path, 1);
            thread::sleep(Duration::from_millis(30));
            open(&path, MIGRATIONS).unwrap();
        }
        assert_eq!(copies(dir.path()), KEEP_UPGRADE_BACKUPS);
    }

    /// The first of two steps works and the second fails, and the server is started again and
    /// again: the copy the previous build can start from stays, and the number of copies does
    /// not grow.
    #[test]
    fn a_failing_upgrade_that_restarts_keeps_the_way_back() {
        const BROKEN: &[&str] = &[
            MIGRATIONS[0],
            MIGRATIONS[1],
            "INSERT INTO nowhere VALUES (1);",
        ];
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        create_at(&path, 1);
        // A copy for another version whose name begins alike (schema 0) is not of this upgrade.
        Connection::open(dir.path().join("state.db.pre-v30"))
            .unwrap()
            .execute_batch("CREATE TABLE other (id INTEGER);")
            .unwrap();
        for start in 1..=6 {
            thread::sleep(Duration::from_millis(30));
            let error = open(&path, BROKEN).unwrap_err();
            assert!(format!("{error:#}").contains("migration 3"), "{error:#}");
            assert_eq!(version_of(&path), 2, "the first step stays");
            assert!(copies(dir.path()) <= KEEP_UPGRADE_BACKUPS + 1, "{start}");
        }
        let way_back = dir.path().join("state.db.pre-v3");
        assert!(way_back.is_file(), "the first copy is still there");
        assert_eq!(version_of(&way_back), 1, "the schema from before");
        assert_eq!(copies(dir.path()), KEEP_UPGRADE_BACKUPS + 1);
        // The previous build starts on it, with its data.
        let old = open(&way_back, &MIGRATIONS[..1]).unwrap();
        assert_eq!(users(&old), ["default"]);
    }

    /// Two programs read the same old version. The one that gets the write lock second does not
    /// run the step again: a second `ADD COLUMN` fails, a second `UPDATE` would go unnoticed.
    #[test]
    fn two_programs_that_open_an_old_database_at_once_run_a_step_once() {
        const ONE: &str = "CREATE TABLE amounts (grams INTEGER NOT NULL);
             INSERT INTO amounts VALUES (3);";
        const PLAIN: &str = "UPDATE amounts SET grams = grams * 1000;";
        const REBUILD: &str = "PRAGMA foreign_keys = OFF;
             UPDATE amounts SET grams = grams * 1000;";
        for step in [PLAIN, REBUILD] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("state.db");
            drop(open(&path, &[ONE]).unwrap());
            // The first program holds the write lock in its step while the second one has read
            // the version (its copy is there) and waits.
            let first = Connection::open(&path).unwrap();
            first
                .execute_batch(
                    "BEGIN IMMEDIATE;
                     UPDATE amounts SET grams = grams * 1000;
                     PRAGMA user_version = 2;",
                )
                .unwrap();
            let second = thread::spawn({
                let path = path.clone();
                move || open(&path, &[ONE, step]).map(drop)
            });
            let copy = dir.path().join("state.db.pre-v2");
            let started = Instant::now();
            while !taken(&copy) && started.elapsed() < Duration::from_secs(8) {
                thread::sleep(Duration::from_millis(10));
            }
            assert!(taken(&copy), "the second program is past its look");
            thread::sleep(Duration::from_millis(50));
            first.execute_batch("COMMIT;").unwrap();
            second.join().unwrap().unwrap();
            let grams: i64 = first
                .query_row("SELECT grams FROM amounts", [], |r| r.get(0))
                .unwrap();
            assert_eq!(grams, 3000, "{step}");
            assert_eq!((version_of(&copy), version_of(&path)), (1, 2));
        }
    }

    /// The copy before an upgrade is checked: a database that fails quick_check is not
    /// upgraded, and no unchecked copy stays behind.
    #[test]
    fn a_damaged_database_is_not_upgraded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        create_at(&path, 2);
        assert!(side_files_of(&path).is_empty(), "checkpointed and closed");
        corrupt(&path);
        let error = open(&path, MIGRATIONS).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("before upgrading it to 3")
                && message.contains("checking the copy")
                && message.contains("quick_check"),
            "{message}"
        );
        assert_eq!(version_of(&path), 2, "not upgraded");
        assert_eq!(copies(dir.path()), 0);
        assert!(!taken(&dir.path().join("state.db.pre-v3.part")));
    }

    #[test]
    fn a_second_copy_for_the_same_version_gets_a_timestamp() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("state.db");
        assert_eq!(
            upgrade_backup_path(&db, 3),
            dir.path().join("state.db.pre-v3")
        );
        fs::write(dir.path().join("state.db.pre-v3"), "taken").unwrap();
        let second = file_name(&upgrade_backup_path(&db, 3));
        let stamp = second.strip_prefix("state.db.pre-v3-").unwrap();
        assert_eq!(stamp.len(), "20261124T230700Z".len(), "{second}");
        assert!(stamp.ends_with('Z') && stamp.as_bytes()[8] == b'T');
    }

    #[test]
    fn timestamps_are_utc_calendar_dates() {
        let at = |secs: u64| utc_stamp(UNIX_EPOCH + Duration::from_secs(secs));
        assert_eq!(at(0), "19700101T000000Z");
        assert_eq!(at(951_782_400), "20000229T000000Z", "a leap day");
        assert_eq!(at(1_709_251_199), "20240229T235959Z");
        assert_eq!(at(1_709_251_200), "20240301T000000Z");
        assert_eq!(at(1_795_561_620), "20261124T230700Z");
        assert_eq!(at(4_102_444_799), "20991231T235959Z");
    }

    /// The rows a plain file copy would lose (they sit only in the -wal) are in the backup,
    /// taken from the writer's own connection and from a second one, as a subcommand takes it
    /// while the server runs.
    #[test]
    fn a_backup_holds_the_rows_still_in_the_wal() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let server = wal_database(&path, 3, 40);
        assert!(fs::metadata(with_suffix(&path, "-wal")).unwrap().len() > 0);
        let raw = dir.path().join("raw-copy.db");
        fs::copy(&path, &raw).unwrap();
        assert_eq!(count_at(&raw, "settings"), 3, "a file copy misses the -wal");

        let cli = open_existing(&path).unwrap();
        let copy = backup_to(&cli, &dir.path().join("copies").join("nightly.db")).unwrap();
        assert_eq!(copy.schema, 3);
        assert_eq!(copy.bytes, fs::metadata(&copy.path).unwrap().len());
        assert_eq!(count_at(&copy.path, "settings"), 43);
        let own = backup_to(&server, &dir.path().join("own.db")).unwrap();
        assert_eq!(count_at(&own.path, "settings"), 43);
        assert_eq!(users(&open_read_only(&own.path).unwrap()), users(&server));
    }

    /// One self-contained file: journal mode DELETE in its header, nothing beside it, also
    /// after it was opened and read.
    #[test]
    fn a_backup_is_one_checked_file() {
        let dir = tempfile::tempdir().unwrap();
        let conn = wal_database(&dir.path().join("state.db"), 2, 5);
        let target = dir.path().join("copy.db");
        backup_to(&conn, &target).unwrap();
        assert!(side_files_of(&target).is_empty());
        let header = fs::read(&target).unwrap();
        assert_eq!((header[18], header[19]), (1, 1), "not WAL");
        let copy = Connection::open(&target).unwrap();
        assert_eq!(pragma::<String>(&copy, "journal_mode"), "delete");
        assert_eq!(pragma::<String>(&copy, "quick_check"), "ok");
        assert_eq!(count(&copy, "settings"), 7);
        drop(copy);
        assert!(side_files_of(&target).is_empty(), "a look leaves nothing");
    }

    #[test]
    fn a_backup_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let conn = wal_database(&dir.path().join("state.db"), 2, 2);
        let target = dir.path().join("copy.db");
        fs::write(&target, "an older copy").unwrap();
        let error = backup_to(&conn, &target).unwrap_err();
        assert!(format!("{error:#}").contains("exists already"), "{error:#}");
        assert_eq!(fs::read_to_string(&target).unwrap(), "an older copy");
        assert!(side_files_of(&target).is_empty());
    }

    #[test]
    fn restore_brings_a_copy_back_and_keeps_the_rows_only_in_the_wal() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let mut conn = wal_database(&path, 4, 0);
        let copy = backup_to(&conn, &dir.path().join("monday.db")).unwrap();
        // After the copy: rows that sit only in the -wal.
        add_users(&conn, "tuesday", 6);
        let live = users(&conn);
        assert_eq!(live.len(), 10);
        // A second process has it open, as a server would.
        let other = open_existing(&path).unwrap();

        let done = restore_from(&mut conn, &copy.path, MIGRATIONS).unwrap();
        assert_eq!(done.schema, 3);
        assert_eq!(count(&conn, "settings"), 4);
        assert_eq!(count(&other, "settings"), 4, "the other connection sees it");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<i64>(&conn, "user_version"), 3);
        // The way back holds every row from before, the -wal's included.
        let before = &done.before;
        assert_eq!(before.path.parent(), Some(dir.path()));
        assert!(file_name(&before.path).starts_with("state.db.pre-restore-"));
        assert_eq!(users(&open_read_only(&before.path).unwrap()), live);
        assert!(side_files_of(&before.path).is_empty());
        // Writing on works, and a new connection sees the restored state.
        conn.execute("INSERT INTO settings VALUES ('wednesday', '{}')", [])
            .unwrap();
        drop((conn, other));
        assert_eq!(count(&open(&path, MIGRATIONS).unwrap(), "settings"), 5);
    }

    #[test]
    fn restore_refuses_a_corrupt_source() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let mut conn = wal_database(&path, 30, 0);
        let copy = backup_to(&conn, &dir.path().join("copy.db")).unwrap();
        corrupt(&copy.path);
        add_users(&conn, "later", 2);
        let error = restore_from(&mut conn, &copy.path, MIGRATIONS).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("is refused; nothing was restored: PRAGMA quick_check")
                || message.contains("is refused; nothing was restored: quick_check found"),
            "{message}"
        );
        assert_eq!(count(&conn, "settings"), 32, "unchanged");
        assert!(no_pre_restore_copy(dir.path()));
    }

    #[test]
    fn restore_refuses_a_newer_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let mut conn = wal_database(&path, 3, 1);
        let copy = backup_to(&conn, &dir.path().join("copy.db")).unwrap();
        Connection::open(&copy.path)
            .unwrap()
            .execute_batch("PRAGMA user_version = 4")
            .unwrap();
        let error = restore_from(&mut conn, &copy.path, MIGRATIONS).unwrap_err();
        assert!(
            format!("{error:#}").contains("schema version 4, newer than this build (3)"),
            "{error:#}"
        );
        assert_eq!(count(&conn, "settings"), 4);
        assert!(no_pre_restore_copy(dir.path()));
    }

    /// A text file, a live database in WAL mode, a database of no app and another page size
    /// are refused before anything is touched, as is a connection that refuses writes.
    #[test]
    fn restore_refuses_a_source_it_cannot_trust() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = wal_database(&dir.path().join("state.db"), 2, 1);
        let refused = |conn: &mut Connection, source: &Path, words: &str| {
            let error = restore_from(conn, source, MIGRATIONS).unwrap_err();
            assert!(format!("{error:#}").contains(words), "{error:#}");
        };
        let text = dir.path().join("notes.txt");
        fs::write(
            &text,
            "not a database, but longer than one header of a hundred bytes; \
                          long enough to be read as one",
        )
        .unwrap();
        refused(&mut conn, &text, "not an SQLite database");
        let other = tempfile::tempdir().unwrap();
        let live_elsewhere = other.path().join("state.db");
        let _open = wal_database(&live_elsewhere, 1, 1);
        refused(&mut conn, &live_elsewhere, "in WAL mode");
        let foreign = dir.path().join("foreign.db");
        Connection::open(&foreign)
            .unwrap()
            .execute_batch("CREATE TABLE t (x)")
            .unwrap();
        refused(&mut conn, &foreign, "no schema version of this app");
        let big_pages = dir.path().join("big-pages.db");
        let big = Connection::open(&big_pages).unwrap();
        big.execute_batch("PRAGMA page_size = 8192;").unwrap();
        big.execute_batch(MIGRATIONS.join("\n").as_str()).unwrap();
        big.execute_batch("PRAGMA user_version = 3").unwrap();
        drop(big);
        refused(&mut conn, &big_pages, "has pages of 8192 bytes");
        refuse_writes(&conn).unwrap();
        let good = dir.path().join("good.db");
        let mut writer = open_existing(&dir.path().join("state.db")).unwrap();
        backup_to(&writer, &good).unwrap();
        refused(&mut conn, &good, "refuses writes");
        assert!(no_pre_restore_copy(dir.path()));
        assert_eq!(count(&conn, "settings"), 3);
        // The same copy through a connection that may write: restored.
        restore_from(&mut writer, &good, MIGRATIONS).unwrap();
    }

    /// Another writer holds the lock past the busy timeout: the restore fails and the live
    /// database is exactly as it was (the copy from before stays, checked).
    #[test]
    fn a_failed_restore_leaves_the_live_database_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let mut conn = wal_database(&path, 2, 0);
        let copy = backup_to(&conn, &dir.path().join("copy.db")).unwrap();
        add_users(&conn, "since", 5);
        let live = users(&conn);
        conn.busy_timeout(Duration::from_millis(50)).unwrap();
        let writer = open_existing(&path).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();

        let error = restore_from(&mut conn, &copy.path, MIGRATIONS).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("the live database is as it was: the database stayed busy"),
            "{message}"
        );
        writer.execute_batch("ROLLBACK").unwrap();
        assert_eq!(users(&conn), live);
        assert_eq!(users(&open_existing(&path).unwrap()), live);
        assert_eq!(pragma::<String>(&conn, "quick_check"), "ok");
        assert!(
            !no_pre_restore_copy(dir.path()),
            "the way back was taken first"
        );
    }

    fn no_pre_restore_copy(dir: &Path) -> bool {
        !fs::read_dir(dir).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".pre-restore-")
        })
    }

    #[test]
    fn restore_needs_a_database_file() {
        let mut conn = Connection::open_in_memory().unwrap();
        let error = restore_from(&mut conn, Path::new("copy.db"), MIGRATIONS).unwrap_err();
        assert!(format!("{error:#}").contains("needs a database file"));
    }

    /// A damaged live database as a crash leaves it: the file with its second page (the
    /// `settings` table) broken, a `-wal` with two plans committed after the last checkpoint,
    /// and a `-shm`. The `-wal` holds other pages than the broken one, so SQLite reads that one
    /// from the file.
    fn damaged_live(path: &Path) {
        let scratch = tempfile::tempdir().unwrap();
        let origin = scratch.path().join("state.db");
        let conn = wal_database(&origin, 30, 0);
        conn.execute_batch("INSERT INTO plans (user_id) VALUES ('later'), ('later')")
            .unwrap();
        for suffix in ["", "-wal", "-shm"] {
            fs::copy(with_suffix(&origin, suffix), with_suffix(path, suffix)).unwrap();
        }
        drop(conn);
        corrupt(path);
    }

    /// The files of the database at `path` as they are: the file, its `-wal`, its `-shm`.
    fn files_of(path: &Path) -> Vec<Option<Vec<u8>>> {
        ["", "-wal", "-shm"]
            .into_iter()
            .map(|suffix| fs::read(with_suffix(path, suffix)).ok())
            .collect()
    }

    /// A checked copy (made by `backup_to`) of a sound database with `users` users, in `dir`.
    fn sound_copy(dir: &Path, users: usize) -> PathBuf {
        let conn = wal_database(&dir.join("sound.db"), users, 0);
        backup_to(&conn, &dir.join("monday.db")).unwrap().path
    }

    fn damaged_copies(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".damaged-"))
            .collect()
    }

    /// The default refuses a damaged live database (its copy fails quick_check) and names the
    /// way over it; no copy and no change is left behind.
    #[test]
    fn restore_refuses_a_damaged_live_database_and_names_the_option() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        damaged_live(&path);
        let sources = tempfile::tempdir().unwrap();
        let source = sound_copy(sources.path(), 4);
        let mut conn = open_existing(&path).unwrap();
        let error = restore_from(&mut conn, &source, MIGRATIONS).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("the live database state.db is damaged")
                && message.contains("nothing was restored")
                && message.contains("sqlite::restore_over_damaged")
                && message.contains("restore --from <file> --replace-damaged")
                && message.contains("checking the copy")
                && message.contains("quick_check"),
            "{message}"
        );
        assert_eq!(count(&conn, "plans"), 2, "the live rows are as they were");
        assert!(no_pre_restore_copy(dir.path()));
        assert!(damaged_copies(dir.path()).is_empty());
    }

    /// With the option the damaged files are kept byte for byte, the source is restored, and
    /// the damaged -wal is not replayed into it.
    #[test]
    fn restore_over_damaged_keeps_the_files_as_found_and_restores() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        damaged_live(&path);
        let found = files_of(&path);
        assert!(found.iter().all(Option::is_some), "a file, a -wal, a -shm");
        let sources = tempfile::tempdir().unwrap();
        let source = sound_copy(sources.path(), 4);

        let done = restore_over_damaged(&path, &source, MIGRATIONS).unwrap();
        assert_eq!(done.schema, 3);
        assert_eq!(done.kept.len(), 3);
        let stem = &done.kept[0];
        assert_eq!(stem.parent(), Some(dir.path()));
        assert!(file_name(stem).starts_with("state.db.damaged-"), "{stem:?}");
        assert_eq!(done.kept[1], with_suffix(stem, "-wal"));
        assert_eq!(done.kept[2], with_suffix(stem, "-shm"));
        assert_eq!(files_of(stem), found, "byte for byte");

        let conn = open_existing(&path).unwrap();
        assert_eq!(count(&conn, "settings"), 4, "the source's rows");
        assert_eq!(count(&conn, "plans"), 0, "nothing of the damaged -wal");
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<String>(&conn, "quick_check"), "ok");
        drop(conn);
        for leftover in [
            "state.db.restore.part",
            "state.db.replaced-wal",
            "state.db.replaced-shm",
        ] {
            assert!(!taken(&dir.path().join(leftover)), "{leftover}");
        }
        // The app starts on it as usual, and the kept files are still as found.
        open(&path, MIGRATIONS).unwrap();
        assert_eq!(files_of(stem), found);
    }

    /// A failure before the move leaves the live files exactly as they were and no copy behind.
    #[test]
    fn restore_over_damaged_leaves_the_live_files_when_it_fails_before_the_move() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        damaged_live(&path);
        let found = files_of(&path);
        let sources = tempfile::tempdir().unwrap();
        let source = sound_copy(sources.path(), 4);
        // A source it cannot trust.
        let text = sources.path().join("notes.txt");
        fs::write(&text, "not a database ".repeat(10)).unwrap();
        let error = restore_over_damaged(&path, &text, MIGRATIONS).unwrap_err();
        assert!(
            format!("{error:#}").contains("is refused; nothing was restored"),
            "{error:#}"
        );
        // The fresh file cannot be written: a folder is in its place.
        let part = dir.path().join("state.db.restore.part");
        fs::create_dir(&part).unwrap();
        let error = restore_over_damaged(&path, &source, MIGRATIONS).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("the files of state.db are untouched; nothing was restored")
                && message.contains("state.db.restore.part"),
            "{message}"
        );
        assert_eq!(files_of(&path), found);
        assert!(damaged_copies(dir.path()).is_empty());
        assert!(part.is_dir());
        // No database at all is refused too.
        let error =
            restore_over_damaged(&dir.path().join("none.db"), &source, MIGRATIONS).unwrap_err();
        assert!(format!("{error:#}").contains("there is no database at"));
    }

    /// The app still has the -wal open (Windows refuses to move an open file): the move fails
    /// half way, the -shm already set aside is put back, and the live files are as they were.
    #[cfg(windows)]
    #[test]
    fn restore_over_damaged_puts_back_what_it_set_aside() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        damaged_live(&path);
        let found = files_of(&path);
        let sources = tempfile::tempdir().unwrap();
        let source = sound_copy(sources.path(), 4);
        // FILE_SHARE_READ | FILE_SHARE_WRITE, without FILE_SHARE_DELETE, as SQLite opens it.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0x1 | 0x2)
            .open(with_suffix(&path, "-wal"))
            .unwrap();
        let error = restore_over_damaged(&path, &source, MIGRATIONS).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("the live files are as they were")
                && message.contains("does the app still run?")
                && message.contains("are kept at"),
            "{message}"
        );
        drop(held);
        assert_eq!(files_of(&path), found);
        assert!(!taken(&dir.path().join("state.db.replaced-shm")));
        assert!(!taken(&dir.path().join("state.db.restore.part")));
        // The copies from before the move stay, as found.
        let kept = damaged_copies(dir.path());
        assert_eq!(kept.len(), 3, "{kept:?}");
        let stem = dir
            .path()
            .join(kept.iter().min_by_key(|name| name.len()).unwrap());
        assert_eq!(files_of(&stem), found);
    }

    /// The kept copies never overwrite a file: an earlier copy, or a name in the way, gets a
    /// `-1`, `-2`, ... instead.
    #[test]
    fn restore_over_damaged_never_overwrites_a_kept_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let stamp = "20261128T142100Z";
        let named = |name: &str| dir.path().join(name);
        assert_eq!(
            free_name(&path, "damaged", stamp),
            named("state.db.damaged-20261128T142100Z")
        );
        fs::write(named("state.db.damaged-20261128T142100Z"), "kept earlier").unwrap();
        assert_eq!(
            free_name(&path, "damaged", stamp),
            named("state.db.damaged-20261128T142100Z-1")
        );
        fs::write(
            named("state.db.damaged-20261128T142100Z-1-shm"),
            "kept earlier",
        )
        .unwrap();
        assert_eq!(
            free_name(&path, "damaged", stamp),
            named("state.db.damaged-20261128T142100Z-2")
        );

        damaged_live(&path);
        let sources = tempfile::tempdir().unwrap();
        let source = sound_copy(sources.path(), 4);
        let first = restore_over_damaged(&path, &source, MIGRATIONS).unwrap();
        let first_files: Vec<Vec<u8>> = first.kept.iter().map(|p| fs::read(p).unwrap()).collect();
        // Files in the way under the names of the next few seconds.
        let now = SystemTime::now();
        let in_the_way: Vec<PathBuf> = (0..5)
            .map(|s| {
                let stamp = utc_stamp(now + Duration::from_secs(s));
                named(&format!("state.db.damaged-{stamp}"))
            })
            .filter(|p| !taken(p))
            .collect();
        for p in &in_the_way {
            fs::write(p, "kept earlier").unwrap();
        }
        corrupt(&path);
        let damaged = fs::read(&path).unwrap();
        let second = restore_over_damaged(&path, &source, MIGRATIONS).unwrap();
        assert_eq!(second.kept.len(), 1, "no side files this time");
        assert!(!first.kept.contains(&second.kept[0]));
        assert!(!in_the_way.contains(&second.kept[0]));
        assert_eq!(fs::read(&second.kept[0]).unwrap(), damaged);
        for (p, bytes) in first.kept.iter().zip(&first_files) {
            assert_eq!(&fs::read(p).unwrap(), bytes, "{p:?} unchanged");
        }
        for p in in_the_way
            .iter()
            .chain([&named("state.db.damaged-20261128T142100Z")])
        {
            assert_eq!(fs::read_to_string(p).unwrap(), "kept earlier", "{p:?}");
        }
        assert_eq!(count(&open_existing(&path).unwrap(), "settings"), 4);
    }

    /// A file that SQLite no longer takes for a database: opening it names the way over it,
    /// and restore_over_damaged, which never opens it, restores over it.
    #[test]
    fn a_file_that_is_no_database_any_more_is_restored_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        drop(wal_database(&path, 3, 0));
        let mut bytes = fs::read(&path).unwrap();
        bytes[..100].fill(0x5a);
        fs::write(&path, &bytes).unwrap();
        let error = open_existing(&path).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("state.db is damaged")
                && message.contains("restore --from <file> --replace-damaged"),
            "{message}"
        );
        let sources = tempfile::tempdir().unwrap();
        let source = sound_copy(sources.path(), 4);
        let done = restore_over_damaged(&path, &source, MIGRATIONS).unwrap();
        assert_eq!(fs::read(&done.kept[0]).unwrap(), bytes);
        assert_eq!(count(&open_existing(&path).unwrap(), "settings"), 4);
    }

    const REBUILD_PLANS: &str = "PRAGMA foreign_keys = OFF;
        CREATE TABLE plans_new (
          id      INTEGER PRIMARY KEY AUTOINCREMENT,
          user_id TEXT NOT NULL CHECK (user_id <> ''),
          version INTEGER NOT NULL DEFAULT 0
        );
        INSERT INTO plans_new (id, user_id, version) SELECT id, user_id, version FROM plans;
        DROP TABLE plans;
        ALTER TABLE plans_new RENAME TO plans;
        PRAGMA foreign_keys = ON;";

    /// A database at schema 3 with one plan and two checks that point at it.
    fn with_plan_and_checks(path: &Path) {
        let conn = open(path, MIGRATIONS).unwrap();
        conn.execute_batch(
            "INSERT INTO plans (id, user_id) VALUES (1, 'aba');
             INSERT INTO plan_checks (plan_id, path) VALUES (1, 'milk'), (1, 'bread');",
        )
        .unwrap();
    }

    #[test]
    fn a_table_rebuild_keeps_the_rows_that_point_at_the_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        with_plan_and_checks(&path);
        let rebuilt = [MIGRATIONS, &[REBUILD_PLANS]].concat();
        let conn = open(&path, &rebuilt).unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), 4);
        assert_eq!(count(&conn, "plan_checks"), 2, "the checks are kept");
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1, "back on");
        assert!(
            conn.execute("INSERT INTO plans (user_id) VALUES ('')", [])
                .is_err(),
            "the new table is in place"
        );
        assert!(
            conn.execute(
                "INSERT INTO plan_checks (plan_id, path) VALUES (9, 'x')",
                []
            )
            .is_err(),
            "foreign keys are enforced again"
        );
        // Why: the same step without the helper deletes the checks with the old table.
        let plain = dir.path().join("plain.db");
        with_plan_and_checks(&plain);
        let trap = REBUILD_PLANS
            .replace("PRAGMA foreign_keys = OFF;", "")
            .replace("PRAGMA foreign_keys = ON;", "");
        let conn = open(&plain, &[MIGRATIONS, &[trap.as_str()]].concat()).unwrap();
        assert_eq!(count(&conn, "plan_checks"), 0, "ON DELETE CASCADE fired");
    }

    #[test]
    fn a_table_rebuild_that_orphans_rows_keeps_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        with_plan_and_checks(&path);
        let losing = REBUILD_PLANS.replace("FROM plans;", "FROM plans WHERE id <> 1;");
        let error = open(&path, &[MIGRATIONS, &[losing.as_str()]].concat()).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("migration 4 (a table rebuild)")
                && message.contains("2 rows point nowhere (plan_checks -> plans)"),
            "{message}"
        );
        let conn = open(&path, MIGRATIONS).unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), 3);
        assert_eq!(count(&conn, "plans"), 1);
        assert_eq!(count(&conn, "plan_checks"), 2);
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1);
    }

    #[test]
    fn a_foreign_keys_pragma_inside_a_step_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        with_plan_and_checks(&path);
        let late = "CREATE TABLE notes (id INTEGER);\n  pragma   FOREIGN_KEYS=off;";
        let error = open(&path, &[MIGRATIONS, &[late]].concat()).unwrap_err();
        assert!(
            format!("{error:#}").contains("migration 4 sets PRAGMA foreign_keys"),
            "{error:#}"
        );
        assert_eq!(version_of(&path), 3);
        // Comments before the first statement do not hide a rebuild.
        assert!(is_table_rebuild(
            "-- step 1 of 12\n/* keys off */ PRAGMA foreign_keys=0; DROP TABLE x;"
        ));
        assert!(!is_table_rebuild(
            "CREATE TABLE x (y); PRAGMA foreign_keys = OFF;"
        ));
        assert!(!sets_foreign_keys("PRAGMA foreign_key_check;"));
    }

    #[test]
    fn with_foreign_keys_off_refuses_to_run_inside_a_transaction() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open(&dir.path().join("state.db"), MIGRATIONS).unwrap();
        conn.execute_batch("BEGIN").unwrap();
        let error = with_foreign_keys_off(&conn, |_| Ok(())).unwrap_err();
        assert!(format!("{error:#}").contains("inside a transaction"));
    }

    #[tokio::test]
    async fn a_write_that_fails_keeps_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(&dir.path().join("state.db"), MIGRATIONS).unwrap();
        let outcome: Result<(), anyhow::Error> = db
            .write(|conn| {
                conn.execute("INSERT INTO settings VALUES ('aba', '{}')", [])?;
                bail!("the second half failed")
            })
            .await;
        assert!(outcome.is_err());
        let rows = db
            .read(|conn| {
                conn.query_row("SELECT count(*) FROM settings", [], |r| r.get::<_, i64>(0))
            })
            .await
            .unwrap();
        assert_eq!(rows, 0);
        assert!(db.lock().is_autocommit());
    }

    /// A second process (a subcommand) holds the write lock; the server's write waits for it
    /// instead of failing, and both rows are kept.
    #[tokio::test]
    async fn a_write_waits_for_a_writer_in_another_process() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.db");
        let db = Db::open(&path, MIGRATIONS).unwrap();
        let other = open_existing(&path).unwrap();
        other
            .execute_batch("BEGIN IMMEDIATE; INSERT INTO settings VALUES ('cli', '{}');")
            .unwrap();
        let holder = thread::spawn(move || {
            thread::sleep(Duration::from_millis(400));
            other.execute_batch("COMMIT").unwrap();
        });
        let started = Instant::now();
        db.write(|conn| conn.execute("INSERT INTO settings VALUES ('server', '{}')", []))
            .await
            .unwrap();
        assert!(started.elapsed() >= Duration::from_millis(300), "it waited");
        holder.join().unwrap();
        let both = db
            .read(|conn| Ok::<_, rusqlite::Error>(users(conn)))
            .await
            .unwrap();
        assert_eq!(both, ["cli", "server"]);
        // The same helper in the other process, while the server holds its connection.
        let cli = open_existing(&path).unwrap();
        write(&cli, |conn| {
            conn.execute("INSERT INTO settings VALUES ('cli-2', '{}')", [])
        })
        .unwrap();
        assert_eq!(count(&db.lock(), "settings"), 3);
    }

    #[tokio::test]
    async fn a_read_cannot_write_and_refuse_writes_stays() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(&dir.path().join("state.db"), MIGRATIONS).unwrap();
        let insert = |user: &'static str| {
            move |conn: &Connection| conn.execute("INSERT INTO settings VALUES (?1, '{}')", [user])
        };
        let refused = |error: rusqlite::Error| error.to_string().contains("readonly");
        assert!(refused(db.read(insert("in-a-read")).await.unwrap_err()));
        db.write(insert("a")).await.unwrap();
        assert_eq!(pragma::<i64>(&db.lock(), "query_only"), 0, "put back");
        refuse_writes(&db.lock()).unwrap();
        assert!(refused(db.write(insert("b")).await.unwrap_err()));
        let rows = db
            .read(|conn| Ok::<_, rusqlite::Error>(count(conn, "settings")))
            .await
            .unwrap();
        assert_eq!(rows, 1);
        assert!(
            db.write(insert("c")).await.is_err(),
            "a read did not lift it"
        );
    }

    #[tokio::test]
    async fn a_panic_in_a_task_leaves_a_usable_connection() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::open(&dir.path().join("state.db"), MIGRATIONS).unwrap();
        let task = db.clone();
        let panicked = tokio::spawn(async move {
            task.with(|conn| -> rusqlite::Result<()> {
                conn.execute_batch("BEGIN IMMEDIATE; INSERT INTO settings VALUES ('half', '{}');")?;
                panic!("a bug in a handler (this panic is part of the test)")
            })
            .await
        })
        .await;
        assert!(
            panicked.unwrap_err().is_panic(),
            "the panic reached the caller"
        );
        let rows = db
            .read(|conn| Ok::<_, rusqlite::Error>(count(conn, "settings")))
            .await
            .unwrap();
        assert_eq!(rows, 0, "the open transaction was rolled back");
        db.write(|conn| conn.execute("INSERT INTO settings VALUES ('next', '{}')", []))
            .await
            .unwrap();
    }
}
