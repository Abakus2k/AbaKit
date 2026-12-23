//! The files of the receiver and what it remembers between requests: `<root>/<app>/<YYYY-MM-DD>.jsonl` (the server's
//! local day of a line) and `<root>/devices.json` (shared receiver: the device secrets, readable for the service only).
//! Nothing received is written but a line that was read and written again; nothing of it goes to the server's log.

use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use aba_core::uilog::{Device, Level, Line, Session};
use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::{identity::valid_app_id, time};

/// Lines of one app and day, and their bytes.
const DAY_LINES: usize = 20_000;
const DAY_BYTES: u64 = 5 * 1024 * 1024;
/// Everything together; the oldest days go first.
const TOTAL_BYTES: u64 = 500 * 1024 * 1024;
/// Older day files go.
const KEEP_DAYS: i64 = 90;
/// Lines of one request.
const BODY_LINES: usize = 400;
/// Devices of the person; the one that was used longest ago goes.
const DEVICES: usize = 20;
/// Sessions whose line numbers are remembered against a second copy.
const SEEN_SESSIONS: usize = 200;
/// A line older than this, or further ahead, is refused.
const OLDEST_MS: u64 = 30 * 24 * 60 * 60 * 1000;
const AHEAD_MS: u64 = 60 * 60 * 1000;

/// The server's clock, read once per request.
#[derive(Clone, Copy)]
pub(super) struct Now {
    pub ms: u64,
    pub day: NaiveDate,
}

impl Now {
    pub(super) fn read() -> Now {
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |gone| {
                u64::try_from(gone.as_millis()).unwrap_or(u64::MAX)
            });
        Now {
            ms,
            day: Local::now().date_naive(),
        }
    }
}

/// How taking a request's lines ended.
pub(super) enum Taken {
    /// More lines than one request holds: nothing is stored.
    TooMany,
    /// Today's file takes no more (what fitted is stored).
    Full,
    /// Done; `start` says whether a `start` line was among them.
    Stored { start: bool },
}

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    id: String,
    sign: u16,
    day: String,
}

/// What is known of one day file.
struct Day {
    lines: usize,
    bytes: u64,
    /// The file does not end with a line end (a write that was cut short).
    cut: bool,
    /// Something did not fit.
    full: bool,
}

/// The line numbers of the last sessions: one bit per number up to 3,008.
#[derive(Default)]
struct Seen {
    order: VecDeque<(String, Session)>,
    numbers: HashMap<(String, Session), [u64; 47]>,
}

impl Seen {
    fn has(&self, key: &(String, Session), n: u32) -> bool {
        self.numbers.get(key).is_some_and(|bits| {
            bits.get((n / 64) as usize)
                .is_some_and(|word| word & (1 << (n % 64)) != 0)
        })
    }

    fn add(&mut self, key: (String, Session), n: u32) {
        if self.order.back() != Some(&key) {
            self.order.retain(|one| *one != key);
            self.order.push_back(key.clone());
        }
        if let Some(word) = self
            .numbers
            .entry(key)
            .or_insert([0; 47])
            .get_mut((n / 64) as usize)
        {
            *word |= 1 << (n % 64);
        }
        while self.order.len() > SEEN_SESSIONS {
            if let Some(old) = self.order.pop_front() {
                self.numbers.remove(&old);
            }
        }
    }
}

pub(super) struct Store {
    root: PathBuf,
    devices: Option<Vec<Entry>>,
    seen: Seen,
    days: BTreeMap<(String, NaiveDate), Day>,
    last: BTreeMap<String, Option<u64>>,
    refused: BTreeMap<String, u64>,
    swept: Option<NaiveDate>,
}

/// A line that waits to be written.
struct Ready {
    session: Session,
    n: u32,
    t: u64,
    text: String,
}

impl Store {
    pub(super) fn new(root: PathBuf) -> Store {
        Store {
            root,
            devices: None,
            seen: Seen::default(),
            days: BTreeMap::new(),
            last: BTreeMap::new(),
            refused: BTreeMap::new(),
            swept: None,
        }
    }

    /// At the first request of each day: the old files go, and the oldest while there are too many bytes.
    pub(super) fn daily(&mut self, today: NaiveDate) {
        if self.swept != Some(today) {
            sweep(&self.root, today, KEEP_DAYS, TOTAL_BYTES);
            self.days.clear();
            self.last.clear();
            self.swept = Some(today);
        }
    }

