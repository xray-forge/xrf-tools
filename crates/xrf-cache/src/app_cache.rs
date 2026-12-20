use std::io::Result as IoResult;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use xrf_fs::{File, OpenOptions, StagedFile, TryLockError};

use crate::app_cache_eviction::AppCacheEviction;
use crate::app_cache_policy::AppCachePolicy;
use crate::app_cache_store::AppCacheStore;
use crate::derived_data_cache::DerivedDataCache;
use crate::derived_data_hierarchy::DerivedDataHierarchy;
use crate::packaged_derived_data::PackagedDerivedData;

/// Application caches, one directory per client, pruned together. A prune removes entries unused past the policy's age,
/// then the least recently used until all caches fit the size limit. It runs only while no other instance holds the
/// caches. Derived data packaged with the application, where it is, is read beneath what the caches keep.
#[derive(Clone, Debug)]
pub struct AppCache {
  root: PathBuf,
  /// The directory holding derived data packaged with the application, one directory per client.
  packaged: Option<PathBuf>,
}

/// Cache entry found by a prune, with its size and last use.
struct AppCacheEntry {
  path: PathBuf,
  bytes: u64,
  last_used: SystemTime,
  /// Whether it is a staged write whose process ended before publishing it, which nothing will read.
  is_leftover: bool,
}

impl AppCache {
  /// Lock file held by the running prune.
  const LOCK_FILE: &'static str = ".lock";
  /// File whose modification time marks the last prune, named `.tidied` as existing cache directories hold it.
  const LAST_PRUNE_FILE: &'static str = ".tidied";
  /// Interval between prunes.
  const PRUNE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
  /// Age past which a staged write is a leftover of a process that ended while writing, not a write under way.
  const STAGED_WRITE_AGE: Duration = Duration::from_secs(60 * 60);

  /// Returns whether `name` is a bookkeeping file at the caches' root rather than client data.
  pub fn is_own_file(name: &str) -> bool {
    name == Self::LOCK_FILE || name == Self::LAST_PRUNE_FILE
  }

  /// Creates the caches in `root`, made on the first write. A prune deletes files in `root`'s client directories, so
  /// `root` must hold caches only.
  pub fn new(root: PathBuf) -> Self {
    Self { root, packaged: None }
  }

  /// Reads derived data packaged with the application in `directory`, one directory per client, beneath what each
  /// client's cache keeps ([`Self::open_derived_data`]).
  pub fn with_packaged(mut self, directory: PathBuf) -> Self {
    self.packaged = Some(directory);
    self
  }

  /// The derived data of client `name`: its cache, over what was packaged for it where the application packages any,
  /// which a host hands each system that derives data.
  pub fn open_derived_data(&self, name: &str) -> Arc<dyn DerivedDataCache> {
    let store: Arc<dyn DerivedDataCache> = Arc::new(self.get_store(name));

    match &self.packaged {
      Some(packaged) => Arc::new(DerivedDataHierarchy::new(vec![
        store,
        Arc::new(PackagedDerivedData::new(packaged.join(name))),
      ])),
      None => store,
    }
  }

  /// Returns the cache of client `name`.
  pub fn get_store(&self, name: &str) -> AppCacheStore {
    AppCacheStore::new(name, self.root.join(name))
  }

  /// Prunes the caches by `policy` where none ran within the day.
  pub fn prune_if_due(&self, policy: AppCachePolicy) -> AppCacheEviction {
    if self.is_prune_due() {
      self.prune(policy)
    } else {
      AppCacheEviction::default()
    }
  }

  /// Prunes the caches by `policy` now. Skips the prune when another instance holds the lock.
  pub fn prune(&self, policy: AppCachePolicy) -> AppCacheEviction {
    let Some(lock) = self.try_lock() else {
      return AppCacheEviction::default();
    };
    let now: SystemTime = SystemTime::now();
    let eviction: AppCacheEviction = Self::prune_entries(self.list_entries(now), policy, now);

    if let Err(error) = StagedFile::write(&self.root.join(Self::LAST_PRUNE_FILE), &[]) {
      log::warn!("Could not note when the caches were pruned: {error}");
    }

    drop(lock);

    log::info!(
      "Pruned the caches: removed {} entries ({} bytes), kept {} ({} bytes), by {} days unused and {} bytes at most",
      eviction.removed_entries,
      eviction.removed_bytes,
      eviction.kept_entries,
      eviction.kept_bytes,
      policy.unused_days,
      policy.size_limit
    );

    eviction
  }

