use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderShadowSettings};

use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::view::view_frame::ViewFrame;
use crate::scene::static_scene::static_scene::StaticScene;

/// What a level's frame hands its shadows as they ready: the scene and camera, the settings, the sun, the sway and what
/// moves.
pub(crate) struct ShadowFrame<'a> {
  pub scene: &'a StaticScene,
  pub camera: &'a CameraView,
  pub settings: &'a RenderShadowSettings,
  /// Where the sun's light travels.
  pub sun_direction: Vec3,
  /// The share of the sun the trees' leaves take (`RenderFoliageSettings::get_shadow_strength`).
  pub foliage_strength: f32,
  /// Whether the sun lights anything: one of no colour (a weather's night between the sun and the moon) casts no shadow
  /// to draw.
  pub is_sunlit: bool,
  /// What a camera off the viewport draws the static scene with: textured, bumped, the hemisphere's strength.
  pub switches: Vec4,
  /// How the trees sway, which has a still map drawn again where it shows.
  pub sway: ShadowSway<'a>,
  /// What the drawable kinds beside the static scene cast into the sun's cascades as they move (the grass's cards,
  /// movable objects).
  pub casters: &'a [DynamicCasters],
}

impl<'a> ShadowFrame<'a> {
  /// The frame `view` draws of `scene`, whose trees sway as `sway` and whose movers are `casters`.
  pub(crate) fn of(
    view: &'a ViewFrame,
    scene: &'a StaticScene,
    sway: ShadowSway<'a>,
    casters: &'a [DynamicCasters],
  ) -> Self {
    Self {
      scene,
      camera: &view.camera,
      settings: &view.shadow_settings,
      sun_direction: view.sun_direction,
      foliage_strength: view.foliage_shadow_strength,
      is_sunlit: view.lighting.is_sunlit(),
      switches: view.switches,
      sway,
      casters,
    }
  }
}
