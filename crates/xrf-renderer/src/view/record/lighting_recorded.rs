use xrf_renderer_core::GraphTexture;
use xrf_renderer_features::{RayGuides, ReflectionsRecorded};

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
