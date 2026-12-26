use serde::Serialize;
use xrf_game_config::ConfigReader;
use xrf_game_contract::{Hit, HitKind, MovementHeading};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::monster::attack_gait::AttackGait;
use crate::monster::attack_reach::AttackReach;

/// One way a monster strikes, a row of the section its `attack_params` names (`SAAParam`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct MonsterStrike {
  /// How the monster goes as it strikes so.
  pub(crate) gait: AttackGait,
  pub(crate) power: f32,
  /// Impulse in N·s it pushes with.
  pub(crate) impulse: f32,
  /// Which way it pushes, seen from the monster facing `+z`, unit length.
  pub(crate) direction: Vec3,
  pub(crate) reach: AttackReach,
}

impl MonsterStrike {
  /// What the motions of strikes on the run have in their names (`eAnimAttackRun`).
  const RUNNING: &'static str = "run";

  /// Reads row `key` of `section`: when in its motion it lands, its power, its impulse and that's direction, the angles
  /// it reaches left, right, down and up, and how far; its name tells the run it is made on. `None`, its issue, for a
  /// row of anything else.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>, key: &str) -> Option<Self> {
    let numbers: Result<Vec<f32>, _> = section
      .get_text(key)?
      .split(',')
      .map(|number| number.trim().parse::<f32>())
      .collect();

    match numbers.as_deref() {
      Ok([_, power, impulse, x, y, z, left, right, down, up, distance]) => Some(Self {
        gait: if key.contains(Self::RUNNING) {
          AttackGait::Running
        } else {
          AttackGait::Standing
        },
        power: *power,
        impulse: *impulse,
        direction: Vec3::new(*x, *y, *z).normalize_or_zero(),
        reach: AttackReach {
          distance: *distance,
          yaw: AttackReach::create_angles(*left, *right),
          pitch: AttackReach::create_angles(*down, *up),
        },
      }),
      _ => {
        section.push_key(key, "is not eleven numbers");

        None
      }
    }
  }

  /// Returns the hit `attacker`, facing `heading`, lands on `target` by it (`CBaseMonster::HitEntity`).
  pub(crate) fn create_hit(&self, attacker: ObjectId, heading: MovementHeading, target: ObjectId) -> Hit {
    Hit {
      target,
      owner: attacker,
      weapon: None,
      bone: None,
      kind: HitKind::Wound,
      power: self.power,
      armor_piercing: 0.0,
      direction: heading.get_rotation() * self.direction,
      impulse: self.impulse,
    }
  }
}
