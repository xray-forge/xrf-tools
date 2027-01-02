use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderShadowSettings};
use xrf_renderer_scene::StaticScene;

use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::view::view_frame::ViewFrame;

/// Inputs of a level's frame for its shadows: the scene and camera, the settings, the sun, the sway and the dynamic
/// casters.
pub struct ShadowFrame<'a> {
  pub scene: &'a StaticScene,
  pub camera: &'a CameraView,
  pub settings: &'a RenderShadowSettings,
  /// Direction the sun's light travels in.
  pub sun_direction: Vec3,
  /// Share of the sun the swaying trees take (`RenderFoliageSettings::get_shadow_strength`).
  pub foliage_strength: f32,
  /// Whether the sun lights anything; one without colour, as between the sun and the moon, casts no shadow.
  pub is_sunlit: bool,
  /// Static scene switches of a camera off the viewport: textured, normal mapped, and the sky visibility's strength.
  pub switches: Vec4,
  /// Sway of the trees, which redraws a map where it shows.
  pub sway: ShadowSway<'a>,
  /// Dynamic casters beside the static scene, such as the grass's cards and movable objects.
  pub casters: &'a [DynamicCasters],
}

impl<'a> ShadowFrame<'a> {
  /// Creates the inputs for a frame `view` draws of `scene`, with its `sway` and dynamic `casters`.
  pub fn of(view: &'a ViewFrame, scene: &'a StaticScene, sway: ShadowSway<'a>, casters: &'a [DynamicCasters]) -> Self {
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
