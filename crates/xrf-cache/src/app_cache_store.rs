use std::io::{ErrorKind, Result as IoResult};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use xrf_fs::{OpenOptions, StagedFile};

use crate::derived_data_cache::DerivedDataCache;
use crate::derived_data_key::DerivedDataKey;
use crate::stats::app_cache_counters::AppCacheCounters;

/// One client's cache: a directory of entries, each written atomically. An entry's modification time is its last use,
/// set on write and refreshed on read, so prunes need no shared index.
#[derive(Clone, Debug)]
pub struct AppCacheStore {
  name: String,
  directory: PathBuf,
  counters: Arc<AppCacheCounters>,
}

impl AppCacheStore {
  /// Minimum age of the last use before a read refreshes it, so busy entries are not touched on every read.
  const USE_RESOLUTION: Duration = Duration::from_secs(60 * 60);

  /// Creates client `name`'s cache in `directory`, made on the first write, whose reads and writes `counters` count.
  pub(crate) fn new(name: &str, directory: PathBuf, counters: Arc<AppCacheCounters>) -> Self {
    Self {
      name: name.to_owned(),
      directory,
      counters,
    }
  }

  /// Returns the client's name, which is also its directory name.
  pub fn get_name(&self) -> &str {
    &self.name
  }

  /// Reads `entry` and marks it used; `None` when it is missing or unreadable.
  pub(crate) fn read(&self, entry: &str) -> Option<Vec<u8>> {
    let path: PathBuf = self.directory.join(entry);
    let bytes: Vec<u8> = match xrf_fs::read(&path) {
      Ok(bytes) => bytes,
      Err(error) if error.kind() == ErrorKind::NotFound => {
        self.counters.count_miss();

        return None;
      }
      Err(error) => {
        self.counters.count_failed_read();
        log::warn!("The {} cache's '{entry}' could not be read: {error}", self.name);

        return None;
      }
    };
    let last_used: Option<SystemTime> = xrf_fs::metadata(&path).and_then(|metadata| metadata.modified()).ok();

    self.counters.count_read(bytes.len());
    log::debug!(
      "Read the {} cache's '{entry}' ({} bytes), last used {}",
      self.name,
      bytes.len(),
      last_used
        .and_then(|time| time.elapsed().ok())
        .map_or_else(|| String::from("at an unknown time"), Self::format_age)
    );

    if last_used.is_none_or(|time| time.elapsed().is_ok_and(|age| age > Self::USE_RESOLUTION)) {
      Self::mark_used(&path);
    }

    Some(bytes)
  }

  /// Writes `bytes` as `entry`, replacing any previous entry and creating the directory when missing.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the entry cannot be written whole.
  pub(crate) fn write(&self, entry: &str, bytes: &[u8]) -> IoResult<()> {
    if let Err(error) = StagedFile::write_creating_directories(&self.directory.join(entry), bytes) {
      self.counters.count_failed_write();

      return Err(error);
    }

    self.counters.count_write(bytes.len());

    log::debug!("Wrote the {} cache's '{entry}' ({} bytes)", self.name, bytes.len());

    Ok(())
  }

  /// Sets an entry's last use to now; a failed touch only makes it expire sooner.
  fn mark_used(path: &Path) {
    let marked: IoResult<()> = OpenOptions::new()
      .write(true)
      .open(path)
      .and_then(|file| file.set_modified(SystemTime::now()));

    if let Err(error) = marked {
      log::debug!("Could not mark '{}' used: {error}", path.display());
    }
  }

  fn format_age(age: Duration) -> String {
    let hours: u64 = age.as_secs() / 3600;

    match hours {
      0 => String::from("within the hour"),
      1..24 => format!("{hours} h ago"),
      _ => format!("{} days ago", hours / 24),
    }
  }
}

/// Keeps each key's data as the entry `<key>.bin`.
impl DerivedDataCache for AppCacheStore {
  fn get(&self, key: DerivedDataKey) -> Option<Vec<u8>> {
    self.read(&key.format_entry())
  }

  fn refuse(&self, key: DerivedDataKey) {
    self.counters.count_refused();
    log::debug!(
      "The {} cache's '{}' was refused by its client",
      self.name,
      key.format_entry()
    );
  }

  fn note_derived(&self, _key: DerivedDataKey, elapsed: Duration) {
    self.counters.count_derived(elapsed);
  }

  fn put(&self, key: DerivedDataKey, bytes: &[u8]) {
    let entry: String = key.format_entry();

    if let Err(error) = self.write(&entry, bytes) {
      log::warn!(
        "The {} cache's '{entry}' was not kept, so a later run derives it again: {error}",
        self.name
      );
    }
  }
}
