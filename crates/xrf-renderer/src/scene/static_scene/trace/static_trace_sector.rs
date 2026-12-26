use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// Sector for the acceleration structures: its index in the level, deferred baked sections and instanced meshes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticTraceSector<'s> {
  pub sector: u32,
  pub sections: &'s [StaticTraceGeometry],
  pub groups: &'s [StaticTraceGroup],
}

impl StaticTraceSector<'_> {
  /// Returns whether the sector has no traced geometry.
  pub(crate) fn is_empty(&self) -> bool {
    self.sections.is_empty() && self.groups.is_empty()
  }
}
