use std::f32::consts::TAU;

use xrf_math::glam::Vec4;

use crate::feature::scene::grass::wind::grass_swing::GrassSwing;
use crate::feature::scene::grass::wind::grass_wind_uniform::GrassWindUniform;
use crate::feature::scene::wind::foliage_motion::FoliageMotion;
use crate::frame::view_time::ViewTime;

/// Step in seconds for a frame whose time ran back or jumped by more than a second, as in `hw_Render`.
const STEP_FALLBACK: f32 = 0.03;

/// Direction of the first wave through the level, before the division by a turn (`CDetailManager::hw_Render`).
const FIRST_WAVE: [f32; 3] = [1.0 / 5.0, 1.0 / 7.0, 1.0 / 3.0];

/// Direction of the second wave, the same components in another order.
const SECOND_WAVE: [f32; 3] = [1.0 / 3.0, 1.0 / 7.0, 1.0 / 5.0];

/// Sway of the grass (`CDetailManager::hw_Render`): two turning winds and a wave through the level.
///
/// Each advances by the frame's step, so a change of strength does not make it jump, and stays within a turn, which
/// keeps it precise over any time.
#[derive(Debug, Default)]
pub(crate) struct GrassWind {
  /// `m_time_rot_1`, `m_time_rot_2` and `m_time_pos`.
  first_turn: f32,
  second_turn: f32,
  phase: f32,
  /// Sway of the last frame.
  last: Option<GrassWindUniform>,
}

impl GrassWind {
  /// Advances the sway to `time` at the wind's `strength` and returns it. Grass held still does not sway.
  pub(crate) fn advance(&mut self, time: ViewTime, motion: FoliageMotion, strength: f32) -> GrassWindUniform {
    let wind: GrassWindUniform = self.turn(time, motion, strength).following(self.last.as_ref());

    self.last = Some(wind);

    wind
  }

  fn turn(&mut self, time: ViewTime, motion: FoliageMotion, strength: f32) -> GrassWindUniform {
    // As in `hw_Render`, a step back or of more than a second takes the fallback.
    let step: f32 = match time.get_step() {
      None => 0.0,
      Some(step) if (0.0..=1.0).contains(&step) => step as f32,
      Some(_) => STEP_FALLBACK,
    };

    if motion == FoliageMotion::Still {
      return GrassWindUniform::default();
    }

    let swing: GrassSwing = GrassSwing::NORMAL.mix(&GrassSwing::FAST, strength);
    let turning = |seconds: f32| if seconds > 0.0 { TAU * step / seconds } else { 0.0 };

    self.first_turn = (self.first_turn + turning(swing.rot1)).rem_euclid(TAU);
    self.second_turn = (self.second_turn + turning(swing.rot2)).rem_euclid(TAU);
    // Wrapped to a turn, the period of `cyclic` after the division into turns below.
    self.phase = (self.phase + step * swing.speed).rem_euclid(TAU);

    let wave = |direction: [f32; 3]| Vec4::new(direction[0], direction[1], direction[2], self.phase) / TAU;

    GrassWindUniform {
      wind_1: Vec4::new(self.first_turn.sin(), 0.0, self.first_turn.cos(), 0.0) * swing.amp1,
      wind_2: Vec4::new(self.second_turn.sin(), 0.0, self.second_turn.cos(), 0.0) * swing.amp2,
      wave_1: wave(FIRST_WAVE),
      wave_2: wave(SECOND_WAVE),
      ..Default::default()
    }
  }
}