    // ---- lines ---------------------------------------------------------------------------------

    pub(super) fn take(
        &mut self,
        app: &str,
        level: Level,
        sign: u16,
        body: &[u8],
        now: Now,
    ) -> io::Result<Taken> {
        let raw: Vec<&[u8]> = body
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .collect();
        if raw.len() > BODY_LINES {
            return Ok(Taken::TooMany);
        }
        let mut start = false;
        let mut refused = 0;
        let mut batch = HashSet::new();
        let mut days: BTreeMap<NaiveDate, Vec<Ready>> = BTreeMap::new();
        for bytes in raw {
            let Some(line) = std::str::from_utf8(bytes)
                .ok()
                .and_then(|text| Line::read(text).ok())
            else {
                refused += 1;
                continue;
            };
            let t = line.t();
            let too_old = t < now.ms.saturating_sub(OLDEST_MS);
            let day = DateTime::from_timestamp_millis(i64::try_from(t).unwrap_or(i64::MAX))
                .map(|at| at.with_timezone(&Local).date_naive());
            let Some(day) =
                day.filter(|_| !too_old && t <= now.ms + AHEAD_MS && line.device().is_none())
            else {
                refused += 1;
                continue;
            };
            start |= line.is_start();
            let (session, n) = (line.session(), line.n());
            let key = (app.to_owned(), session);
            if self.seen.has(&key, n) || !batch.insert((session, n)) {
                continue;
            }
            let Some(line) = line.for_level(level) else {
                continue;
            };
            let text = line.with_device(Device(sign)).write();
            days.entry(day).or_default().push(Ready {
                session,
                n,
                t,
                text,
            });
        }

        let mut full = false;
        for (day, ready) in days {
            let state = self.day(app, day)?;
            let (mut lines, mut bytes, cut) = (state.lines, state.bytes, state.cut);
            let mut out = String::new();
            if cut {
                out.push('\n');
                bytes += 1;
            }
            let mut fit = 0;
            for line in &ready {
                let size = line.text.len() as u64 + 1;
                if lines >= DAY_LINES || bytes + size > DAY_BYTES {
                    break;
                }
                lines += 1;
                bytes += size;
                out.push_str(&line.text);
                out.push('\n');
                fit += 1;
            }
            let left = ready.len() - fit;
            if left > 0 {
                // Today, or (a clock a little ahead) tomorrow.
                if day >= now.day {
                    full = true;
                } else {
                    // A full day of the past can take no line any more: to say "try again" would make the page send
                    // these lines for ever.
                    refused += left as u64;
                }
            }
            if fit > 0 {
                if let Err(error) = self.append(app, day, &out) {
                    self.days.remove(&(app.to_owned(), day));
                    return Err(error);
                }
                for line in ready.iter().take(fit) {
                    self.seen.add((app.to_owned(), line.session), line.n);
                    if let Some(last) = self.last.get_mut(app) {
                        *last = (*last).max(Some(line.t));
                    }
                }
            }
            if let Some(state) = self.days.get_mut(&(app.to_owned(), day)) {
                if fit > 0 {
                    (state.lines, state.bytes, state.cut) = (lines, bytes, false);
                }
                state.full |= left > 0;
            }
        }
        if refused > 0 {
            *self.refused.entry(app.to_owned()).or_default() += refused;
        }
        Ok(if full {
            Taken::Full
        } else {
            Taken::Stored { start }
        })
    }

