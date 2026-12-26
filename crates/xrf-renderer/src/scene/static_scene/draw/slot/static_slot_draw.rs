use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// Draw state of a slot: its kind (`StaticSlot::SINGLE` or `StaticSlot::LISTED`), batch, surface and passes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSlotDraw {
  pub kind: u32,
  pub batch: StaticBatch,
  pub surface: u32,
  pub passes: u32,
}
