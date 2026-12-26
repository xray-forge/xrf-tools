use xrf_renderer_core::GraphTexture;

use crate::feature::tracing::ray_guides::ray_guides::RayGuides;
use crate::feature::tracing::reflections::reflections_recorded::ReflectionsRecorded;

/// Outputs of a view's lighting phase for the passes that blend over the frame and resolve it.
#[derive(Clone, Copy)]
pub(crate) struct LightingRecorded {
  pub indirect_light: Option<GraphTexture>,
  pub reflections: Option<ReflectionsRecorded>,
  pub ray_guides: Option<RayGuides>,
  pub before_water: Option<GraphTexture>,
  pub opaque: Option<GraphTexture>,
  /// G-buffer depth with the nearest water's over it, by which the resolve reprojects; `None` without water.
  pub depth_with_water: Option<GraphTexture>,
}
