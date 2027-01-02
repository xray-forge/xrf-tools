use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderFoliageSettings, RenderLighting, RenderShadowSettings};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::view::first_person_lens::FirstPersonLens;

/// Per-frame values every unit of a view reads, prepared before them.
pub struct ViewFrame {
  /// Exposure decisions, prepared before every other unit.
  pub exposure: ExposureDecisions,
  /// Resolve decisions, prepared after the exposure and before every other unit.
  pub resolve: ResolveDecisions,
  /// Display parameters of the present pass at the metered exposure (`DisplayMode::get_display`). The lighting and the
  /// rain invert them to place the painted pictures in the scene.
  pub display: Vec4,
  pub camera: CameraView,
  /// Lens of first-person places, or `None` when the view draws none.
  pub first_person: Option<FirstPersonLens>,
  /// Direction the sunlight travels.
  pub sun_direction: Vec3,
  /// Shading switches of the static scene drawn off the viewport (the reflection probe): textured, normal mapped, and
  /// the baked sky visibility's strength.
  pub switches: Vec4,
  pub shadow_settings: RenderShadowSettings,
  /// Share of the sunlight blocked by swaying trees (`RenderFoliageSettings::get_shadow_strength`).
  pub foliage_shadow_strength: f32,
  /// Whether static surfaces draw as wireframe, which also leaves out translucent surfaces and plants.
  pub is_wireframe: bool,
  /// Lighting uniform for the frame's weather and options.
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
