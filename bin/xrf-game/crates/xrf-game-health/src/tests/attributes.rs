use xrf_game_attributes::AttributeId;
use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;

use crate::tests::fixtures::{find_attribute, find_damage_type};
use crate::tests::scene::{Scene, bullet};

const TIME_FACTOR: f32 = 100.0;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

fn radiation(target: ObjectId, power: f32) -> Hit {
  Hit {
    damage_type: find_damage_type("radiation"),
    ..bullet(target, None, power, 0.0)
  }
}

#[test]
fn takes_a_hit_by_the_immunity_its_modifiers_lower() {
  let mut plain: Scene = Scene::new();
  let mut boosted: Scene = Scene::new();
  let hit = |scene: &mut Scene| {
    let stalker: ObjectId = scene.add_stalker(50);

    (stalker, scene.step(&[bullet(stalker, None, 0.2, 0.0)]).remove(0).lost)
  };
  let (_, lost) = hit(&mut plain);
  let stalker: ObjectId = boosted.add_stalker(50);

  // The boost takes off half of the bullet immunity of 0.5, as a booster lowers `GetHitImmunity`.
  boosted.boost(stalker, find_attribute("immunity_bullet"), -0.25);

  let boosted_lost: f32 = boosted.step(&[bullet(stalker, None, 0.2, 0.0)]).remove(0).lost;

  assert_near(boosted_lost, lost * 0.5);
}

#[test]
fn brings_radiation_by_a_radiation_hit_less_its_protection_and_takes_no_health() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");

  scene.step(&[radiation(actor, 0.2)]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.2);
  assert_near(scene.get_health(actor), 1.0);

  scene.boost(actor, find_attribute("protection_radiation"), 0.15);
  scene.step(&[radiation(actor, 0.2)]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.25);
}

#[test]
fn harms_by_the_radiation_held_which_leaves_by_its_rate_and_its_boost() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");

  scene.set_time_factor(TIME_FACTOR);
  scene.set_attribute(actor, AttributeId::RADIATION, 0.5);
  scene.step(&[]);

  // The loss is 0.5 radiation at 0.5 a game second, less the 0.1 from full satiety. Radiation falls by 0.01.
  assert_near(scene.get_health(actor), 1.0 - 0.25 + 0.1);
  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.49);

  scene.boost(actor, AttributeId::RADIATION_DECAY, 0.09);
  scene.step(&[]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.39);
}

#[test]
fn starves_below_the_critical_satiety_and_feeds_above_it() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");

  scene.set_time_factor(TIME_FACTOR);
  scene.set_health(actor, 0.5);
  scene.set_attribute(actor, AttributeId::SATIETY, 0.0);
  scene.step(&[]);

  assert_near(scene.get_health(actor), 0.4);

  // A satiety halfway from the critical 0.25 to full gives half the rate.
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

  // The gain is the entity's 0.001 a game second and the boost's 0.009. `satiety_health_v` applies to the actor only.
  assert_near(scene.get_health(stalker), 0.51);
}

#[test]
fn takes_health_by_what_an_uninjured_creature_wears_though_it_has_no_attributes_of_its_own() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");

  scene.set_time_factor(TIME_FACTOR);
  scene.step(&[]);
  assert_near(scene.get_health(actor), 1.0);

  // The gear takes 0.3 a game second, less the 0.1 from full satiety.
  scene.wear_modifier(actor, AttributeId::HEALTH_RESTORE, -0.3);
  scene.step(&[]);

  assert_near(scene.get_health(actor), 0.8);
}
