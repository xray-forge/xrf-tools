use xrf_math::glam::Vec3;
use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::scene::static_scene::static_scene::StaticScene;

/// Request of a shadowed light for its faces this frame, with the asking camera and the casters its faces are drawn
/// from.
#[derive(Clone, Copy)]
pub(crate) struct LightShadowAsk<'a> {
  pub handle: ProxyHandle<LightDescription>,
  pub light: &'a LightDescription,
  pub basis: &'a LightBasis,
  pub eye: Vec3,
  pub forward: Vec3,
  pub is_in_view: bool,
  /// Whether the asking view drives its scene, whose casters the faces are drawn with.
  pub is_driving: bool,
  /// Whether the asking view's camera cut away this frame, so the stale faces it sees draw at once.
  pub is_cut: bool,
  pub statics: &'a StaticScene,
  pub sway: &'a ShadowSway<'a>,
  pub casters: &'a [LightCasters],
}
