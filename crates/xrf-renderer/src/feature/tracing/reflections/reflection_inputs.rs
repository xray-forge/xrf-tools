use xrf_renderer_core::GraphTexture;

use crate::feature::tracing::reflections::reflection_source::ReflectionSource;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::wet::wet_targets::WetTargets;

/// What the screen-space reflections read beside the view's record: the wet surfaces, the last frame's scene and depth
/// they keep, the sky's group, the scene's trace where it is made, and the frame's nearest depth reduced once every
/// opaque kind drew, which their rays walk.
pub(crate) struct ReflectionInputs<'a> {
  pub wet: WetTargets,
  pub source: Option<ReflectionSource>,
  pub sky: SkyParameters<'a>,
  pub scene_trace: Option<TracedScene<'a>>,
  pub nearest_depth: Option<GraphTexture>,
}
