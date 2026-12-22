//! The gallery's `dist` shared by the test programs of one checkout (there is one folder per
//! checkout): it is built under a file lock, so two programs started side by side build it once
//! and never at the same time, and each run serves a folder of its own, so a later rebuild does
//! not change the files under a run that is going on. That folder links to the built files (trunk
//! replaces a dist's files, it does not write into them), so it costs no copy of them.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The file in a run's copy that its program holds locked for as long as it lives.
const IN_USE: &str = ".in-use";

/// The lock on `path` (made when it is not there), held until the file is dropped. It waits for
/// whoever holds it, in this program or another.
fn lock(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    file.lock()?;
    Ok(file)
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The newest source the `dist` was built from, or `None` when there is no `dist`. The stamp of
/// the harness's own build holds what that build saw when it began, so a source saved while it ran
/// is still newer. A `dist` built by hand since (its index is newer than the stamp) says only when
/// it was written.
fn built_from(dist: &Path, stamp: &Path) -> Option<SystemTime> {
    let index = modified(&dist.join("index.html"))?;
    let seen = std::fs::read_to_string(stamp)
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok())
        .map(|nanos| UNIX_EPOCH + Duration::from_nanos(nanos));
    match (modified(stamp), seen) {
        (Some(written), Some(seen)) if written >= index => Some(seen),
        _ => Some(index),
    }
}

/// Holds `lock_file`, builds `dist` with `build` when it is missing or older than its newest
/// source, and then runs `then` with the lock still held.
pub(crate) fn locked_build<T>(
    lock_file: &Path,
    dist: &Path,
    stamp: &Path,
    newest_source: impl Fn() -> Option<SystemTime>,
    build: impl FnOnce() -> Result<(), String>,
    then: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    let _held =
        lock(lock_file).map_err(|e| format!("the gallery's lock {}: {e}", lock_file.display()))?;
    let sources = newest_source();
    let fresh = matches!((built_from(dist, stamp), sources), (Some(b), Some(s)) if b >= s);
    if !fresh {
        build()?;
        if let Some(since) = sources.and_then(|s| s.duration_since(UNIX_EPOCH).ok()) {
            std::fs::write(stamp, since.as_nanos().to_string())
                .map_err(|e| format!("the gallery's stamp {}: {e}", stamp.display()))?;
        }
    }
    then(dist)
}