  /// Returns whether no prune ran within the interval.
  fn is_prune_due(&self) -> bool {
    xrf_fs::metadata(self.root.join(Self::LAST_PRUNE_FILE))
      .and_then(|metadata| metadata.modified())
      .ok()
      .and_then(|pruned| pruned.elapsed().ok())
      .is_none_or(|age| age >= Self::PRUNE_INTERVAL)
  }

  /// Takes the caches' lock, held while the returned file lives; `None` when another instance holds it.
  fn try_lock(&self) -> Option<File> {
    let file: IoResult<File> = xrf_fs::create_dir_all(&self.root).and_then(|()| {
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
          log::info!("Another instance is pruning the caches; left to it");

          None
        }
        Err(TryLockError::Error(error)) => {
          log::warn!("Could not lock the caches to prune them: {error}");

          None
        }
      },
      Err(error) => {
        log::warn!("Could not open the caches' lock: {error}");

        None
      }
    }
  }

  /// Removes leftover staged writes and entries unused past the policy's age, then the least recently used until the
  /// rest fit the size limit. An entry that cannot be removed counts as kept.
  fn prune_entries(mut entries: Vec<AppCacheEntry>, policy: AppCachePolicy, now: SystemTime) -> AppCacheEviction {
    let unused: Duration = Duration::from_secs(u64::from(policy.unused_days) * 24 * 60 * 60);
    let mut eviction: AppCacheEviction = AppCacheEviction {
      is_done: true,
      ..AppCacheEviction::default()
    };

    // Leftovers first, so none is held against the size limit while an entry goes in its place; then the oldest use
    // first, so the limit takes the least recently used.
    entries.sort_by_key(|entry| (!entry.is_leftover, entry.last_used));

    let mut held: u64 = entries.iter().map(|entry| entry.bytes).sum();

    for entry in entries {
      let is_stale: bool = now.duration_since(entry.last_used).is_ok_and(|age| age > unused);

      if (entry.is_leftover || is_stale || held > policy.size_limit) && Self::remove(&entry.path) {
        held -= entry.bytes;
        eviction.removed_entries += 1;
        eviction.removed_bytes += entry.bytes;
      } else {
        eviction.kept_entries += 1;
        eviction.kept_bytes += entry.bytes;
      }
    }

    eviction
  }

  /// Lists every client entry and leftover staged write, skipping bookkeeping files and the writes under way at `now`.
  fn list_entries(&self, now: SystemTime) -> Vec<AppCacheEntry> {
    let Ok(clients) = xrf_fs::read_dir(&self.root) else {
      return Vec::new();
    };
    let mut pending: Vec<PathBuf> = clients
      .flatten()
      .filter(|client| client.file_type().is_ok_and(|kind| kind.is_dir()))
      .map(|client| client.path())
      .collect();
    let mut entries: Vec<AppCacheEntry> = Vec::new();

    while let Some(directory) = pending.pop() {
      let Ok(children) = xrf_fs::read_dir(&directory) else {
        continue;
      };

      for child in children.flatten() {
        let Ok(metadata) = child.metadata() else {
          continue;
        };

        if metadata.is_dir() {
          pending.push(child.path());

          continue;
        }

        let last_used: SystemTime = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let is_staged: bool = StagedFile::is_sibling(&child.file_name());
        let is_leftover: bool = is_staged
          && now
            .duration_since(last_used)
            .is_ok_and(|age| age > Self::STAGED_WRITE_AGE);

        if !is_staged || is_leftover {
          entries.push(AppCacheEntry {
            path: child.path(),
            bytes: metadata.len(),
            last_used,
            is_leftover,
          });
        }
      }
    }

    entries
  }

  fn remove(path: &Path) -> bool {
    match xrf_fs::remove_file(path) {
      Ok(()) => true,
      Err(error) => {
        log::debug!("Could not remove the cache entry '{}': {error}", path.display());

        false
      }
    }
  }
}
