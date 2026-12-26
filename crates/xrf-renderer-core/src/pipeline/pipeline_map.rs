use std::hash::Hash;

use xrf_collections::HashMap;
use xrf_collections::hash_map::Entry;
use xrf_error::{XrfError, XrfResult};

use crate::pipeline::pipeline_cache::PipelineCache;

/// Pipelines made on first use, one set per key, such as a window's format, and remade together once the cache is
/// invalidated.
///
/// A refused remake keeps the sets last made. Neither it nor a key refused on first use is tried again until the cache
/// changes.
pub struct PipelineMap<K, T> {
  pipelines: HashMap<K, T>,
  /// Error of each key refused on first use, kept until the cache changes.
  refused: HashMap<K, XrfError>,
  generation: u64,
}

impl<K: Copy + Eq + Hash, T> PipelineMap<K, T> {
  /// Creates an empty map at the current generation of `cache`.
  pub fn new(cache: &PipelineCache) -> Self {
    Self {
      pipelines: HashMap::new(),
      refused: HashMap::new(),
      generation: cache.get_generation(),
    }
  }

  /// Makes the pipelines of `key` with `make`, unless they exist or were refused since the cache last changed.
  ///
  /// # Errors
  ///
  /// Returns the error of `make`, repeated unchanged at every call until the cache changes, so a log that skips repeats
  /// shows it once.
  pub fn prepare(&mut self, key: K, make: impl FnOnce(K) -> XrfResult<T>) -> XrfResult {
    if let Entry::Vacant(entry) = self.pipelines.entry(key)
      && !self.refused.contains_key(&key)
    {
      match make(key) {
        Ok(pipelines) => {
          entry.insert(pipelines);
        }
        Err(error) => {
          self.refused.insert(key, error);
        }
      }
    }

    match self.refused.get(&key) {
      Some(refusal) => Err(refusal.clone()),
      None => Ok(()),
    }
  }

  /// Returns the pipelines of `key`, or `None` before a successful `prepare`.
  pub fn get(&self, key: &K) -> Option<&T> {
    self.pipelines.get(key)
  }

  /// Remakes every key's pipelines with `make` once `cache` has been invalidated, and lets refused keys be tried again.
  ///
  /// # Errors
  ///
  /// Returns the first error of `make`, keeping every set last made.
  pub fn refresh(&mut self, cache: &PipelineCache, mut make: impl FnMut(K) -> XrfResult<T>) -> XrfResult {
    let generation: u64 = cache.get_generation();

    if generation == self.generation {
      return Ok(());
    }

    self.generation = generation;
    self.refused.clear();
    self.pipelines = self
      .pipelines
      .keys()
      .map(|key| Ok((*key, make(*key)?)))
      .collect::<XrfResult<HashMap<K, T>>>()?;

    Ok(())
  }
}
