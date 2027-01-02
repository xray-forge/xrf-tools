use std::time::Duration;

use xrf_math::glam::Vec4;

use crate::host::world_ambient_effect::WorldAmbientEffect;
use crate::level::ambient::ambient_gust::AmbientGust;
use crate::level::ambient::wind_noise::WindNoise;

/// Noise frequency at a gust factor of one, `MAX_NOISE_FREQ`.
const MAX_NOISE_FREQUENCY: f32 = 0.03;

/// Seed of the noise tables, the same on every level open.
const NOISE_SEED: u64 = 0x0057_1AD5;

/// Seed of the extended engine's `RainPerlin`, separate from the wind's noise, and the frequency at which
/// `CEffect_Rain::Prepare` reads it.
const RAIN_NOISE_SEED: u64 = 0x0057_2A19;
const RAIN_NOISE_FREQUENCY: f32 = 0.3;

/// Smallest difference between two directions that is turned along an arc instead of a straight line, `EPS`.
const NEAR_TURN: f32 = 0.00001;

/// Wind driven as `CEnvironment::OnFrame` and `CGamePersistent::WeathersUpdate` drive it together.
///
/// Noise at the playing effect's gust factor gives a base strength. The effect's blast then rises from the current
/// strength to its own while its direction turns, and falls to zero once the effect's life is up. The rain gust of the
/// extended engine is kept here too, but no effect drives it.
pub(crate) struct AmbientWind {
  noise: WindNoise,
  rain_noise: WindNoise,
  gust: AmbientGust,
  /// Gust factor of the playing effect, `wind_gust_factor`.
  gust_factor: f32,
  /// Blast times on the engine's clock: `ambient_effect_wind_start`, `_in_time`, `_end` and `_out_time`.
  start: Duration,
  rise_end: Duration,
  end: Duration,
  fall_end: Duration,
  /// Whether the blast is rising or blowing, before the effect's life is up; `ambient_effect_wind_on`.
  is_on: bool,
  /// Strengths the blast moves between, `wind_blast_strength_start_value` and `_stop_value`.
  start_strength: f32,
  stop_strength: f32,
  /// Directions the blast turns between, `wind_blast_start_time` and `wind_blast_stop_time`, as quaternions of zero
  /// angle.
  start_direction: Vec4,
  stop_direction: Vec4,
}

impl Default for AmbientWind {
  fn default() -> Self {
    Self {
      noise: WindNoise::new(NOISE_SEED),
      rain_noise: WindNoise::new(RAIN_NOISE_SEED),
      gust: AmbientGust::default(),
      gust_factor: 0.0,
      start: Duration::ZERO,
      rise_end: Duration::ZERO,
      end: Duration::ZERO,
      fall_end: Duration::ZERO,
      is_on: false,
      start_strength: 0.0,
      stop_strength: 0.0,
      start_direction: Vec4::ZERO,
      stop_direction: Vec4::ZERO,
    }
  }
}

impl AmbientWind {
  pub(crate) fn get_gust(&self) -> AmbientGust {
    self.gust
  }

  /// Updates the wind strength from the noise at the current gust factor (`CEnvironment::OnFrame`), and the rain gust
  /// from its own noise, doubled (`CEffect_Rain::Prepare`).
  pub(crate) fn blow(&mut self, time: Duration) {
    let noise: f32 = self.noise.read(time, self.gust_factor * MAX_NOISE_FREQUENCY);

    self.gust.strength = (noise + 0.5).clamp(0.0, 1.0);
    self.gust.rain = self.rain_noise.read(time, RAIN_NOISE_FREQUENCY) * 2.0;
  }

  /// Starts the gusts and the blast of an effect.
  ///
  /// The blast rises from the current strength and turns from the current direction, or starts in its own when the wind
  /// was still.
  pub(crate) fn start(&mut self, effect: &WorldAmbientEffect, time: Duration) {
    let blast = &effect.wind_blast;
    let life: Duration = effect.life_time;
    // `wind_blast_direction.setHP(deg2rad(wind_blast_longitude), 0)`.
    let toward: Vec4 = Vec4::new(-blast.longitude.sin(), 0.0, blast.longitude.cos(), 0.0);

    self.gust_factor = effect.wind_gust_factor;
    self.start = time;
    self.rise_end = time.saturating_add(blast.in_time);
    self.end = time.saturating_add(life);
    self.fall_end = self.end.saturating_add(blast.out_time);
    self.is_on = true;
    self.start_strength = self.gust.strength;
    self.stop_strength = blast.strength;
    self.start_direction = if self.gust.strength == 0.0 {
      toward
    } else {
      self.gust.direction.extend(0.0)
    };
    self.stop_direction = toward;
  }

  /// Stops the gusts, when the effect is stopped or the camera is indoors.
  pub(crate) fn calm(&mut self) {
    self.gust_factor = 0.0;
  }

  /// Applies the rising blast over the noise.
  pub(crate) fn rise(&mut self, time: Duration) {
    if !self.is_on || time < self.start || time > self.rise_end {
      return;
    }

    let t: f32 = Self::get_progress(time, self.start, self.rise_end);

    self.gust.direction = Self::slerp(self.start_direction, self.stop_direction, t).truncate();
    self.gust.strength = self.get_strength(t);
  }

  /// Applies the falling blast after the effect's life is up; zero once it has fallen.
  pub(crate) fn fall(&mut self, time: Duration) {
    if self.is_on && time >= self.end {
      self.start_strength = self.gust.strength;
      self.stop_strength = 0.0;
      self.is_on = false;
    }

    if time >= self.end && time <= self.fall_end {
      let t: f32 = Self::get_progress(time, self.end, self.fall_end);

      self.gust.strength = self.get_strength(t);
    }

    if time > self.fall_end && !self.fall_end.is_zero() {
      self.gust.strength = 0.0;
    }
  }

  /// Returns the blast strength at share `t` between its two values.
  fn get_strength(&self, t: f32) -> f32 {
    self.start_strength + t * (self.stop_strength - self.start_strength)
  }

  /// Returns the progress of `time` between two moments, or zero when they are equal.
  fn get_progress(time: Duration, from: Duration, to: Duration) -> f32 {
    if to != from {
      time.saturating_sub(from).as_secs_f32() / to.saturating_sub(from).as_secs_f32()
    } else {
      0.0
    }
  }

  /// Interpolates along the shorter arc, in a straight line when the two nearly meet, as `Fquaternion::slerp`.
  fn slerp(from: Vec4, to: Vec4, t: f32) -> Vec4 {
    let cosine: f32 = from.dot(to);
    let (cosine, sign) = if cosine < 0.0 { (-cosine, -1.0) } else { (cosine, 1.0) };
    let (from_scale, to_scale) = if 1.0 - cosine > NEAR_TURN {
      let omega: f32 = cosine.acos();
      let inverse: f32 = 1.0 / omega.sin();

      (((1.0 - t) * omega).sin() * inverse, (t * omega).sin() * inverse)
    } else {
      (1.0 - t, t)
    };

    from * from_scale + to * (to_scale * sign)
  }
}
