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

    (
      stalker,
      scene.step(&[bullet(stalker, None, 0.2, 0.0)]).remove(0).harm.lost,
    )
  };
  let (_, lost) = hit(&mut plain);
  let stalker: ObjectId = boosted.add_stalker(50);

  // The boost takes off half of the bullet immunity of 0.5, as a booster lowers `GetHitImmunity`.
  boosted.boost(stalker, find_attribute("immunity_bullet"), -0.25);

  let boosted_lost: f32 = boosted.step(&[bullet(stalker, None, 0.2, 0.0)]).remove(0).harm.lost;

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
fn irradiates_the_wearer_of_what_emits_and_cleanses_by_what_absorbs() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_time_factor(TIME_FACTOR);
  scene.wear_modifier(stalker, AttributeId::RADIATION_GAIN, -0.02);
  scene.wear_modifier(actor, AttributeId::RADIATION_GAIN, 0.03);
  scene.step(&[]);

  // A game second is a tick here. The actor held no radiation that could decay, and the stalker none to cleanse.
  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.03);
  assert!(!scene.has_attributes(stalker), "nothing to write");

  scene.step(&[]);

  // Another 0.03, less the 0.01 that decays.
  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.05);

  scene.wear_modifier(actor, AttributeId::RADIATION_GAIN, -0.5);
  scene.step(&[]);

  assert_near(scene.get_attribute(actor, AttributeId::RADIATION), 0.0);
}

#[test]
fn irradiates_neither_the_dead_nor_one_that_holds_all_it_can() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_time_factor(TIME_FACTOR);
  scene.set_attribute(stalker, AttributeId::RADIATION, 1.0);
  scene.wear_modifier(stalker, AttributeId::RADIATION_GAIN, 0.5);
  // The stalker outlives the radiation it holds.
  scene.wear_modifier(stalker, AttributeId::HEALTH_RESTORE, 10.0);
  scene.set_health(actor, 0.0);
  scene.step(&[]);
  scene.wear_modifier(actor, AttributeId::RADIATION_GAIN, 0.5);

  let written: Option<u64> = scene.get_attributes_tick(stalker);

  scene.step(&[]);

  assert!(!scene.has_attributes(actor), "the dead gain nothing");
  assert_near(scene.get_attribute(stalker, AttributeId::RADIATION), 1.0);
  assert_eq!(scene.get_attributes_tick(stalker), written, "nothing to write");
}

#[test]
fn irradiates_no_creature_that_a_hit_of_the_tick_kills() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_time_factor(TIME_FACTOR);
  scene.wear_modifier(stalker, AttributeId::RADIATION_GAIN, 0.5);
  scene.set_health(stalker, 0.01);
  scene.step(&[bullet(stalker, None, 1.0, 0.0)]);

  assert!(scene.get_health(stalker) <= 0.0, "killed");
  assert!(!scene.has_attributes(stalker), "nothing to write");
}

#[test]
fn takes_a_protection_off_a_hit_of_a_type_that_takes_health() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let weigh = |scene: &mut Scene, power: f32| scene.step(&[bullet(stalker, None, power, 0.0)]).remove(0).harm.lost;
  let lost: f32 = weigh(&mut scene, 0.1);

  scene.wear_modifier(stalker, find_attribute("protection_bullet"), 0.1);

  assert_near(weigh(&mut scene, 0.2), lost);
  assert_near(weigh(&mut scene, 0.05), 0.0);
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
