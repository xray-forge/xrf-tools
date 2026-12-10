use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// One slot a spawned model is cut into, which each object standing as it adds a row of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticModelSlot {
  /// Its index among the scene's slots.
  pub slot: u32,
  pub clusters: u32,
  pub batch: StaticBatch,
  /// Its surface's passes.
  pub passes: u32,
}