    /// One write to the day's file.
    fn append(&self, app: &str, day: NaiveDate, text: &str) -> io::Result<()> {
        let folder = self.root.join(app);
        fs::create_dir_all(&folder)?;
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join(file_name(day)))?
            .write_all(text.as_bytes())
    }

    fn day(&mut self, app: &str, day: NaiveDate) -> io::Result<&Day> {
        let key = (app.to_owned(), day);
        if !self.days.contains_key(&key) {
            let content = read_or_empty(&self.root.join(app).join(file_name(day)))?;
            let cut = content.last().is_some_and(|b| *b != b'\n');
            let lines = content.iter().filter(|b| **b == b'\n').count() + usize::from(cut);
            let state = Day {
                lines,
                bytes: content.len() as u64,
                cut,
                full: false,
            };
            self.days.insert(key.clone(), state);
        }
        Ok(&self.days[&key])
    }

    pub(super) fn day_lines(&mut self, app: &str, day: NaiveDate) -> io::Result<usize> {
        Ok(self.day(app, day)?.lines)
    }

    pub(super) fn is_full(&mut self, app: &str, day: NaiveDate) -> io::Result<bool> {
        let state = self.day(app, day)?;
        Ok(state.full || state.lines >= DAY_LINES || state.bytes >= DAY_BYTES)
    }

    pub(super) fn refused(&self, app: &str) -> u64 {
        self.refused.get(app).copied().unwrap_or(0)
    }

    /// The time of the newest line of `app`.
    pub(super) fn last(&mut self, app: &str) -> io::Result<Option<u64>> {
        if let Some(last) = self.last.get(app) {
            return Ok(*last);
        }
        let mut last = None;
        for (_, path) in day_files(&self.root.join(app))?.iter().rev() {
            let content = read_or_empty(path)?;
            last = String::from_utf8_lossy(&content)
                .lines()
                .filter_map(|text| Line::read(text).ok())
                .map(|line| line.t())
                .max();
            if last.is_some() {
                break;
            }
        }
        self.last.insert(app.to_owned(), last);
        Ok(last)
    }

    /// The newest `count` lines of `app`, oldest first.
    pub(super) fn newest(&self, app: &str, count: usize) -> io::Result<Vec<String>> {
        let mut lines: VecDeque<String> = VecDeque::new();
        for (_, path) in day_files(&self.root.join(app))?.iter().rev() {
            let content = read_or_empty(path)?;
            for text in String::from_utf8_lossy(&content).lines().rev() {
                if lines.len() == count {
                    break;
                }
                lines.push_front(text.to_owned());
            }
            if lines.len() == count {
                break;
            }
        }
        Ok(lines.into())
    }

    /// The files with every line of `app`, oldest day first: the list only, for [`read_parts`].
    pub(super) fn export(&self, app: &str) -> io::Result<Vec<Part>> {
        let mut parts = Vec::new();
        for (_, path) in day_files(&self.root.join(app))? {
            parts.push(Part::of(Vec::new(), path)?);
        }
        Ok(parts)
    }

    /// Every app's files from the day `from`, each after a line that names its app and day.
    pub(super) fn export_all(&self, from: Option<NaiveDate>) -> io::Result<Vec<Part>> {
        let mut parts = Vec::new();
        for app in apps(&self.root)? {
            for (day, path) in day_files(&self.root.join(&app))? {
                if from.is_some_and(|from| day < from) {
                    continue;
                }
                // Both are of a checked alphabet: nothing to escape.
                let head = format!(
                    "{{\"app\":\"{app}\",\"day\":\"{}\"}}\n",
                    time::format_day(day)
                );
                parts.push(Part::of(head.into_bytes(), path)?);
            }
        }
        Ok(parts)
    }

    /// Whether another app than `app` has lines here.
    pub(super) fn has_others(&self, app: &str) -> io::Result<bool> {
        for other in apps(&self.root)? {
            if other != app && !day_files(&self.root.join(other))?.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Removes the lines of one app, or of every app. What was deleted stays deleted: a second copy of it that a page
    /// still sends is dropped.
    pub(super) fn delete(&mut self, only: Option<&str>) -> io::Result<()> {
        let apps = match only {
            Some(app) => vec![app.to_owned()],
            None => apps(&self.root)?,
        };
        for app in apps {
            let folder = self.root.join(&app);
            for (_, path) in day_files(&folder)? {
                fs::remove_file(path)?;
            }
            // Only an empty folder goes.
            let _ = fs::remove_dir(&folder);
            self.days.retain(|(one, _), _| *one != app);
            self.last.remove(&app);
        }
        Ok(())
    }

    // ---- devices ---------------------------------------------------------------------------------

    /// The first of `ids` this receiver takes lines from, with its short sign. A shared receiver knows its devices; a
    /// local one takes any well-formed id, because several apps on one computer share the cookie.
    pub(super) fn device<'a>(
        &mut self,
        local: bool,
        ids: impl Iterator<Item = &'a str>,
    ) -> io::Result<Option<(String, u16)>> {
        if local {
            return Ok(ids.map(|id| (id.to_owned(), Device::from_id(id).0)).next());
        }
        let devices = self.devices()?;
        Ok(ids
            .filter_map(|id| devices.iter().find(|entry| entry.id == id))
            .map(|entry| (entry.id.clone(), entry.sign))
            .next())
    }

    /// Makes one of `ids` the device, or a new one, and returns its id.
    pub(super) fn switch_on<'a>(
        &mut self,
        local: bool,
        mut ids: impl Iterator<Item = &'a str>,
        today: NaiveDate,
    ) -> io::Result<String> {
        if local {
            return Ok(match ids.next() {
                Some(id) => id.to_owned(),
                None => new_id()?,
            });
        }
        let devices = self.devices()?;
        let known = ids.find(|id| devices.iter().any(|entry| entry.id == *id));
        let id = match known {
            Some(id) => id.to_owned(),
            None => {
                let id = new_id()?;
                let mut sign = random_sign()?;
                while devices.iter().any(|entry| entry.sign == sign) {
                    sign = sign.wrapping_add(1);
                }
                devices.push(Entry {
                    id: id.clone(),
                    sign,
                    day: String::new(),
                });
                id
            }
        };
        self.touch(&id, today)?;
        Ok(id)
    }

    /// Puts the device to the end of the list with today's date; the oldest ones above the limit go.
    pub(super) fn touch(&mut self, id: &str, today: NaiveDate) -> io::Result<()> {
        let devices = self.devices()?;
        let Some(at) = devices.iter().position(|entry| entry.id == id) else {
            return Ok(());
        };
        let mut entry = devices.remove(at);
        entry.day = time::format_day(today);
        devices.push(entry);
        let over = devices.len().saturating_sub(DEVICES);
        devices.drain(..over);
        self.save_devices()
    }

    /// Removes the devices of `ids`.
    pub(super) fn switch_off<'a>(&mut self, ids: impl Iterator<Item = &'a str>) -> io::Result<()> {
        let ids: Vec<&str> = ids.collect();
        let devices = self.devices()?;
        let before = devices.len();
        devices.retain(|entry| !ids.contains(&entry.id.as_str()));
        if devices.len() != before {
            self.save_devices()?;
        }
        Ok(())
    }

    fn devices(&mut self) -> io::Result<&mut Vec<Entry>> {
        if self.devices.is_none() {
            let content = read_or_empty(&self.root.join("devices.json"))?;
            let list = if content.is_empty() {
                Vec::new()
            } else {
                serde_json::from_slice(&content).unwrap_or_else(|_| {
                    // The error could quote the file, which holds secrets.
                    tracing::warn!(
                        "uilog: devices.json cannot be read; every device has to ask again"
                    );
                    Vec::new()
                })
            };
            self.devices = Some(list);
        }
        Ok(self.devices.get_or_insert_default())
    }

    /// Writes the list to a second file and renames it over the first.
    fn save_devices(&mut self) -> io::Result<()> {
        let result = self.write_devices();
        if result.is_err() {
            // What is on disk counts: read it again.
            self.devices = None;
        }
        result
    }

    fn write_devices(&self) -> io::Result<()> {
        let list = self.devices.as_deref().unwrap_or_default();
        let text = serde_json::to_vec(list).map_err(io::Error::other)?;
        fs::create_dir_all(&self.root)?;
        let new = self.root.join("devices.json.new");
        let mut options = fs::OpenOptions::new();
        options.create(true).write(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&new)?;
        file.write_all(&text)?;
        file.sync_all()?;
        drop(file);
        fs::rename(new, self.root.join("devices.json"))
    }
}

