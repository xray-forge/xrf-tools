use std::borrow::Cow;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;

use crate::derived_data_cache::DerivedDataCache;
use crate::derived_data_key::DerivedDataKey;

/// Data derived from game files that a [`DerivedDataCache`] can keep between runs.
///
/// A type names its inputs in the key and tells how to restore, derive and save its value; [`Self::read`] decides which
/// of them runs.
pub trait DerivedData {
  type Value;

  /// Returns what the data is, as the log names it, such as `the physics of 'zaton'`.
  fn get_label(&self) -> String;

  /// Returns the key of the data, over every input and the revision of the deriving code. It is not asked for without a
  /// cache.
  ///
  /// # Errors
  ///
  /// Returns an error when an input cannot be read.
  fn get_key(&self) -> XrfResult<DerivedDataKey>;

  /// Restores the value from `bytes` that [`Self::save`] gave in an earlier run.
  ///
  /// # Errors
  ///
  /// Returns an error for bytes that do not hold a whole value; the data is then derived again and replaced.
  fn restore(&self, bytes: Vec<u8>) -> XrfResult<Self::Value>;

  /// Derives the value from its inputs.
  ///
  /// # Errors
  ///
  /// Returns an error when the inputs do not give a value.
  fn derive(&self) -> XrfResult<Self::Value>;

  /// Returns the bytes that keep `value`.
  ///
  /// # Errors
  ///
  /// Returns an error when the value cannot be written as bytes; it is then derived again in the next run.
  fn save<'a>(&self, value: &'a Self::Value) -> XrfResult<Cow<'a, [u8]>>;

  /// Returns the value: restored from `cache`, or else derived and kept there for the next run. Without a cache it is
  /// always derived.
  ///
  /// # Errors
  ///
  /// Returns an error when the key or the value cannot be made. A cache that fails costs only the derivation.
  fn read(&self, cache: Option<&dyn DerivedDataCache>) -> XrfResult<Self::Value> {
    let kept: Option<(&dyn DerivedDataCache, DerivedDataKey)> = match cache {
      Some(cache) => Some((cache, self.get_key()?)),
      None => None,
    };

    if let Some((cache, key)) = kept
      && let Some(bytes) = cache.get(key)
    {
      match self.restore(bytes) {
        Ok(value) => return Ok(value),
        Err(error) => {
          cache.refuse(key);
          log::warn!(
            "Deriving {} again, as what the cache kept is refused: {error}",
            self.get_label()
          );
        }
      }
    }

    let started: Instant = Instant::now();
    let value: Self::Value = self.derive()?;
    let elapsed: Duration = started.elapsed();

    log::info!("Derived {} in {elapsed:.1?}", self.get_label());

    if let Some((cache, key)) = kept {
      cache.note_derived(key, elapsed);

      match self.save(&value) {
        Ok(bytes) => cache.put(key, &bytes),
        Err(error) => log::warn!(
          "Could not keep {}, so the next run derives it again: {error}",
          self.get_label()
        ),
      }
    }

    Ok(value)
  }
}
