use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;

/// How the grass sways this frame, as `shaders/grass/tuft.wgsl` reads it, in the engine's space: each wave's lean
/// across the ground, then each wave's direction with its phase in `w`, both over a turn.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassWind")]
pub(crate) struct GrassWindUniform {
  /// `dir1` and `dir2`.
  pub wind_1: Vec4,
  pub wind_2: Vec4,
  pub wave_1: Vec4,
  pub wave_2: Vec4,
  /// The same four the frame before, which a tuft's motion is measured from.
  pub previous_wind_1: Vec4,
  pub previous_wind_2: Vec4,
  pub previous_wave_1: Vec4,
  pub previous_wave_2: Vec4,
  /// The flow-field foliage motion's wind, grass and trees strengths, its flow fields' drift this frame and the last,
  /// and the last frame's wind (`FoliageWindValues`).
  pub foliage_wind: Vec4,
  pub foliage_grass: Vec4,
  pub foliage_trees: Vec4,
  pub foliage_anim: Vec4,
  pub foliage_previous_anim: Vec4,
  pub foliage_flora: Vec4,
  pub foliage_previous_wind: Vec4,
  /// The gusts, this frame and the last.
  pub foliage_gusts: Vec4,
  pub foliage_previous_gusts: Vec4,
  /// One in `x` where a tuft stands along its ground's normal rather than straight up.
  pub alignment: Vec4,
}

impl GrassWindUniform {
  /// This sway after the one before it, or after itself for a first frame.
  pub(crate) fn following(mut self, before: Option<&Self>) -> Self {
    let before: Self = before.copied().unwrap_or(self);

    self.previous_wind_1 = before.wind_1;
    self.previous_wind_2 = before.wind_2;
    self.previous_wave_1 = before.wave_1;
    self.previous_wave_2 = before.wave_2;
    self
  }

  /// This sway with the flow-field foliage motion's values.
  pub(crate) fn with_foliage(mut self, foliage: &FoliageWindValues) -> Self {
    self.foliage_wind = foliage.wind;
    self.foliage_grass = foliage.grass;
    self.foliage_trees = foliage.trees;
    self.foliage_anim = foliage.anim;
    self.foliage_previous_anim = foliage.previous_anim;
    self.foliage_flora = foliage.flora;
    self.foliage_previous_wind = foliage.previous_wind;
    self.foliage_gusts = foliage.gusts;
    self.foliage_previous_gusts = foliage.previous_gusts;
    self
  }

  /// The same wind, the tufts standing along their ground's normal where `is_aligned`.
  pub(crate) fn with_alignment(mut self, is_aligned: bool) -> Self {
    self.alignment = Vec4::new(f32::from(u8::from(is_aligned)), 0.0, 0.0, 0.0);
    self
  }
}