/// The files of `from` in `to`: a hard link to each, a copy where the file system gives none (a
/// target folder on another disk).
fn link_folder(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            link_folder(&entry.path(), &target)?;
        } else if std::fs::hard_link(entry.path(), &target).is_err() {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Whether a program still holds the copy `run`.
fn in_use(run: &Path) -> bool {
    match File::open(run.join(IN_USE)) {
        Ok(file) => file.try_lock().is_err(),
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    }
}

/// The files of `dist` in a folder of their own under `home`, and the lock that says it is in use (keep
/// it as long as the copy is served). The copies of runs that have ended are removed.
pub(crate) fn snapshot(dist: &Path, home: &Path) -> io::Result<(PathBuf, File)> {
    std::fs::create_dir_all(home)?;
    // Two checkouts may share a target folder: making and removing copies takes turns.
    let _turn = lock(&home.join(".lock"))?;
    for entry in std::fs::read_dir(home)?.filter_map(Result::ok) {
        let run = entry.path();
        if run.is_dir() && !in_use(&run) {
            let _ = std::fs::remove_dir_all(&run);
        }
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let run = home.join(format!("{}-{now}", std::process::id()));
    std::fs::create_dir_all(&run)?;
    let held = lock(&run.join(IN_USE))?;
    link_folder(dist, &run)?;
    Ok((run, held))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A gallery of its own: a source file, and the places of the lock, the dist and the stamp.
    struct Gallery {
        folder: tempfile::TempDir,
        builds: AtomicUsize,
        running: AtomicUsize,
    }

    impl Gallery {
        fn new() -> Gallery {
            let folder = tempfile::tempdir().expect("a folder");
            std::fs::write(folder.path().join("source.rs"), "fn a() {}").expect("a source");
            Gallery {
                folder,
                builds: AtomicUsize::new(0),
                running: AtomicUsize::new(0),
            }
        }

        fn at(&self, name: &str) -> PathBuf {
            self.folder.path().join(name)
        }

        /// What `gallery_dist` does, with a build that takes `took` and runs `during` in it.
        fn dist(&self, took: Duration, during: impl FnOnce()) -> PathBuf {
            let dist = self.at("dist");
            locked_build(
                &self.at("lock"),
                &dist,
                &self.at("stamp"),
                || modified(&self.at("source.rs")),
                || {
                    assert_eq!(
                        self.running.fetch_add(1, Ordering::SeqCst),
                        0,
                        "two builds at once"
                    );
                    self.builds.fetch_add(1, Ordering::SeqCst);
                    during();
                    std::thread::sleep(took);
                    std::fs::create_dir_all(dist.join("sub")).map_err(|e| e.to_string())?;
                    std::fs::write(dist.join("index.html"), "built").map_err(|e| e.to_string())?;
                    std::fs::write(dist.join("sub").join("a.js"), "a")
                        .map_err(|e| e.to_string())?;
                    self.running.fetch_sub(1, Ordering::SeqCst);
                    Ok(())
                },
                |dist| Ok(dist.to_path_buf()),
            )
            .expect("a dist")
        }

        fn builds(&self) -> usize {
            self.builds.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn two_that_start_together_build_once() {
        let gallery = Gallery::new();
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| gallery.dist(Duration::from_millis(300), || {}));
            }
        });
        assert_eq!(gallery.builds(), 1);
    }

    #[test]
    fn a_source_saved_while_the_build_ran_is_built_again() {
        let gallery = Gallery::new();
        let pause = || std::thread::sleep(Duration::from_millis(30));
        pause();
        gallery.dist(Duration::from_millis(30), || {
            std::fs::write(gallery.at("source.rs"), "fn b() {}").expect("an edit");
        });
        gallery.dist(Duration::ZERO, || {});
        assert_eq!(gallery.builds(), 2, "the edit is not in the first build");
        gallery.dist(Duration::ZERO, || {});
        assert_eq!(gallery.builds(), 2, "nothing changed since");
    }

    #[test]
    fn a_dist_built_by_hand_is_used_as_it_is() {
        let gallery = Gallery::new();
        gallery.dist(Duration::ZERO, || {});
        std::thread::sleep(Duration::from_millis(30));
        std::fs::write(gallery.at("source.rs"), "fn c() {}").expect("an edit");
        std::thread::sleep(Duration::from_millis(30));
        // trunk by hand: the index is written after the edit, the harness's stamp is old.
        std::fs::write(gallery.at("dist").join("index.html"), "by hand").expect("a build");
        gallery.dist(Duration::ZERO, || {});
        assert_eq!(gallery.builds(), 1);
    }

    #[test]
    fn a_run_keeps_its_copy_and_the_copies_of_ended_runs_go() {
        let gallery = Gallery::new();
        let dist = gallery.dist(Duration::ZERO, || {});
        let home = gallery.at("runs");
        let (first, held) = snapshot(&dist, &home).expect("a copy");
        // As trunk rebuilds: the old file goes, a new one takes its name.
        std::fs::remove_file(dist.join("index.html")).expect("the old build goes");
        std::fs::write(dist.join("index.html"), "another build").expect("a rebuild");
        let (second, _second_held) = snapshot(&dist, &home).expect("a second copy");
        let index = |run: &Path| std::fs::read_to_string(run.join("index.html")).expect("an index");
        assert_eq!(index(&first), "built");
        assert_eq!(index(&second), "another build");
        assert!(first.join("sub").join("a.js").is_file());
        drop(held);
        let (_third, _third_held) = snapshot(&dist, &home).expect("a third copy");
        assert!(!first.exists(), "the run that ended left its copy");
        assert!(second.exists(), "a run that goes on lost its copy");
    }
}
