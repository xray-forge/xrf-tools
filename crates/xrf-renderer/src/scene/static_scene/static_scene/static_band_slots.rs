use xrf_math::glam::Vec4;

use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;

/// Slots of an instanced group's progressive bands, finest first, and their bounding sphere in mesh space.
pub(super) struct StaticBandSlots {
  pub(super) slots: Vec<StaticWrittenSlot>,
  pub(super) sphere: Vec4,
}
