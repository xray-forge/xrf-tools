use std::time::Duration;

use xrf_math::glam::Vec4;
use xrf_renderer_contract::{AmbientGust, WindNoise};

use crate::host::world_ambient_effect::WorldAmbientEffect;

/// `MAX_NOISE_FREQ`: the noise's frequency at a gust factor of one.
const MAX_NOISE_FREQUENCY: f32 = 0.03;

/// What the noise's tables are filled from on every level open.
const NOISE_SEED: u64 = 0x0057_1AD5;

/// What the extended engine's `RainPerlin` is filled from, a noise of its own beside the wind's, and the frequency
/// `CEffect_Rain::Prepare` reads it at.
const RAIN_NOISE_SEED: u64 = 0x0057_2A19;
const RAIN_NOISE_FREQUENCY: f32 = 0.3;

/// `EPS`: how near the blast's two directions may come before their turn is taken in a straight line.
const NEAR_TURN: f32 = 0.00001;

/// The wind as `CEnvironment::OnFrame` and `CGamePersistent::WeathersUpdate` drive it between them: the strength the
/// noise gives at the playing effect's gust factor, then, over that, the blast rising from what the strength was to the
/// effect's own while its direction turns, falling back to nothing once its life is up, and nothing after the fall,
/// until the next effect starts. Beside it, the gust of the extended engine's rain, which no effect drives.
pub(crate) struct AmbientWind {
  noise: WindNoise,
  rain_noise: WindNoise,
  gust: AmbientGust,
  /// `wind_gust_factor`.
  gust_factor: f32,
  /// `ambient_effect_wind_start`, `_in_time`, `_end` and `_out_time`, on the engine's clock.
  start: Duration,
  rise_end: Duration,
  end: Duration,
  fall_end: Duration,
  /// `ambient_effect_wind_on`: rising or blowing, before the effect's life is up.
  is_on: bool,
  /// `wind_blast_strength_start_value` and `_stop_value`: the strengths the blast moves between.
  start_strength: f32,
  stop_strength: f32,
  /// `wind_blast_start_time` and `wind_blast_stop_time`: the directions the blast turns between, as quaternions of no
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

  /// `CEnvironment::OnFrame`: the strength the noise gives at the gust factor of the moment; and the rain's gust, its
  /// own noise doubled (`CEffect_Rain::Prepare`).
  pub(crate) fn blow(&mut self, time: Duration) {
    let noise: f32 = self.noise.read(time, self.gust_factor * MAX_NOISE_FREQUENCY);

    self.gust.strength = (noise + 0.5).clamp(0.0, 1.0);
    self.gust.rain = self.rain_noise.read(time, RAIN_NOISE_FREQUENCY) * 2.0;
  }

  /// An effect starts: its gusts, and its blast rising from the strength of the moment and turning from the blast's
  /// direction, or from its own where the wind was still.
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

  /// The effect is stopped, or the camera indoors: no more gusts.
  pub(crate) fn calm(&mut self) {
    self.gust_factor = 0.0;
  }

  /// The blast while it rises, over the noise.
  pub(crate) fn rise(&mut self, time: Duration) {
    if !self.is_on || time < self.start || time > self.rise_end {
      return;
    }

    let t: f32 = Self::get_progress(time, self.start, self.rise_end);

    self.gust.direction = Self::slerp(self.start_direction, self.stop_direction, t).truncate();
    self.gust.strength = self.get_strength(t);
  }

  /// The blast once the effect's life is up: falling from where it stands to nothing, and nothing once it has fallen.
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

  /// The blast's strength a share `t` of the way between its two.
  fn get_strength(&self, t: f32) -> f32 {
    self.start_strength + t * (self.stop_strength - self.start_strength)
  }

  /// How far a moment stands between two, none where they are one.
  fn get_progress(time: Duration, from: Duration, to: Duration) -> f32 {
    if to != from {
      time.saturating_sub(from).as_secs_f32() / to.saturating_sub(from).as_secs_f32()
    } else {
      0.0
    }
  }

  /// `Fquaternion::slerp`: the shorter way round, straight where the two nearly meet.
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
