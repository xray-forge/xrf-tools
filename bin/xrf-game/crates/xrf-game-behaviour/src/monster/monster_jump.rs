use std::time::Duration;

use serde::Serialize;
use xrf_game_config::ConfigReader;
use xrf_game_contract::MovementHeading;
use xrf_math::glam::Vec3;

use crate::monster::attack_reach::AttackReach;
use crate::monster::monster_strike::MonsterStrike;

/// How a monster leaps at its prey (`CControlJump::load`), and what it strikes with in the air.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct MonsterJump {
  /// Least time between two leaps (`jump_delay`).
  pub(crate) delay: Duration,
  /// How many times faster it leaps than the slowest jump there (`jump_factor`).
  pub(crate) haste: f32,
  /// Metres to its prey it leaps from (`jump_min_distance`, `jump_max_distance`).
  pub(crate) least_distance: f32,
  pub(crate) most_distance: f32,
  /// Most radians its prey stands off where it faces (`jump_max_angle`).
  pub(crate) most_angle: f32,
  /// Most metres its prey stands over or under it (`jump_max_height`).
  pub(crate) most_height: f32,
  /// Where it strikes its prey on the way (`jump_hit_trace_range`).
  pub(crate) reach: AttackReach,
  pub(crate) strike: MonsterStrike,
}

impl MonsterJump {
  /// The key that marks a section as one that leaps.
  const DELAY_KEY: &'static str = "jump_delay";

  /// Reads how `section`'s monster leaps, striking by `strike`; `None` for one that does not.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>, strike: MonsterStrike) -> Option<Self> {
    let delay: u32 = section.read(Self::DELAY_KEY)?;

    Some(Self {
      delay: Duration::from_millis(u64::from(delay)),
      haste: section
        .require("jump_factor")
        .filter(|haste: &f32| *haste > 0.0)
        .unwrap_or(1.0),
      least_distance: section.require_or("jump_min_distance", 0.0),
      most_distance: section.require_or("jump_max_distance", 0.0),
      most_angle: section.require_or("jump_max_angle", 0.0),
      most_height: section.read_or("jump_max_height", f32::INFINITY),
      reach: AttackReach::of_jump(section.require_or("jump_hit_trace_range", 0.0)),
      strike,
    })
  }

  /// Whether a monster facing `heading` may leap at prey `offset` metres from it (`CControlJump::can_jump`).
  pub(crate) fn can_reach(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let facing: Vec3 = MovementHeading { pitch: 0.0, ..heading }.get_rotation() * Vec3::Z;

    (self.least_distance..=self.most_distance).contains(&offset.length())
      && offset.y.abs() <= self.most_height
      && facing.angle_between(offset.with_y(0.0)) <= self.most_angle
  }
}
