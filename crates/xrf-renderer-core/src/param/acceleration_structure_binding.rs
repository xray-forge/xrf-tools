use std::sync::atomic::{AtomicU64, Ordering};

/// Top-level acceleration structure a pass traces rays against, with the key that identifies it in the bind group
/// cache.
///
/// The cache cannot hold a structure as a resource, so each new structure takes its own key from [`Self::next_key`].
#[derive(Clone, Copy, Debug)]
pub struct AccelerationStructureBinding<'a> {
  pub tlas: &'a wgpu::Tlas,
  pub key: u64,
}

impl<'a> AccelerationStructureBinding<'a> {
  pub fn new(tlas: &'a wgpu::Tlas, key: u64) -> Self {
    Self { tlas, key }
  }

  /// Returns a key no structure has used before.
  pub fn next_key() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);

    NEXT.fetch_add(1, Ordering::Relaxed)
  }
}
