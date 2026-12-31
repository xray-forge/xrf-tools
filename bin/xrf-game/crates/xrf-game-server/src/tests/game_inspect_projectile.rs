use std::time::Duration;

use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_state::fixtures::fixture_states::{player_id, state};
use xrf_game_state::{GameProjectile, GameProjectileStage};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_projectile::GameInspectProjectile;

#[test]
fn tells_a_projectiles_speed_and_owner_and_what_ends_it() {
  let objects: ObjectRegistry = state().world.objects;
  let rocket: GameProjectile = GameProjectile {
    id: ObjectId::of_index(70),
    owner: player_id(),
    weapon: Some(ObjectId::of_index(3)),
    position: Vec3::ZERO,
    velocity: Vec3::new(3.0, 0.0, 4.0),
    stage: GameProjectileStage::Burning,
    fuse_left: Some(Duration::from_millis(2500)),
    is_ended_by_contact: true,
    burn_left: Some(Duration::from_millis(500)),
    detonation_power: None,
  };
  let grenade: GameProjectile = GameProjectile {
    owner: ObjectId::of_index(900),
    weapon: None,
    velocity: Vec3::ZERO,
    stage: GameProjectileStage::Resting,
    is_ended_by_contact: false,
    burn_left: None,
    detonation_power: Some(2.0),
    ..rocket
  };
  let described: Vec<String> = GameInspectProjectile::of(&rocket, &objects).describe();

  assert!(
    described[0].starts_with("burning at 5.0 m/s, thrown by 50 "),
    "{described:?}"
  );
  assert!(described[1].starts_with("launched by 3 "), "{described:?}");
  assert_eq!(
    described[2..],
    [
      "its fuse ends it in 2.5 s",
      "the first thing it hits ends it",
      "no blast sets it off",
      "its engine burns for 0.5 s more",
    ]
  );
  assert_eq!(
    GameInspectProjectile::of(&grenade, &objects).describe(),
    [
      "resting at 0.0 m/s, thrown by one now gone",
      "its fuse ends it in 2.5 s",
      "a blast of power 2 or more sets it off",
    ]
  );
}
