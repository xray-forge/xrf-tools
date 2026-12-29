use xrf_renderer_contract::RenderStreamingPoolReport;

use crate::scene::streaming_pool_candidate::StreamingPoolCandidate;

/// Streaming pool, which keeps released resources until its size is exceeded, then evicts the least recently used
/// first. Its owner may ask for more to go, as when the GPU runs short.
///
/// Resources in use are never evicted, so they alone may exceed the pool, with one warning each time.
pub(crate) struct StreamingPool {
  /// Plural name of its content, for the warning.
  what: &'static str,
  /// Size in bytes; `None` until first set, which means no limit.
  size: Option<u64>,
  /// Bytes held, in use and released.
  held: u64,
  /// Released bytes held, as of the last eviction.
  released: u64,
  /// Whether it already warned that resources in use exceed it, since it last fitted.
  is_overrun: bool,
}

impl StreamingPool {
  pub(crate) fn new(what: &'static str) -> Self {
    Self {
      what,
      size: None,
      held: 0,
      released: 0,
      is_overrun: false,
    }
  }

  /// Sets the pool's size in bytes.
  pub(crate) fn resize(&mut self, size: u64) {
    self.size = Some(size);
  }

  /// Sets the bytes held, in use and released.
  pub(crate) fn hold(&mut self, held: u64) {
    self.held = held;
  }

  /// Returns the keys of the `released` candidates to evict, the least recently used first: `least` of them whatever
  /// the pools hold, then more until every one of `pools` fits.
  ///
  /// Past `least`, a candidate is evicted only if it frees bytes in a pool that is still exceeded. Updates the held and
  /// released bytes of each pool.
  pub(crate) fn evict<K, T: Ord, const N: usize>(
    mut released: Vec<StreamingPoolCandidate<K, T, N>>,
    mut pools: [&mut Self; N],
    least: usize,
  ) -> Vec<K> {
    released.sort_by(|older, newer| older.last_used.cmp(&newer.last_used));

    for (index, pool) in pools.iter_mut().enumerate() {
      pool.released = released.iter().map(|candidate| candidate.bytes[index]).sum();
    }

    let mut evicted: Vec<K> = Vec::new();

    for StreamingPoolCandidate { key, bytes, .. } in released {
      if evicted.len() >= least {
        if pools.iter().all(|pool| !pool.is_passed()) {
          break;
        }

        if !pools.iter().zip(bytes).any(|(pool, held)| pool.is_passed() && held > 0) {
          continue;
        }
      }

      for (pool, bytes) in pools.iter_mut().zip(bytes) {
        pool.held = pool.held.saturating_sub(bytes);
        pool.released = pool.released.saturating_sub(bytes);
      }

      evicted.push(key);
    }

    evicted
  }

  /// Warns once when resources in use alone exceed the pool at the last `evict`, until the pool has fitted again.
  pub(crate) fn warn_overrun(&mut self) {
    let is_overrun: bool = self.is_passed();

    if is_overrun && !self.is_overrun {
      log::warn!(
        "The {} in use hold {:.1} MiB, past their streaming pool of {:.1} MiB",
        self.what,
        self.held as f64 / 1_048_576.0,
        self.size.unwrap_or_default() as f64 / 1_048_576.0
      );
    }

    self.is_overrun = is_overrun;
  }

  /// Reports the pool for the memory reports, or `None` before its size is set.
  pub(crate) fn report(&self) -> Option<RenderStreamingPoolReport> {
    Some(RenderStreamingPoolReport {
      size: self.size?,
      held: self.held,
      released: self.released,
    })
  }

  /// Returns whether the pool holds more than its size.
  fn is_passed(&self) -> bool {
    self.size.is_some_and(|size| self.held > size)
  }
}
