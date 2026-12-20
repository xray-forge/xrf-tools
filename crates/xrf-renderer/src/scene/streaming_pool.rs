use xrf_renderer_contract::RenderStreamingPoolReport;

/// One streaming pool, as texture streaming pools keep what no level uses any more: what is released stays while the
/// pool holds it, and goes oldest first once the pool is passed or the GPU runs short. What is in use never goes, so it
/// alone may pass the pool, which it warns of once each time.
pub(crate) struct StreamingPool {
  /// What it holds, in the plural, for its warning.
  what: &'static str,
  /// Bytes it may hold; none before it is first sized, which holds anything.
  size: Option<u64>,
  /// Bytes it holds now, in use and released.
  held: u64,
  /// Bytes of what it holds that is released, as the last eviction left it.
  released: u64,
  /// Whether it warned that what is in use alone passes it, since it last fitted.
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

  /// Holds it to `size` bytes from now on.
  pub(crate) fn resize(&mut self, size: u64) {
    self.size = Some(size);
  }

  /// Bytes it holds now, in use and released.
  pub(crate) fn hold(&mut self, held: u64) {
    self.held = held;
  }

  /// Of the `released` items, each a key, when it was released, and its bytes in each of `pools`, those to let go,
  /// oldest first, until every pool fits; every one where `is_short`. Each pool then holds what stays, and of it the
  /// released items' bytes left.
  pub(crate) fn evict<K, T: Ord, const N: usize>(
    mut released: Vec<(K, T, [u64; N])>,
    mut pools: [&mut Self; N],
    is_short: bool,
  ) -> Vec<K> {
    released.sort_by(|(_, older, _), (_, newer, _)| older.cmp(newer));

    for (index, pool) in pools.iter_mut().enumerate() {
      pool.released = released.iter().map(|(_, _, bytes)| bytes[index]).sum();
    }

    let mut evicted: Vec<K> = Vec::new();

    for (key, _, bytes) in released {
      if !is_short && pools.iter().all(|pool| !pool.is_passed()) {
        break;
      }

      for (pool, bytes) in pools.iter_mut().zip(bytes) {
        pool.held = pool.held.saturating_sub(bytes);
        pool.released = pool.released.saturating_sub(bytes);
      }

      evicted.push(key);
    }

    evicted
  }

  /// Warns once that what is in use alone passes it, as what `evict` left it holding tells, and again only after it
  /// fitted since.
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

  /// What it holds, for the memory reports; none before it is first sized.
  pub(crate) fn report(&self) -> Option<RenderStreamingPoolReport> {
    Some(RenderStreamingPoolReport {
      size: self.size?,
      held: self.held,
      released: self.released,
    })
  }

  /// Whether it holds more than its size.
  fn is_passed(&self) -> bool {
    self.size.is_some_and(|size| self.held > size)
  }
}
