use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderFoliageSettings, RenderLighting, RenderShadowSettings};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::view::first_person_lens::FirstPersonLens;

/// The values every unit of a view reads this frame, prepared before them: what its exposure and resolve decided and how
/// the present shows the frame by them, the camera and the sun it is drawn by, the shading switches, the shadows asked
/// for, whether it draws its edges alone, and the lighting uniform.
pub(crate) struct ViewFrame {
  /// What the exposure decided, prepared before every other unit.
  pub exposure: ExposureDecisions,
  /// What the resolve decided, prepared before every other unit but the exposure.
  pub resolve: ResolveDecisions,
  /// How the present shows the frame (`DisplayMode::get_display`) by what the exposure metered, which the lighting and
  /// the falling rain enter the game's pictures through.
  pub display: Vec4,
  pub camera: CameraView,
  /// The lens it draws first-person places through; none where it draws none.
  pub first_person: Option<FirstPersonLens>,
  /// Where the sunlight travels.
  pub sun_direction: Vec3,
  /// What the static scene is drawn with off the viewport (the reflection probe): textured, the viewport's bumping
  /// and the baked hemisphere's strength.
  pub switches: Vec4,
  pub shadow_settings: RenderShadowSettings,
  /// The share of the sun the trees' leaves take (`RenderFoliageSettings::get_shadow_strength`).
  pub foliage_shadow_strength: f32,
  /// Whether the static surfaces draw as their edges, which nothing translucent or planted is drawn over.
  pub is_wireframe: bool,
  /// The lighting the passes read, as the frame's weather and options make it.
  pub lighting: LightingUniform,
}

impl Default for ViewFrame {
  fn default() -> Self {
    Self {
      exposure: ExposureDecisions::default(),
      resolve: ResolveDecisions::default(),
      display: Vec4::ZERO,
      camera: CameraView {
        position: Vec3::ZERO,
        view: Mat4::IDENTITY,
        projection: Mat4::IDENTITY,
      },
      first_person: None,
      sun_direction: RenderLighting::default().get_sun_direction(),
      switches: Vec4::new(1.0, 1.0, 1.0, 0.0),
      shadow_settings: RenderShadowSettings::default(),
      foliage_shadow_strength: RenderFoliageSettings::default().get_shadow_strength(),
      is_wireframe: false,
      lighting: bytemuck::Zeroable::zeroed(),
    }
  }
}
