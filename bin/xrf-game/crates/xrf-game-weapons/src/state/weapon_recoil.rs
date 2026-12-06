use xrf_game_objects::{ObjectId, StateDigest, StateHasher};
use xrf_random::RandomStream;

use crate::config::camera_recoil::CameraRecoil;

/// The player's camera recoil as `CWeaponShotEffector` plays it: each shot climbs the view and swings it either way,
/// and a returning recoil relaxes back down; each step turns the view by what changed since the last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponRecoil {
  /// The firearm whose shots climb it (`m_WeaponID`), and how they do.
  pub weapon: ObjectId,
  pub config: CameraRecoil,
  /// Radians the view climbed and swung aside (`m_angle_vert`, `m_angle_horz`).
  pub vertical: f32,
  pub horizontal: f32,
  /// The angles the view was last turned to (`m_prev_angle_vert`, `m_prev_angle_horz`).
  pub turned_vertical: f32,
  pub turned_horizontal: f32,
  /// Still climbing or relaxing (`m_actived`); once not, the recoil is over.
  pub is_active: bool,
  /// The last shot fired in a single-shot mode, which keeps a recoil that never returns (`m_single_shot`).
  pub is_single_shot: bool,
  /// The pull stopped since the last shot (`m_shot_end`), which ends a recoil that never returns.
  pub is_shot_end: bool,
}

impl WeaponRecoil {
  /// `Initialize`: a recoil of `weapon` by `config`, still.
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

  /// `Shot` and `Shot2`: the pull's `shot`th shot, counted from 1, its first starting still, climbs by the dispersion
  /// times the round's `factor` plus the increment for each shot before it, its share past the fraction drawn either
  /// way, up to the most; at the most a draw keeps it within 4%. The swing draws either way by the share of the most
  /// climbed.
  pub fn shot(&mut self, (shot, factor, is_single_shot): (u32, f32, bool), stream: &mut RandomStream) {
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

  /// `StopShoting`: the pull stopped, so a recoil that never returns ends at its next update.
  pub fn stop_shooting(&mut self) {
    self.is_shot_end = true;
  }

  /// `Update` over `seconds`: a returning recoil relaxes; one that never returns ends once its pull stopped unless
  /// fired single-shot. Answers the radians the view climbed and swung since the last update.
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

  /// `Relax`: the climb falls toward level at the relax speed, ending the recoil there, and the swing toward centre in
  /// the same time.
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

  /// A number in `[least, most)` from `stream`, `CRandom::randF`.
  fn draw_between(stream: &mut RandomStream, least: f32, most: f32) -> f32 {
    least + stream.next_f32() * (most - least)
  }
}

impl StateDigest for WeaponRecoil {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      weapon,
      config,
      vertical,
      horizontal,
      turned_vertical,
      turned_horizontal,
      is_active,
      is_single_shot,
      is_shot_end,
    } = self;

    weapon.digest(hasher);
    config.digest(hasher);
    vertical.digest(hasher);
    horizontal.digest(hasher);
    turned_vertical.digest(hasher);
    turned_horizontal.digest(hasher);
    is_active.digest(hasher);
    is_single_shot.digest(hasher);
    is_shot_end.digest(hasher);
  }
}
