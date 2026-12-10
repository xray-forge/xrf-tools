use xrf_renderer_core::GraphTexture;

use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::tracing::ray_guides::ray_guides::RayGuides;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::sky::sky_views::SkyViews;

/// What the water reads beside the view's record: the sky's views, none before the sky is prepared; the frame copied
/// before it where the resolve copies it for its own readers, which the refractive water then shares to refract and
/// reflect rather than copy it again; the cull's argument buffers; ray reconstruction's guides where it reads them; the
/// rings the refractive drops leave; how much of the sun reaches each pixel; the sky's group and the scene's trace,
/// which its rays the screen left are traced through where both are made; and the frame's nearest depth reduced once
/// every opaque kind drew, which its reflection walks.
pub(crate) struct WaterInputs<'a> {
  pub views: Option<&'a SkyViews>,
  pub before_water: Option<GraphTexture>,
  pub args: StaticDrawArgs,
  pub guides: Option<RayGuides>,
  pub rings: GraphTexture,
  pub sun_seen: GraphTexture,
  pub sky: Option<SkyParameters<'a>>,
  pub traced: Option<TracedScene<'a>>,
  pub nearest_depth: Option<GraphTexture>,
}
