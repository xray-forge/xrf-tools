use crate::scene::static_scene::trace::static_trace::trace_blas::TraceBlas;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// Bottom-level structures of a sector: one for its baked sections, if any, and one for each instanced mesh.
pub(crate) struct TraceStructures {
  pub(super) baked: Option<TraceBlas>,
  pub(super) groups: Vec<TraceBlas>,
}

impl TraceStructures {
  /// Creates the unbuilt structures of a sector's baked `sections` and instanced `groups`. Safe on any thread, since it
  /// does not lock the queue.
  pub(crate) fn new(device: &wgpu::Device, sections: &[StaticTraceGeometry], groups: &[StaticTraceGroup]) -> Self {
    Self {
      baked: (!sections.is_empty()).then(|| TraceBlas::new(device, sections)),
      groups: groups
        .iter()
        .map(|group| TraceBlas::new(device, std::slice::from_ref(&group.geometry)))
        .collect(),
    }
  }

  /// Lists its structures as those of `sector`, the baked one first.
  pub(super) fn list(&self, sector: u32) -> impl Iterator<Item = TraceStructure> {
    let baked: Option<TraceStructure> = self.baked.as_ref().map(|_| TraceStructure::Baked(sector));

    baked
      .into_iter()
      .chain((0..self.groups.len()).map(move |index| TraceStructure::Group(sector, index)))
  }
}
