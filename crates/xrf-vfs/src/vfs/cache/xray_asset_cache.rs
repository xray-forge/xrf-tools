use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use xrf_error::XrfResult;

use crate::asset::XrayAssetType;
use crate::input::XrayRevision;
use crate::source::XrayFileStamp;
use crate::vfs::cache::entries::XrayCacheEntries;
use crate::vfs::cache::flight::{XrayCacheFlightClaim, XrayCacheFlights};
use crate::vfs::cache::{XrayCacheKey, XrayCachePolicy, XrayCacheStats, XrayStampedCopy};

/// Parsed assets shared by a VFS snapshot and its forks, so reading the same copy again costs a hash lookup.
///
/// # Statistics
///
/// Only [`Self::get_or_load`] counts: a miss is a read that ran the load, and a hit is one that did not. Their sum is
/// the number of parse requests, which depends on the inputs alone.
#[derive(Debug, Default)]
pub(crate) struct XrayAssetCache {
  policy: XrayCachePolicy,
  entries: RwLock<XrayCacheEntries>,
  flights: XrayCacheFlights,
  hits: AtomicU64,
  misses: AtomicU64,
  refused: AtomicU64,
  /// Whether the budget has made the store drop or refuse a value; the policy may ask for one warning then.
  has_been_full: AtomicBool,
  /// Last project revision issued in this lineage, so two changes branched from one snapshot never share a revision,
  /// and so never a key.
  issued: AtomicU64,
}

impl XrayAssetCache {
  pub(crate) fn new(policy: XrayCachePolicy) -> Self {
    Self {
      policy,
      ..Default::default()
    }
  }

  pub(crate) fn get_policy(&self) -> &XrayCachePolicy {
    &self.policy
  }

  /// Issues the revision of a change to a snapshot at `current`, above it and above every revision issued before.
  pub(crate) fn issue_revision(&self, current: XrayRevision) -> XrayRevision {
    let next = |last: u64| last.max(current.get()) + 1;
    let last: u64 = self
      .issued
      .try_update(Ordering::SeqCst, Ordering::SeqCst, |last| Some(next(last)))
      .unwrap_or_else(|last| last);

    XrayRevision::from_count(next(last))
  }

