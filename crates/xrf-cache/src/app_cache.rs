use std::io::Result as IoResult;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use xrf_collections::BTreeMap;
use xrf_fs::{File, OpenOptions, StagedFile, TryLockError};

use crate::app_cache_eviction::AppCacheEviction;
use crate::app_cache_policy::AppCachePolicy;
use crate::app_cache_store::AppCacheStore;
use crate::derived_data_cache::DerivedDataCache;
use crate::stats::app_cache_counters::AppCacheCounters;
use crate::stats::app_cache_stats::AppCacheStats;
use crate::stats::app_cache_store_usage::AppCacheStoreUsage;
use crate::stats::app_cache_usage::AppCacheUsage;

/// Application caches, one directory per client, pruned together.
///
/// A prune removes entries unused past the policy's age, then the least recently used until all caches fit the size
/// limit. It runs only while no other instance holds the caches.
///
/// Clones share the counts of what their stores read and wrote.
#[derive(Clone, Debug)]
pub struct AppCache {
  root: PathBuf,
  /// Counters of each client whose store was opened, by its name.
  counters: Arc<Mutex<BTreeMap<String, Arc<AppCacheCounters>>>>,
}

/// Cache entry found by a prune, with its size and last use.
struct AppCacheEntry {
  path: PathBuf,
  bytes: u64,
  last_used: SystemTime,
  /// Whether this is a staged write whose process ended before publishing it.
  is_leftover: bool,
}

impl AppCache {
  /// Lock file held by the running prune.
  const LOCK_FILE: &'static str = ".lock";
  /// File whose modification time marks the last prune.
  const LAST_PRUNE_FILE: &'static str = ".tidied";
  /// Interval between prunes.
  const PRUNE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
  /// Age past which a staged write counts as left over rather than under way.
  const STAGED_WRITE_AGE: Duration = Duration::from_secs(60 * 60);

  /// Returns whether `name` is a bookkeeping file at the caches' root rather than client data.
  pub fn is_own_file(name: &str) -> bool {
    name == Self::LOCK_FILE || name == Self::LAST_PRUNE_FILE
  }

  /// Creates the caches in `root`, made on the first write. A prune deletes files in `root`'s client directories, so
  /// `root` must hold caches only.
  pub fn new(root: PathBuf) -> Self {
    Self {
      root,
      counters: Arc::default(),
    }
  }

  /// Returns the directory that holds the caches.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Returns the cache of client `name` as a store of derived data.
  pub fn open_derived_data(&self, name: &str) -> Arc<dyn DerivedDataCache> {
    Arc::new(self.get_store(name))
  }

  /// Returns the cache of client `name`.
  pub fn get_store(&self, name: &str) -> AppCacheStore {
    // A panic under the lock leaves the map without the new client, never a broken one.
    let counters: Arc<AppCacheCounters> = Arc::clone(
      self
        .counters
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(name.to_owned())
        .or_default(),
    );

    AppCacheStore::new(name, self.root.join(name), counters)
  }

  /// Returns what each client whose store was opened read and wrote since then, by its name.
  pub fn get_stats(&self) -> BTreeMap<String, AppCacheStats> {
    self
      .counters
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .map(|(name, counters)| (name.clone(), counters.get_stats()))
      .collect()
  }

  /// Measures what the caches hold on disk. It reads the metadata of every entry, so it does not belong on a thread
  /// that draws.
  pub fn measure(&self) -> AppCacheUsage {
    let now: SystemTime = SystemTime::now();

    AppCacheUsage {
      stores: self
        .list_clients()
        .into_iter()
        .filter_map(|directory| {
          let name: String = directory.file_name()?.to_string_lossy().into_owned();
          let entries: Vec<AppCacheEntry> = Self::list_entries(directory, now);

          Some((
            name,
            AppCacheStoreUsage {
              entries: entries.len() as u64,
              bytes: entries.iter().map(|entry| entry.bytes).sum(),
            },
          ))
        })
        .collect(),
      last_prune: self.get_last_prune(),
    }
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
    let eviction: AppCacheEviction = Self::prune_entries(
      self
        .list_clients()
        .into_iter()
        .flat_map(|directory| Self::list_entries(directory, now))
        .collect(),
      policy,
      now,
    );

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
    self
      .get_last_prune()
      .and_then(|pruned| pruned.elapsed().ok())
      .is_none_or(|age| age >= Self::PRUNE_INTERVAL)
  }

  /// Returns the time of the last prune, or `None` before the first.
  fn get_last_prune(&self) -> Option<SystemTime> {
    xrf_fs::metadata(self.root.join(Self::LAST_PRUNE_FILE))
      .and_then(|metadata| metadata.modified())
      .ok()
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

    // Leftovers come first, so none counts against the size limit, then the least recently used.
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

  /// Lists the clients' directories, which leaves the bookkeeping files out.
  fn list_clients(&self) -> Vec<PathBuf> {
    xrf_fs::read_dir(&self.root)
      .into_iter()
      .flatten()
      .flatten()
      .filter(|client| client.file_type().is_ok_and(|kind| kind.is_dir()))
      .map(|client| client.path())
      .collect()
  }

  /// Lists every entry and leftover staged write in a client's `directory`, skipping the writes under way at `now`.
  fn list_entries(directory: PathBuf, now: SystemTime) -> Vec<AppCacheEntry> {
    let mut pending: Vec<PathBuf> = vec![directory];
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
