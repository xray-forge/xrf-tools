use xrf_math::glam::Vec3;

use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// Top-level instance of a swaying tree, with its place, position in renderer space, transform and geometry.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticTraceSwaying {
  pub index: u32,
  pub place: u32,
  pub position: Vec3,
  pub transform: [f32; 12],
  pub geometry: StaticTraceGeometry,
}
