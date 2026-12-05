use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::ObjectId;
use xrf_spawn::ClsId;

use crate::config::bone_protections::BoneProtections;
use crate::config::creature_visual_config::CreatureVisualConfig;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::hit_kind::HitKind;
use crate::tests::fixtures::{VEST_VISUAL, visual};
use crate::tests::scene::{Scene, bullet};

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

fn protections(text: &str) -> BoneProtections {
  let file: ConfigFile = ConfigFile::parse("system.ltx", text).expect("parsed");
  let mut issues: ConfigIssues = ConfigIssues::default();

  BoneProtections::read(&mut file.read_section("protection", &mut issues).expect("the section"))
}

#[test]
fn reads_bone_armour_and_skips_the_fractions() {
  let protections: BoneProtections = protections(
    "[protection]\nhit_fraction_npc = 0.3\nhit_fraction_actor = 0.5\nap_scale = 0.8\ndefault = 1, 0.05\nBIP01_Spine = \
     1, 0.2, 1\nbip01_head = 1\n",
  );

  assert_near(protections.hit_fraction, 0.3);
  assert_near(protections.ap_scale, 0.8);
  assert_near(protections.get_armor(Some("bip01_spine")), 0.2);
  assert_near(protections.get_armor(Some("bip01_head")), 0.0);
  assert_near(protections.get_armor(Some("bip01_pelvis")), 0.05);
  assert_near(protections.get_armor(None), 0.05);
  assert_near(protections.get_default_armor(), 0.05);
  assert_eq!(protections.get_armors(), [("bip01_head", 0.0), ("bip01_spine", 0.2)]);
}

#[test]
fn takes_bullets_through_bone_armour_by_piercing() {
  let protections: BoneProtections =
    protections("[protection]\nhit_fraction_npc = 0.2\nap_scale = 0.5\nspine = 1, 0.3\n");
  let spine: Option<&str> = Some("spine");

  assert_near(protections.take((1.0, 0.5), spine), 0.8);
  assert_near(protections.take((1.0, 0.31), spine), 0.2);
  assert_near(protections.take((1.0, 1.0), spine), 1.0);
  assert_near(protections.take((1.0, 0.2), spine), 0.2);
  assert_near(protections.take((1.0, 0.0), Some("head")), 1.0);
}

#[test]
fn keeps_a_hit_fraction_above_whole_as_x_ray_clamps() {
  let protections: BoneProtections = protections("[protection]\nhit_fraction_npc = 1.5\nspine = 1, 0.3\n");

  assert_near(protections.take((1.0, 0.9), Some("spine")), 1.5);
}

#[test]
fn reads_a_visuals_immunities_and_protection() {
  let (config, issues): (CreatureVisualConfig, ConfigIssues) = visual(VEST_VISUAL);

  assert!(issues.is_empty(), "{:?}", issues.iter().collect::<Vec<_>>());
  assert_near(config.immunities.expect("immunities").get(HitKind::FireWound), 0.25);
  assert_near(
    config.protections.expect("protections").get_armor(Some("bip01_spine")),
    0.3,
  );
}

#[test]
fn tells_what_a_visual_misses() {
  let (config, issues): (CreatureVisualConfig, ConfigIssues) =
    visual("[immunities]\n[bone_protection]\nbones_protection_sect = no_such_protection\n");

  assert!(config.is_empty());
  assert_eq!(issues.len(), 2, "{:?}", issues.iter().collect::<Vec<_>>());
  assert!(
    visual("[capture]\nbone = head\n").0.is_empty(),
    "a visual naming neither changes nothing"
  );
}

#[test]
fn weighs_a_stalker_hit_by_its_visuals_armour_and_immunities() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_visual(stalker, VEST_VISUAL);

  let damages: Vec<CreatureDamage> = scene.step(&[
    bullet(stalker, Some("bip01_spine"), (1.0, 0.5)),
    bullet(stalker, Some("bip01_spine"), (1.0, 0.2)),
    bullet(stalker, Some("bip01_r_thigh"), (1.0, 0.2)),
  ]);

  // Through the vest by the share over its AP scale, or its fraction, then the visual's immunity and the body's scale.
  assert_near(damages[0].lost, 0.8 * 0.25 * 0.75);
  assert_near(damages[1].lost, 0.2 * 0.25 * 0.75);
  assert_near(damages[2].lost, 0.25 * 0.75);
}

#[test]
fn tells_what_weighs_a_creatures_hits() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let boar: ObjectId = scene.add(("boar", ClsId::SmBoarW));

  scene.set_visual(stalker, VEST_VISUAL);
  scene.set_visual(boar, VEST_VISUAL);

  let model: CreatureDamageModel<'_> = scene.health.get_damage_model(stalker, &scene.objects).expect("a model");

  assert!(model.rank_factor.is_some());
  assert!(model.is_visual_immunities);
  assert_near(model.immunities.get(HitKind::FireWound), 0.25);
  assert_eq!(
    model.immunities.get_factors().len(),
    9,
    "burns and wounds share a key each"
  );
  assert_near(model.protections.expect("the vest").get_armor(Some("bip01_spine")), 0.3);
  assert_eq!(model.spared_until, None);

  let model: CreatureDamageModel<'_> = scene.health.get_damage_model(boar, &scene.objects).expect("a model");

  assert_eq!((model.rank_factor, model.protections), (None, None));
  assert!(!model.is_visual_immunities);
  assert_near(model.immunities.get(HitKind::FireWound), 0.5);
  assert!(model.config.skin.is_some());
}

#[test]
fn leaves_a_monsters_visual_unread() {
  let mut scene: Scene = Scene::new();
  let boar: ObjectId = scene.add(("boar", ClsId::SmBoarW));

  scene.set_visual(boar, VEST_VISUAL);

  let damages: Vec<CreatureDamage> = scene.step(&[bullet(boar, None, (1.0, 0.6))]);

  assert_near(damages[0].lost, 0.5 * 0.5 * 0.5);
}
