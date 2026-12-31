use xrf_game_contract::Shot;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_fragments::ExplosionFragments;
use crate::flight::bullet_density::BulletDensity;
use crate::flight::bullet_source::BulletSource;
use crate::flight::bullet_trajectory::BulletTrajectory;

/// Bullet in flight, or a fragment, which flies alike (`SBullet`).
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct Bullet {
  #[state(required)]
  pub source: BulletSource,
  /// Creature its hits are credited to.
  #[state(required)]
  pub owner: ObjectId,
  pub position: Vec3,
  /// Unit length.
  pub direction: Vec3,
  /// Metres a second.
  pub speed: f32,
  /// Speed at which it left, which scales the hit power.
  pub max_speed: f32,
  pub trajectory: BulletTrajectory,
  /// Seconds since the trajectory last started.
  pub life_time: f32,
  /// Metres flown.
  pub distance: f32,
  /// Range in metres.
  pub max_distance: f32,
  pub power: f32,
  pub impulse: f32,
  pub armor_piercing: f32,
  /// Chance from 0 to 1 to hit the player, reached after [`BallisticsConfig::hit_probability_distance`] of flight.
  #[state(default = "Bullet::certain_hit")]
  pub hit_probability: f32,
  /// Whether the bullet may still ricochet, once at most.
  pub is_ricochet_allowed: bool,
  /// Whether the bullet ricocheted on its last trace.
  pub has_ricocheted: bool,
  /// Material the bullet is inside, entered through a face's front.
  pub density: Option<BulletDensity>,
}

impl Bullet {
  /// Metres a round flies before it can hit its shooter (`parent_ignore_distance`).
  const OWNER_IGNORE_DISTANCE: f32 = 3.0;

  /// Creates one pellet of `shot` leaving toward the unit vector `direction` (`SBullet::Init`).
  pub fn fire(shot: &Shot, direction: Vec3) -> Self {
    Self {
      max_distance: shot.range,
      power: shot.power,
      impulse: shot.impulse,
      armor_piercing: shot.armor_piercing,
      hit_probability: shot.hit_probability,
      is_ricochet_allowed: shot.is_ricochet_allowed,
      ..Self::launch(
        BulletSource::Round {
          weapon: shot.weapon,
          ammo: shot.ammo.clone(),
        },
        shot.shooter,
        shot.aim.origin,
        direction,
        shot.speed,
      )
    }
  }

  /// Creates one of the `fragments` of `explosion` leaving `position` toward the unit vector `direction`
  /// (`CExplosive::Explode`). It may ricochet, and never misses the player by chance.
  pub(crate) fn throw(fragments: &ExplosionFragments, explosion: &Explosion, position: Vec3, direction: Vec3) -> Self {
    Self {
      max_distance: fragments.range,
      power: fragments.power,
      impulse: fragments.impulse,
      armor_piercing: fragments.armor_piercing,
      ..Self::launch(
        BulletSource::Fragment {
          entity: explosion.entity.clone(),
        },
        explosion.owner,
        position,
        direction,
        fragments.speed,
      )
    }
  }

  /// Creates a bullet of no range or power leaving `position` toward the unit vector `direction` at `speed`.
  fn launch(source: BulletSource, owner: ObjectId, position: Vec3, direction: Vec3, speed: f32) -> Self {
    Self {
      source,
      owner,
      position,
      direction,
      speed,
      max_speed: speed,
      trajectory: BulletTrajectory {
        start_position: position,
        start_velocity: direction * speed,
      },
      life_time: 0.0,
      distance: 0.0,
      max_distance: 0.0,
      power: 0.0,
      impulse: 0.0,
      armor_piercing: 0.0,
      hit_probability: Self::certain_hit(),
      is_ricochet_allowed: true,
      has_ricocheted: false,
      density: None,
    }
  }

  /// Returns the body the bullet flies through unharmed: that of its shooter for the first
  /// [`Self::OWNER_IGNORE_DISTANCE`], as in `test_callback`.
  ///
  /// X-Ray also checks there whether the bullet ricocheted, but clears that flag before every query, so distance alone
  /// decides. It spares whoever threw a grenade the fragments as well; here they hit anyone.
  pub(crate) fn find_ignored_body(&self) -> Option<ObjectId> {
    match self.source {
      BulletSource::Round { .. } => (self.distance < Self::OWNER_IGNORE_DISTANCE).then_some(self.owner),
      BulletSource::Fragment { .. } => None,
    }
  }

  /// Returns the chance to hit the player `distance` metres ahead.
  ///
  /// The chance falls linearly from 1 at the muzzle to the weapon's over
  /// [`BallisticsConfig::hit_probability_distance`].
  pub(crate) fn get_hit_chance(&self, config: &BallisticsConfig, distance: f32) -> f32 {
    let share: f32 = ((self.distance + distance) / config.hit_probability_distance).min(1.0);

    1.0 + (self.hit_probability - 1.0) * share
  }

  /// Returns the chance of a bullet saved without one, which always hits.
  fn certain_hit() -> f32 {
    1.0
  }
}
