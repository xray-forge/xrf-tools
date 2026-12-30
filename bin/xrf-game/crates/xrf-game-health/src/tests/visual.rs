use xrf_game_objects::ObjectId;

use crate::definition::creature_visual_definition::CreatureVisualDefinition;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::hit_immunities_source::HitImmunitiesSource;
use crate::tests::fixtures::{VEST_VISUAL, find_rule};
use crate::tests::scene::{Scene, bullet};

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

#[test]
fn a_definition_takes_the_name_of_its_visual() {
  let name = CreatureVisualDefinition::get_name_of;

  assert_eq!(name("actors\\Hero\\stalker_hero_1"), "actors.hero.stalker_hero_1");
  assert_eq!(name("actors/hero/stalker-hero"), "actors.hero.stalker-hero");
  assert_eq!(name("dynamics\\box v1.2"), "dynamics.box_v1_2");
  assert_eq!(name("\\actors\\hero"), "actors.hero");
}

#[test]
fn weighs_a_stalker_hit_by_its_visuals_armour_and_immunities() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_visual(stalker, VEST_VISUAL);

  let damages: Vec<CreatureDamage> = scene.step(&[
    bullet(stalker, Some("bip01_spine"), 1.0, 0.5),
    bullet(stalker, Some("bip01_spine"), 1.0, 0.2),
    bullet(stalker, Some("bip01_r_thigh"), 1.0, 0.2),
  ]);

  // The vest applies its share over the AP scale or its fraction, then the visual's immunity and the body's scale
  // apply.
  assert_near(damages[0].harm.lost, 0.8 * 0.25 * 0.75);
  assert_near(damages[1].harm.lost, 0.2 * 0.25 * 0.75);
  assert_near(damages[2].harm.lost, 0.25 * 0.75);
}

#[test]
fn tells_what_weighs_a_creatures_hits() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let boar: ObjectId = scene.add("boar");

  scene.set_visual(stalker, VEST_VISUAL);
  scene.set_visual(boar, VEST_VISUAL);

  let model: CreatureDamageModel<'_> = scene.get_damage_model(stalker);

  assert!(model.rank_factor.is_some());
  assert_eq!(model.immunities_source, HitImmunitiesSource::Visual);
  assert_near(model.immunities.get(&find_rule("bullet")), 0.25);
  assert_near(
    model
      .visual_armor
      .expect("the vest")
      .bullets
      .get_armor(Some("bip01_spine")),
    0.3,
  );
  assert_eq!(model.spared_until, None);

  let model: CreatureDamageModel<'_> = scene.get_damage_model(boar);

  assert_eq!((model.rank_factor, model.visual_armor), (None, None));
  assert_eq!(model.immunities_source, HitImmunitiesSource::Creature);
  assert_near(model.immunities.get(&find_rule("bullet")), 0.5);
  assert!(model.creature.health.skin.is_some());
}

#[test]
fn weighs_no_monsters_hit_by_its_visual() {
  let mut scene: Scene = Scene::new();
  let boar: ObjectId = scene.add("boar");

  scene.set_visual(boar, VEST_VISUAL);

  let damages: Vec<CreatureDamage> = scene.step(&[bullet(boar, None, 1.0, 0.6)]);

  assert_near(damages[0].harm.lost, 0.5 * 0.5 * 0.5);
}

#[test]
fn leaves_a_stalker_its_own_values_under_a_visual_that_gives_nothing() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_visual(stalker, "actors\\stalker_bare");

  let model: CreatureDamageModel<'_> = scene.get_damage_model(stalker);

  assert_eq!(model.immunities_source, HitImmunitiesSource::Creature);
  assert_eq!(model.visual_armor, None);
}