  /// Returns a retained value without counting it in the statistics.
  #[cfg(test)]
  pub(crate) fn get<T: Send + Sync + 'static>(&self, key: &XrayCacheKey) -> Option<Arc<T>> {
    self.peek(key)
  }

  /// Returns a retained value, or loads it once for every thread asking for it at the same time.
  ///
  /// `load` returns the parsed value, its source length and, for a loose copy, its file's stamp. Two threads missing
  /// one retained key run one load and count one miss and one hit, as two sequential reads would.
  ///
  /// # Errors
  ///
  /// Returns the error of `load`. Failures are neither retained nor shared: a waiter whose owner failed loads again and
  /// reports its own error.
  pub(crate) fn get_or_load<T, F>(&self, key: XrayCacheKey, kind: XrayAssetType, load: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce() -> XrfResult<(T, u64, Option<XrayFileStamp>)>,
  {
    // Nothing of this kind is retained, so a waiter would find nothing to be served.
    if !self.policy.is_allowed(kind) {
      return self.load_uncoordinated(load);
    }

    if let Some(retained) = self.serve_retained::<T>(&key) {
      return Ok(retained);
    }

    match self.flights.claim(&key) {
      // `_guard` must stay bound: dropping it at the end of this arm releases the waiters, while `_` would release them
      // before the value is retained.
      XrayCacheFlightClaim::Owned(_guard) => {
        // Retained while this reader was claiming the load, so it is a hit.
        if let Some(retained) = self.serve_retained::<T>(&key) {
          return Ok(retained);
        }

        let (value, bytes, stamp) = self.load_and_count(load)?;

        self.retain(key, kind, bytes, stamp, Arc::clone(&value));

        Ok(value)
      }
      XrayCacheFlightClaim::Waiting(flight) => {
        flight.wait();

        match self.serve_retained::<T>(&key) {
          Some(retained) => Ok(retained),
          // Nothing was retained, so the owner failed.
          None => self.load_uncoordinated(load),
        }
      }
      XrayCacheFlightClaim::Reentrant => self.load_uncoordinated(load),
    }
  }

  /// Retains a parsed value when the policy allows its kind and it fits the budget.
  #[cfg(test)]
  pub(crate) fn insert<T: Send + Sync + 'static>(
    &self,
    key: XrayCacheKey,
    kind: XrayAssetType,
    bytes: u64,
    value: Arc<T>,
  ) {
    self.retain(key, kind, bytes, None, value);
  }

  /// Drops every value retained for one copy, of any type and revision, and returns their number.
  pub(crate) fn forget_copy(&self, opening: u64, path: &str) -> usize {
    // todo: Index the keys by copy, so a change of many files stops scanning every retained value once per file.
    self.write_entries().retain(|key, _| !key.is_copy(opening, path))
  }

  /// Lists the loose copies behind the retained values of the openings `is_listed` accepts, with their stamps. A copy
  /// parsed as two types is listed twice.
  pub(crate) fn list_stamped(&self, is_listed: impl Fn(u64) -> bool) -> Vec<XrayStampedCopy> {
    self
      .read_entries()
      .map
      .iter()
      .filter(|(key, _)| is_listed(key.get_opening()))
      .filter_map(|(key, entry)| {
        Some(XrayStampedCopy {
          opening: key.get_opening(),
          path: key.get_path().to_owned(),
          revision: key.get_revision(),
          stamp: entry.stamp?,
        })
      })
      .collect()
  }

  /// Drops every value no caller holds and returns their number.
  #[cfg(test)]
  pub(crate) fn clean_unreferenced(&self) -> usize {
    self
      .write_entries()
      .retain(|_, entry| Arc::strong_count(&entry.value) > 1)
  }

  pub(crate) fn get_stats(&self) -> XrayCacheStats {
    let entries = self.read_entries();

    XrayCacheStats {
      entries: entries.map.len(),
      bytes: entries.bytes,
      hits: self.hits.load(Ordering::Relaxed),
      misses: self.misses.load(Ordering::Relaxed),
      refused: self.refused.load(Ordering::Relaxed),
    }
  }

  /// Returns a retained value and counts a hit.
  fn serve_retained<T: Send + Sync + 'static>(&self, key: &XrayCacheKey) -> Option<Arc<T>> {
    let retained: Arc<T> = self.peek(key)?;

    self.hits.fetch_add(1, Ordering::Relaxed);

    Some(retained)
  }

  /// Runs the load and counts a miss, even when it fails.
  ///
  /// # Errors
  ///
  /// Returns the error of `load`.
  fn load_and_count<T, F>(&self, load: F) -> XrfResult<(Arc<T>, u64, Option<XrayFileStamp>)>
  where
    T: Send + Sync + 'static,
    F: FnOnce() -> XrfResult<(T, u64, Option<XrayFileStamp>)>,
  {
    self.misses.fetch_add(1, Ordering::Relaxed);

    let (value, bytes, stamp) = load()?;

    Ok((Arc::new(value), bytes, stamp))
  }

  /// Loads for this reader alone, without retaining or sharing the value.
  ///
  /// # Errors
  ///
  /// Returns the error of `load`.
  fn load_uncoordinated<T, F>(&self, load: F) -> XrfResult<Arc<T>>
  where
    T: Send + Sync + 'static,
    F: FnOnce() -> XrfResult<(T, u64, Option<XrayFileStamp>)>,
  {
    Ok(self.load_and_count(load)?.0)
  }

  /// Returns a retained value without counting it.
  fn peek<T: Send + Sync + 'static>(&self, key: &XrayCacheKey) -> Option<Arc<T>> {
    self
      .read_entries()
      .map
      .get(key)
      .and_then(|entry| Arc::clone(&entry.value).downcast::<T>().ok())
  }

  /// Retains a value, subject to the policy and the budget.
  fn retain<T: Send + Sync + 'static>(
    &self,
    key: XrayCacheKey,
    kind: XrayAssetType,
    bytes: u64,
    stamp: Option<XrayFileStamp>,
    value: Arc<T>,
  ) {
    if !self.policy.is_allowed(kind) {
      return;
    }

    let mut entries = self.write_entries();

    if let Some(budget) = self.policy.get_budget() {
      if entries.bytes + bytes > budget {
        self.report_full((entries.bytes, bytes), budget);
        entries.evict_for(bytes, budget);
      }

      // Still over budget with only held values left, so this one is not retained. The caller already has it, and a
      // later read parses it again.
      if entries.bytes + bytes > budget {
        self.refused.fetch_add(1, Ordering::Relaxed);

        return;
      }
    }

    entries.insert(key, value, bytes, stamp);
  }

  /// Records that a value of `bytes` does not fit beside the `held` bytes under `budget`, and warns the first time when
  /// the policy asks.
  fn report_full(&self, (held, bytes): (u64, u64), budget: u64) {
    const MEBIBYTE: u64 = 1024 * 1024;

    if !self.has_been_full.swap(true, Ordering::Relaxed) && self.policy.warns_when_full() {
      log::warn!(
        "The file cache reached its budget of {} MiB, holding {} MiB and asked to keep {} bytes more: from now it drops \
         or refuses values, each parsed again when read",
        budget / MEBIBYTE,
        held / MEBIBYTE,
        bytes
      );
    }
  }

  /// Returns whether the budget has made the store drop or refuse a value.
  #[cfg(test)]
  pub(crate) fn has_been_full(&self) -> bool {
    self.has_been_full.load(Ordering::Relaxed)
  }

  fn read_entries(&self) -> RwLockReadGuard<'_, XrayCacheEntries> {
    self.entries.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_entries(&self) -> RwLockWriteGuard<'_, XrayCacheEntries> {
    self.entries.write().unwrap_or_else(PoisonError::into_inner)
  }
}
