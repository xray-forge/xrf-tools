use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_random::RandomStream;

use crate::config::camera_recoil::CameraRecoil;

/// Camera recoil of a holder's view, as X-Ray's `CWeaponShotEffector` plays it. Each shot climbs and swings the view,
/// and a returning recoil relaxes back. Each step turns the view by the change since the last.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct WeaponRecoil {
  /// Firearm whose shots cause the recoil (`m_WeaponID`), and its recoil values.
  #[state(required)]
  pub weapon: ObjectId,
  pub config: CameraRecoil,
  /// Current climb and swing, in radians (`m_angle_vert`, `m_angle_horz`).
  pub vertical: f32,
  pub horizontal: f32,
  /// Climb and swing the view was last turned to (`m_prev_angle_vert`, `m_prev_angle_horz`).
  pub turned_vertical: f32,
  pub turned_horizontal: f32,
  /// Whether the recoil still climbs or relaxes (`m_actived`). An inactive recoil is over.
  pub is_active: bool,
  /// Whether the last shot was in a single-shot mode, which keeps a recoil that never returns (`m_single_shot`).
  pub is_single_shot: bool,
  /// Whether the pull stopped after the last shot (`m_shot_end`), which ends a recoil that never returns.
  pub is_shot_end: bool,
}

impl WeaponRecoil {
  /// Creates a still recoil of `weapon` with the values of `config` (`Initialize`).
  pub fn new(weapon: ObjectId, config: CameraRecoil) -> Self {
    Self {
      weapon,
      config,
      vertical: 0.0,
      horizontal: 0.0,
      turned_vertical: 0.0,
      turned_horizontal: 0.0,
      is_active: false,
      is_single_shot: false,
      is_shot_end: true,
    }
  }

  /// Adds the climb and swing of shot number `shot` of a pull, counted from 1 (`Shot` and `Shot2`). The first shot of a
  /// pull starts from a still view.
  ///
  /// The climb is the dispersion times the round's `factor`, plus the increment for each earlier shot. The part beyond
  /// the taken fraction is drawn either way. At the limit, a draw keeps the climb within 4% of it. The swing is drawn
  /// either way, scaled by the climb's share of its limit.
  pub fn shot(&mut self, shot: u32, factor: f32, is_single_shot: bool, stream: &mut RandomStream) {
    let config: CameraRecoil = self.config;
    let previous: u32 = shot.saturating_sub(1);

    if previous == 0 {
      *self = Self::new(self.weapon, config);
    }

    self.is_single_shot = is_single_shot;

    let angle: f32 = config.dispersion * factor + config.dispersion_increment * previous as f32;
    let fraction: f32 = config.dispersion_fraction;

    self.vertical = (self.vertical + angle * (fraction + Self::draw_between(stream, -1.0, 1.0) * (1.0 - fraction)))
      .clamp(-config.max_vertical, config.max_vertical);

    if (self.vertical - config.max_vertical).abs() <= CameraRecoil::LEAST_ANGLE {
      self.vertical *= Self::draw_between(stream, 0.96, 1.04);
    }

    let swing: f32 = Self::draw_between(stream, -1.0, 1.0);

    self.horizontal = (self.horizontal + self.vertical / config.max_vertical * swing * config.step_horizontal)
      .clamp(-config.max_horizontal, config.max_horizontal);
    self.is_active = true;
    self.is_shot_end = false;
  }

  /// Marks the pull as stopped, so a recoil that never returns ends at its next update (`StopShoting`).
  pub fn stop_shooting(&mut self) {
    self.is_shot_end = true;
  }

  /// Moves the recoil on by `seconds` and returns the climb and swing since the last update, in radians (`Update`).
  ///
  /// A returning recoil relaxes. One that never returns ends after its pull stopped, unless the last shot was in a
  /// single-shot mode.
  pub fn update(&mut self, seconds: f32) -> (f32, f32) {
    if self.is_active && self.config.is_returning {
      self.relax(seconds);
    }

    if !self.config.is_returning && self.is_shot_end && !self.is_single_shot {
      self.is_active = false;
    }

    let turn: (f32, f32) = (
      self.vertical - self.turned_vertical,
      self.horizontal - self.turned_horizontal,
    );

    self.turned_vertical = self.vertical;
    self.turned_horizontal = self.horizontal;

    turn
  }

  /// Lowers the climb toward level at the relax speed, and the swing toward the centre in the same time (`Relax`). The
  /// recoil ends at level.
  fn relax(&mut self, seconds: f32) {
    let time: f32 = self.vertical.abs() / self.config.relax_speed;
    let horizontal_speed: f32 = if time <= CameraRecoil::LEAST_ANGLE {
      0.0
    } else {
      self.horizontal.abs() / time
    };

    self.horizontal -= self.horizontal.signum() * horizontal_speed * seconds;

    let step: f32 = self.config.relax_speed * seconds;

    if self.vertical.abs() <= step {
      self.vertical = 0.0;
      self.is_active = false;
    } else {
      self.vertical -= self.vertical.signum() * step;
    }
  }

  /// Returns a number in `[least, most)` drawn from `stream`, as X-Ray's `CRandom::randF`.
  fn draw_between(stream: &mut RandomStream, least: f32, most: f32) -> f32 {
    least + stream.next_f32() * (most - least)
  }
}
