use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// Slot of a spawned model, in which each object of that model has a row.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticModelSlot {
  /// Index among the scene's slots.
  pub slot: u32,
  pub clusters: u32,
  pub batch: StaticBatch,
  /// Surface passes of its surface.
  pub passes: u32,
}
