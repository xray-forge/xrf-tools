use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Result as IoResult;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use xrf_utils::StagedFile;

use crate::app_cache_policy::AppCachePolicy;
use crate::app_cache_store::AppCacheStore;
use crate::app_cache_tidy::AppCacheTidy;

/// Application caches, one folder per client, tidied together. A tidy removes entries unused past the policy's age,
/// then the least recently used until all caches fit the size limit. It runs at most once a day unless forced, and only
/// while no other instance holds the caches.
#[derive(Clone, Debug)]
pub struct AppCache {
  root: PathBuf,
}

/// Cache entry found by a tidy, with its size and last use.
struct AppCacheEntry {
  path: PathBuf,
  bytes: u64,
  last_used: SystemTime,
}

impl AppCache {
  /// Lock file held by the running tidy.
  const LOCK_FILE: &'static str = ".lock";
  /// File whose modification time marks the last tidy.
  const TIDIED_FILE: &'static str = ".tidied";
  /// Interval between tidies.
  const TIDY_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

  /// Returns whether `name` is a bookkeeping file at the caches' root rather than client data.
  pub fn is_own_file(name: &str) -> bool {
    name == Self::LOCK_FILE || name == Self::TIDIED_FILE
  }

  /// Creates the caches in `root`, made on the first write. A tidy deletes files in `root`'s client folders, so `root`
  /// must hold caches only.
  pub fn new(root: PathBuf) -> Self {
    Self { root }
  }

  /// Returns the cache of client `name`.
  pub fn get_store(&self, name: &str) -> AppCacheStore {
    AppCacheStore::new(name, self.root.join(name))
  }

  /// Tidies the caches by `policy` when a tidy is due or `is_forced`. Skips the tidy when another instance holds the
  /// lock.
  pub fn tidy(&self, policy: AppCachePolicy, is_forced: bool) -> AppCacheTidy {
    if !is_forced && !self.is_tidy_due() {
      return AppCacheTidy::default();
    }

    let Some(lock) = self.try_lock() else {
      return AppCacheTidy::default();
    };
    let tidy: AppCacheTidy = Self::tidy_entries(self.list_entries(), policy, SystemTime::now());

    if let Err(error) = StagedFile::write(&self.root.join(Self::TIDIED_FILE), &[]) {
      log::warn!("Could not note when the caches were tidied: {error}");
    }

    drop(lock);

    log::info!(
      "Tidied the caches: removed {} entries ({} bytes), kept {} ({} bytes), by {} days unused and {} bytes at most",
      tidy.removed_entries,
      tidy.removed_bytes,
      tidy.kept_entries,
      tidy.kept_bytes,
      policy.unused_days,
      policy.size_limit
    );

    tidy
  }

  /// Returns whether no tidy ran within the interval.
  fn is_tidy_due(&self) -> bool {
    fs::metadata(self.root.join(Self::TIDIED_FILE))
      .and_then(|metadata| metadata.modified())
      .ok()
      .and_then(|tidied| tidied.elapsed().ok())
      .is_none_or(|age| age >= Self::TIDY_INTERVAL)
  }

  /// Takes the caches' lock, held while the returned file lives; `None` when another instance holds it.
  fn try_lock(&self) -> Option<File> {
    let file: IoResult<File> = fs::create_dir_all(&self.root).and_then(|()| {
      OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(self.root.join(Self::LOCK_FILE))
    });

    match file {
      Ok(file) => match file.try_lock() {
        Ok(()) => Some(file),
        Err(TryLockError::WouldBlock) => {
          log::info!("Another instance is tidying the caches; left to it");

          None
        }
        Err(TryLockError::Error(error)) => {
          log::warn!("Could not lock the caches to tidy them: {error}");

          None
        }
      },
      Err(error) => {
        log::warn!("Could not open the caches' lock: {error}");

        None
      }
    }
  }

  /// Removes entries unused past the policy's age, then the least recently used until the rest fit the size limit. An
  /// entry that cannot be removed counts as kept.
  fn tidy_entries(mut entries: Vec<AppCacheEntry>, policy: AppCachePolicy, now: SystemTime) -> AppCacheTidy {
    let unused: Duration = Duration::from_secs(u64::from(policy.unused_days) * 24 * 60 * 60);
    let mut tidy: AppCacheTidy = AppCacheTidy {
      is_done: true,
      ..AppCacheTidy::default()
    };

    // Oldest use first, so the size limit takes the least recently used.
    entries.sort_by_key(|entry| entry.last_used);

    let mut held: u64 = entries.iter().map(|entry| entry.bytes).sum();

    for entry in entries {
      let is_stale: bool = now.duration_since(entry.last_used).is_ok_and(|age| age > unused);

      if (is_stale || held > policy.size_limit) && Self::remove(&entry.path) {
        held -= entry.bytes;
        tidy.removed_entries += 1;
        tidy.removed_bytes += entry.bytes;
      } else {
        tidy.kept_entries += 1;
        tidy.kept_bytes += entry.bytes;
      }
    }

    tidy
  }

  /// Lists every client entry, skipping bookkeeping files and staged writes.
  fn list_entries(&self) -> Vec<AppCacheEntry> {
    let Ok(clients) = fs::read_dir(&self.root) else {
      return Vec::new();
    };
    let mut pending: Vec<PathBuf> = clients
      .flatten()
      .filter(|client| client.file_type().is_ok_and(|kind| kind.is_dir()))
      .map(|client| client.path())
      .collect();
    let mut entries: Vec<AppCacheEntry> = Vec::new();

    while let Some(directory) = pending.pop() {
      let Ok(children) = fs::read_dir(&directory) else {
        continue;
      };

      for child in children.flatten() {
        let Ok(metadata) = child.metadata() else {
          continue;
        };

        if metadata.is_dir() {
          pending.push(child.path());
        } else if !StagedFile::is_sibling(&child.file_name()) {
          entries.push(AppCacheEntry {
            path: child.path(),
            bytes: metadata.len(),
            last_used: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
          });
        }
      }
    }

    entries
  }

  fn remove(path: &Path) -> bool {
    match fs::remove_file(path) {
      Ok(()) => true,
      Err(error) => {
        log::debug!("Could not remove the cache entry '{}': {error}", path.display());

        false
      }
    }
  }
}
