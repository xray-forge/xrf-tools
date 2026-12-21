use xrf_math::glam::Vec4;

use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;

/// The progressive bands of an instanced group's geometry as put: a slot each, finest first, and their bounding sphere
/// in the mesh's own space.
pub(super) struct StaticBandSlots {
  pub(super) slots: Vec<StaticWrittenSlot>,
  pub(super) sphere: Vec4,
}
