use std::f32::consts::TAU;

use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderTreeWind;
use xrf_renderer_core::ShaderStruct;

use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::scene::level::level_time::LevelTime;

/// Sway of the trees as `shaders/static/pulling.wgsl` reads it, built each frame as in `FTreeVisual_setup::calculate`:
/// a wind of the amplitude's length that turns once every `rotation` seconds, and a wave that travels through the level
/// at the speed. It is in renderer space, where the engine's `z` is negated.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Wind")]
pub(crate) struct WindUniform {
  /// Engine's `wind`: the direction and distance the trees lean across the ground.
  pub wind: Vec4,
  /// Engine's `wave`: its direction through the level, and its phase in `w`, both over a turn.
  pub wave: Vec4,
  /// Same two of the previous frame, for a swaying vertex's motion.
  pub previous_wind: Vec4,
  pub previous_wave: Vec4,
  /// Flow-field foliage motion (`FoliageWindValues`): the wind, the grass's and trees' strengths, the fields' drift in
  /// this frame and the last, and the last frame's wind.
  pub foliage_wind: Vec4,
  pub foliage_grass: Vec4,
  pub foliage_trees: Vec4,
  pub foliage_anim: Vec4,
  pub foliage_previous_anim: Vec4,
  pub foliage_flora: Vec4,
  pub foliage_previous_wind: Vec4,
  /// Gusts of this frame and of the last.
  pub foliage_gusts: Vec4,
  pub foliage_previous_gusts: Vec4,
}

impl WindUniform {
  /// Creates the sway at `time`, still without `trees` or amplitude. The wind's turn and the wave's phase are wrapped
  /// within their periods (`cyclic` in `shaders/static/sway.wgsl`).
  pub(crate) fn new(trees: Option<&RenderTreeWind>, time: LevelTime) -> Self {
    let Some(trees) = trees.filter(|trees| trees.amplitude > 0.0) else {
      return Self::default();
    };
    let rotation: f32 = if trees.rotation > 0.0 {
      TAU * time.get_phase(f64::from(trees.rotation)) / trees.rotation
    } else {
      0.0
    };

    let wind: Vec4 = Vec4::new(rotation.sin(), 0.0, -rotation.cos(), 0.0) * trees.amplitude;
    let wave: Vec4 = (Vec4::new(trees.wave.x, trees.wave.y, -trees.wave.z, 0.0) / TAU)
      .with_w(time.get_turns(f64::from(trees.speed) / std::f64::consts::TAU));

    Self {
      wind,
      wave,
      previous_wind: wind,
      previous_wave: wave,
      ..Self::default()
    }
  }

  /// Returns this sway with `before` as its previous frame, or itself for a first frame.
  pub(crate) fn following(mut self, before: Option<&Self>) -> Self {
    if let Some(before) = before {
      self.previous_wind = before.wind;
      self.previous_wave = before.wave;
    }

    self
  }

  /// Returns this sway with the flow-field foliage motion's values.
  pub(crate) fn with_foliage(mut self, foliage: &FoliageWindValues) -> Self {
    self.foliage_wind = foliage.wind;
    self.foliage_grass = foliage.grass;
    self.foliage_trees = foliage.trees;
    self.foliage_anim = foliage.trees_anim;
    self.foliage_previous_anim = foliage.previous_trees_anim;
    self.foliage_flora = foliage.flora;
    self.foliage_previous_wind = foliage.previous_wind;
    self.foliage_gusts = foliage.gusts;
    self.foliage_previous_gusts = foliage.previous_gusts;
    self
  }

  /// Returns whether the trees move at all.
  #[cfg(test)]
  pub(crate) fn is_swaying(&self) -> bool {
    self.wind != Vec4::ZERO
  }

  /// Returns how far the trees lean per metre of a vertex's rigid reach from its foot.
  pub(crate) fn get_amplitude(&self) -> f32 {
    self.wind.length()
  }
}
