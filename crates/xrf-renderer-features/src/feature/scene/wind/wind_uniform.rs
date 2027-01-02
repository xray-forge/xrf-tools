use std::f32::consts::TAU;

use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderFoliageSway;
use xrf_renderer_core::ShaderStruct;
use xrf_renderer_scene::LevelTime;

use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;

/// Sway of the trees (`RenderFoliageSway`) at a frame's time, as `shaders/static/pulling.wgsl` reads it, in renderer
/// space.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Wind")]
pub struct WindUniform {
  /// Direction and distance the trees lean across the ground, by a metre of height.
  pub wind: Vec4,
  /// Wave through the level, in waves a metre, and its phase in `w`, in turns.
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
  /// Creates the sway at `time`, still without `sway` or amplitude. The lean's turn and the wave's phase are wrapped
  /// within their periods (`cyclic` in `shaders/static/sway.wgsl`).
  pub(crate) fn new(sway: Option<&RenderFoliageSway>, time: LevelTime) -> Self {
    let Some(sway) = sway.filter(|sway| sway.amplitude > 0.0) else {
      return Self::default();
    };
    let turn: f32 = if sway.turn_period > 0.0 {
      TAU * time.get_phase(f64::from(sway.turn_period)) / sway.turn_period
    } else {
      0.0
    };

    let wind: Vec4 = Vec4::new(turn.sin(), 0.0, -turn.cos(), 0.0) * sway.amplitude;
    let wave: Vec4 = sway.wave_vector.extend(time.get_turns(f64::from(sway.wave_frequency)));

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
