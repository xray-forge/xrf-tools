use xrf_renderer_core::GraphTexture;

use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::tracing::ray_guides::ray_guides::RayGuides;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::sky::sky_views::SkyViews;

/// Inputs of the water besides the view's record.
///
/// They are the views of the sky (none before it is prepared), the resolve's copy of the frame before the water, which
/// the refractive water then shares, the cull's argument buffers, ray reconstruction's guides, the rings of the
/// refractive drops, the sun's visibility, the scene trace, and the pyramid of the nearest depth that the reflection
/// walks.
pub(crate) struct WaterInputs<'a> {
  pub views: Option<&'a SkyViews>,
  pub before_water: Option<GraphTexture>,
  pub args: StaticDrawArgs,
  pub guides: Option<RayGuides>,
  pub rings: GraphTexture,
  pub sun_seen: GraphTexture,
  pub traced: Option<TracedScene<'a>>,
  pub nearest_depth: Option<GraphTexture>,
}