/// 32 hex digits of the system's random numbers.
fn new_id() -> io::Result<String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| io::Error::other("no random numbers"))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn random_sign() -> io::Result<u16> {
    let mut bytes = [0_u8; 2];
    getrandom::fill(&mut bytes).map_err(|_| io::Error::other("no random numbers"))?;
    Ok(u16::from_le_bytes(bytes))
}

fn file_name(day: NaiveDate) -> String {
    format!("{}.jsonl", time::format_day(day))
}

fn read_or_empty(path: &Path) -> io::Result<Vec<u8>> {
    match fs::read(path) {
        Ok(content) => Ok(content),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// One day file of an export: what stands before it, and how long it was when it was listed.
pub(super) struct Part {
    head: Vec<u8>,
    path: PathBuf,
    len: u64,
}

impl Part {
    fn of(head: Vec<u8>, path: PathBuf) -> io::Result<Part> {
        let len = fs::metadata(&path)?.len();
        Ok(Part { head, path, len })
    }
}

/// Reads what was listed, each file with a line end where it has none. The store is not locked
/// meanwhile, so lines keep coming in: only the bytes that were there at the listing are taken (a
/// write that runs gives no half line), and a file that went since is left out.
pub(super) fn read_parts(parts: Vec<Part>) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    for part in parts {
        let file = match fs::File::open(&part.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        out.extend_from_slice(&part.head);
        file.take(part.len).read_to_end(&mut out)?;
        if out.last().is_some_and(|b| *b != b'\n') {
            out.push(b'\n');
        }
    }
    Ok(out)
}

/// The folders of `root` that are app ids.
fn apps(root: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut apps = Vec::new();
    for entry in entries {
        let entry = entry?;
        if let Some(name) = entry.file_name().to_str()
            && valid_app_id(name)
            && entry.file_type()?.is_dir()
        {
            apps.push(name.to_owned());
        }
    }
    apps.sort();
    Ok(apps)
}

/// The day files of one app's folder, oldest first. Another file is never touched.
fn day_files(folder: &Path) -> io::Result<Vec<(NaiveDate, PathBuf)>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let day = entry
            .file_name()
            .to_str()
            .and_then(|name| name.strip_suffix(".jsonl"))
            .and_then(|day| time::parse_day(day).ok());
        if let Some(day) = day
            && entry.file_type()?.is_file()
        {
            files.push((day, entry.path()));
        }
    }
    files.sort();
    Ok(files)
}

