use xrf_geometry::BvhTracer;

use crate::shadow::shadow_materials::ShadowMaterials;

/// Ray model in a tracer, with its faces' shadow materials.
#[derive(Clone, Copy)]
pub struct RayScene<'a> {
  pub tracer: &'a BvhTracer,
  /// Shadow materials, one per face of `tracer`.
  pub shadows: &'a ShadowMaterials,
}
