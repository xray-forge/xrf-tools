use std::time::Duration;

use xrf_game_ballistics::Bullet;
use xrf_game_contract::{Shot, ShotAim};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::state::game_stores::GameStores;

#[test]
fn entering_a_level_drops_the_bullets_and_corpses_left_and_updates_a_life_at_once() {
  let mut stores: GameStores = GameStores::default();
  let shooter: ObjectId = ObjectId::of_index(0);
  let shot: Shot = Shot {
    weapon: ObjectId::of_index(1),
    shooter,
    ammo: EntityName::new("ammo"),
    aim: ShotAim {
      origin: Vec3::ZERO,
      direction: Vec3::Y,
    },
    dispersion: 0.0,
    speed: 900.0,
    power: 0.5,
    impulse: 100.0,
    range: 500.0,
    armor_piercing: 0.5,
    hit_probability: 1.0,
    pellets: 1,
    is_ricochet_allowed: true,
  };

  stores.bullets.push(Bullet::fire(&shot, Vec3::Y));
  stores.alife.until_update = Duration::from_millis(200);
  assert!(stores.corpses.register(ObjectId::of_index(2), 1));

  stores.enter_level();

  assert_eq!(stores, GameStores::default());
}
