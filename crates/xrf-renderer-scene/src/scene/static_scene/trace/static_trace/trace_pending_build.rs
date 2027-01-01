use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// Bottom-level structure chosen to be built this frame, with its geometries and triangle count.
pub(super) struct TracePendingBuild<'s> {
  pub(super) structure: TraceStructure,
  pub(super) triangles: u64,
  pub(super) geometries: &'s [StaticTraceGeometry],
  pub(super) sizes: Vec<wgpu::BlasTriangleGeometrySizeDescriptor>,
}