/// Removes the day files older than `keep` days, then the oldest ones while all of them are more than `total`
/// bytes. A file or a folder that cannot be read or removed is left and logged; the others are not held up by it.
fn sweep(root: &Path, today: NaiveDate, keep: i64, total: u64) {
    let mut left = Vec::new();
    let found = apps(root).unwrap_or_else(|error| {
        tracing::warn!("uilog: the old files cannot be looked for: {error}");
        Vec::new()
    });
    for app in found {
        let files = day_files(&root.join(app)).unwrap_or_else(|error| {
            tracing::warn!("uilog: the files of an app cannot be listed: {error}");
            Vec::new()
        });
        for (day, path) in files {
            let size = match fs::metadata(&path) {
                Ok(found) => found.len(),
                Err(error) => {
                    tracing::warn!("uilog: a file cannot be read: {error}");
                    continue;
                }
            };
            if (today - day).num_days() > keep {
                if let Err(error) = fs::remove_file(&path) {
                    tracing::warn!("uilog: an old file cannot be removed: {error}");
                }
            } else {
                left.push((day, path, size));
            }
        }
    }
    left.sort();
    let mut all: u64 = left.iter().map(|(_, _, size)| size).sum();
    for (_, path, size) in left {
        if all <= total {
            break;
        }
        match fs::remove_file(path) {
            Ok(()) => all -= size,
            Err(error) => tracing::warn!("uilog: an old file cannot be removed: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        time::parse_day(text).expect("a day")
    }

    fn put(root: &Path, app: &str, name: &str, bytes: usize) -> PathBuf {
        let folder = root.join(app);
        fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join(name);
        fs::write(&path, vec![b'x'; bytes]).expect("a file");
        path
    }

    #[test]
    fn a_folder_above_its_limit_loses_its_oldest_days() {
        let folder = tempfile::tempdir().expect("a folder");
        let root = folder.path();
        let oldest = put(root, "pantry", "2026-12-20.jsonl", 100);
        let second = put(root, "ledger", "2026-12-21.jsonl", 100);
        let newest = put(root, "pantry", "2026-12-23.jsonl", 100);
        let other = put(root, "pantry", "notes.txt", 100);
        fs::write(root.join("devices.json"), "[]").expect("a file");
        sweep(root, day("2026-12-23"), 90, 300);
        assert!(oldest.exists() && second.exists() && newest.exists());
        sweep(root, day("2026-12-23"), 90, 250);
        assert!(!oldest.exists() && second.exists() && newest.exists());
        sweep(root, day("2026-12-23"), 90, 100);
        assert!(!second.exists() && newest.exists());
        assert!(other.exists() && root.join("devices.json").exists());
    }

    #[test]
    fn a_file_older_than_the_days_goes() {
        let folder = tempfile::tempdir().expect("a folder");
        let root = folder.path();
        let gone = put(root, "pantry", "2026-09-23.jsonl", 1);
        let kept = put(root, "pantry", "2026-09-24.jsonl", 1);
        sweep(root, day("2026-12-23"), 90, TOTAL_BYTES);
        assert!(!gone.exists(), "91 days");
        assert!(kept.exists(), "90 days");
    }

    #[test]
    fn a_file_that_cannot_be_removed_holds_up_no_other() {
        let folder = tempfile::tempdir().expect("a folder");
        let root = folder.path();
        // Listed first, so it is met before the other app's file.
        let stuck = put(root, "ledger", "2026-01-01.jsonl", 1);
        let old = put(root, "pantry", "2026-01-01.jsonl", 1);
        let big = put(root, "pantry", "2026-12-22.jsonl", 100);
        #[cfg(windows)]
        let held = {
            use std::os::windows::fs::OpenOptionsExt;
            // Shared for reading only: nobody can delete it while it is open.
            fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&stuck)
                .expect("the file")
        };
        #[cfg(unix)]
        let set = |mode: u32| {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(root.join("ledger"), fs::Permissions::from_mode(mode))
                .expect("the folder's rights");
        };
        #[cfg(unix)]
        set(0o500);
        sweep(root, day("2026-12-23"), 90, 50);
        let kept = stuck.exists();
        #[cfg(windows)]
        drop(held);
        #[cfg(unix)]
        set(0o700);
        // Root removes it all the same; then there is nothing that could hold the others up.
        assert!(kept || cfg!(unix));
        assert!(!old.exists(), "the age limit went on");
        assert!(!big.exists(), "the size limit went on");
    }

    #[test]
    fn an_export_takes_what_was_there_when_it_was_listed() {
        let folder = tempfile::tempdir().expect("a folder");
        let root = folder.path();
        let first = put(root, "pantry", "2026-12-22.jsonl", 3);
        let gone = put(root, "pantry", "2026-12-23.jsonl", 3);
        let store = Store::new(root.to_path_buf());
        let parts = store.export_all(None).expect("the list");
        // While it is read, a line comes in and a day is deleted.
        fs::write(&first, "xxxhalf a li").expect("a file");
        fs::remove_file(gone).expect("removed");
        let text = String::from_utf8(read_parts(parts).expect("read")).expect("text");
        assert_eq!(text, "{\"app\":\"pantry\",\"day\":\"2026-12-22\"}\nxxx\n");
    }

    #[test]
    fn a_day_file_holds_five_megabytes() {
        let folder = tempfile::tempdir().expect("a folder");
        let root = folder.path();
        let now = Now::read();
        let line = format!(
            r#"{{"t":{},"s":"k3f9a1","n":1,"e":"away","p":"/week","ms":6000}}"#,
            now.ms
        );
        let day = DateTime::from_timestamp_millis(i64::try_from(now.ms).expect("a time"))
            .expect("a time")
            .with_timezone(&Local)
            .date_naive();
        // Room for less than the line.
        let full = usize::try_from(DAY_BYTES).expect("a size") - line.len();
        let path = put(root, "pantry", &file_name(day), full);
        let mut store = Store::new(root.to_path_buf());
        let taken = store.take(
            "pantry",
            Level::Full,
            1,
            line.as_bytes(),
            Now { day, ..now },
        );
        assert!(matches!(taken, Ok(Taken::Full)));
        assert_eq!(fs::metadata(path).expect("the file").len(), full as u64);
    }

    #[test]
    fn the_numbers_of_the_last_sessions_are_kept() {
        let mut seen = Seen::default();
        let key = |n: u64| ("pantry".to_owned(), Session::from_random(n));
        seen.add(key(1), 5);
        assert!(seen.has(&key(1), 5));
        assert!(!seen.has(&key(1), 6));
        assert!(!seen.has(&key(2), 5));
        seen.add(key(1), 3_001);
        assert!(seen.has(&key(1), 3_001));
        for other in 2..=(SEEN_SESSIONS as u64 + 1) {
            seen.add(key(other), 1);
        }
        assert!(!seen.has(&key(1), 5), "the oldest session is forgotten");
        assert!(seen.has(&key(SEEN_SESSIONS as u64 + 1), 1));
    }
}
