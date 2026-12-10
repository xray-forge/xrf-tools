use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// A bottom-level structure waiting to be built over its geometries.
pub(super) struct TracePendingBuild<'s> {
  pub(super) structure: TraceStructure,
  pub(super) geometries: &'s [StaticTraceGeometry],
  pub(super) sizes: Vec<wgpu::BlasTriangleGeometrySizeDescriptor>,
}
