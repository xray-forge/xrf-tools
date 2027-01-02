use std::f32::consts::TAU;

use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderFoliageSway;
use xrf_renderer_scene::ViewTime;

use crate::feature::scene::grass::wind::grass_wind_uniform::GrassWindUniform;

/// Step in seconds for a frame whose time ran back or jumped by more than a second.
const STEP_FALLBACK: f32 = 0.03;

/// Progress of the grass's two sways.
///
/// Each advances by the frame's step, so a change of a sway does not make it jump, and stays within a turn, which keeps
/// it precise over any time.
#[derive(Debug, Default)]
pub(crate) struct GrassWind {
  /// Turns of each sway's lean around the compass.
  turned: [f32; 2],
  /// Waves of each sway that have passed.
  passed: [f32; 2],
  /// Sway of the last frame.
  last: Option<GrassWindUniform>,
}

impl GrassWind {
  /// Advances the `sways` to `time` and returns them as the shaders read them. Grass without any stands still.
  pub(crate) fn advance(&mut self, time: ViewTime, sways: Option<[RenderFoliageSway; 2]>) -> GrassWindUniform {
    let wind: GrassWindUniform = sways
      .map(|sways| self.turn(time, sways))
      .unwrap_or_default()
      .following(self.last.as_ref());

    self.last = Some(wind);

    wind
  }

  fn turn(&mut self, time: ViewTime, sways: [RenderFoliageSway; 2]) -> GrassWindUniform {
    let step: f32 = match time.get_step() {
      None => 0.0,
      Some(step) if (0.0..=1.0).contains(&step) => step as f32,
      Some(_) => STEP_FALLBACK,
    };

    for (index, sway) in sways.iter().enumerate() {
      if sway.turn_period > 0.0 {
        self.turned[index] = (self.turned[index] + step / sway.turn_period).rem_euclid(1.0);
      }

      self.passed[index] = (self.passed[index] + step * sway.wave_frequency).rem_euclid(1.0);
    }

    let lean = |index: usize| {
      let (sine, cosine): (f32, f32) = (self.turned[index] * TAU).sin_cos();

      Vec4::new(sine, 0.0, -cosine, 0.0) * sways[index].amplitude
    };
    let wave = |index: usize| sways[index].wave_vector.extend(self.passed[index]);

    GrassWindUniform {
      wind_1: lean(0),
      wind_2: lean(1),
      wave_1: wave(0),
      wave_2: wave(1),
      ..Default::default()
    }
  }
}
