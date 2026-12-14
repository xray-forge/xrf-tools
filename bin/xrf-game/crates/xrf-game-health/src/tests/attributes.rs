use xrf_game_attributes::AttributeId;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::ObjectId;
use xrf_spawn::ClsId;

use crate::tests::scene::{Scene, bullet};

/// Game seconds a tick, at a factor of a hundred.
const TIME_FACTOR: f32 = 100.0;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

/// A radiation hit of `power` on `target`.
fn radiation(target: ObjectId, power: f32) -> Hit {
  Hit {
    kind: HitKind::Radiation,
    ..bullet(target, None, (power, 0.0))
  }
}

#[test]
fn takes_a_hit_by_the_immunity_its_modifiers_lower() {
  let mut plain: Scene = Scene::new();
  let mut boosted: Scene = Scene::new();
  let hit = |scene: &mut Scene| {
    let stalker: ObjectId = scene.add_stalker(50);

    (stalker, scene.step(&[bullet(stalker, None, (0.2, 0.0))]).remove(0).lost)
  };
  let (_, lost) = hit(&mut plain);
  let stalker: ObjectId = boosted.add_stalker(50);

  // Half the fire wound immunity of 0.5 gone, as a booster lowers `GetHitImmunity`.
  boosted.boost(stalker, AttributeId::IMMUNITY_FIRE_WOUND, -0.25);

  let boosted_lost: f32 = boosted.step(&[bullet(stalker, None, (0.2, 0.0))]).remove(0).lost;

  assert_near(boosted_lost, lost * 0.5);
}

#[test]
fn brings_radiation_by_a_radiation_hit_less_its_protection_and_takes_no_health() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add(("actor", ClsId::SActor));

  scene.step(&[radiation(actor, 0.2)]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.2);
  assert_near(scene.get_health(actor), 1.0);

  scene.boost(actor, AttributeId::PROTECTION_RADIATION, 0.15);
  scene.step(&[radiation(actor, 0.2)]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.25);
}

#[test]
fn harms_by_the_radiation_held_which_leaves_by_its_rate_and_its_boost() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add(("actor", ClsId::SActor));

  scene.set_time_factor(TIME_FACTOR);
  scene.set_attribute(actor, AttributeId::RADIATION, 0.5);
  scene.step(&[]);

  // 0.5 radiation by 0.5 a game second, less the 0.1 full satiety gives; 0.01 radiation leaves.
  assert_near(scene.get_health(actor), 1.0 - 0.25 + 0.1);
  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.49);

  scene.boost(actor, AttributeId::RADIATION_DECAY, 0.09);
  scene.step(&[]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.39);
}

#[test]
fn starves_below_the_critical_satiety_and_feeds_above_it() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add(("actor", ClsId::SActor));

  scene.set_time_factor(TIME_FACTOR);
  scene.set_health(actor, 0.5);
  scene.set_attribute(actor, AttributeId::SATIETY, 0.0);
  scene.step(&[]);

  assert_near(scene.get_health(actor), 0.4);

  // Halfway from the critical 0.25 to full gives half the rate.
  scene.set_attribute(actor, AttributeId::SATIETY, 0.625);
  scene.step(&[]);

  assert_near(scene.get_health(actor), 0.45);
}

#[test]
fn regains_health_faster_by_its_boost() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_time_factor(TIME_FACTOR);
  scene.set_health(stalker, 0.5);
  scene.boost(stalker, AttributeId::HEALTH_RESTORE, 0.009);
  scene.step(&[]);

  // The section's 0.001 a game second and the boost's 0.009; its section's `satiety_health_v` is the actor's alone.
  assert_near(scene.get_health(stalker), 0.51);
}
