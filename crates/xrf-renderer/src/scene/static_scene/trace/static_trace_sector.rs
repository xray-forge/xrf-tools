use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// A sector of the scene as the level's acceleration structures take it: its index in the level, its deferred baked
/// sections and its instanced meshes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticTraceSector<'s> {
  pub sector: u32,
  pub sections: &'s [StaticTraceGeometry],
  pub groups: &'s [StaticTraceGroup],
}

impl StaticTraceSector<'_> {
  /// Whether it holds no geometry to trace.
  pub(crate) fn is_empty(&self) -> bool {
    self.sections.is_empty() && self.groups.is_empty()
  }
}
