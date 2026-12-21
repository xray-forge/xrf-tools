use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::ObjectId;

use crate::config::armor_config::ArmorConfig;
use crate::config::health_configs::HealthConfigs;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::tests::fixtures::configs;
use crate::tests::scene::{Scene, bullet};
use crate::tests::scene_worn::SceneWorn;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

/// A stalker taking hits whole for its rank in its scene, wearing the vest outfit and, when asked, the bare helmet.
struct Wearer {
  scene: Scene,
  stalker: ObjectId,
  outfit: ObjectId,
  helmet: Option<ObjectId>,
}

/// Returns a [`Wearer`], its helmet on where `is_helmeted`.
fn wearer(is_helmeted: bool) -> Wearer {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let worn: SceneWorn = scene.wear(stalker, Some("vest_outfit"), is_helmeted.then_some("bare_helmet"));

  Wearer {
    scene,
    stalker,
    outfit: worn.outfit.expect("an outfit"),
    helmet: worn.helmet,
  }
}

/// A hit of `kind` and `power` on `target`'s spine.
fn hit(target: ObjectId, kind: HitKind, power: f32) -> Hit {
  Hit {
    kind,
    ..bullet(target, Some("bip01_spine"), power, 0.0)
  }
}

#[test]
fn reads_outfit_and_helmet_sections() {
  let configs: HealthConfigs = configs();
  let vest: &ArmorConfig = configs.get_armor("vest_outfit").expect("the vest");
  let helmet: &ArmorConfig = configs.get_armor("bare_helmet").expect("the helmet");

  assert!(!vest.is_helmet && vest.uses_condition);
  assert_near(vest.hit_fraction, 0.4);
  assert_near(vest.get_protection(HitKind::LightBurn), 0.1);
  assert_near(vest.get_protection(HitKind::FireWound), 0.0);
  assert_near(vest.get_protection(HitKind::Wound2), 1.0);
  assert_near(vest.bones.get_armor(Some("bip01_spine")), 0.5);
  assert_near(vest.bones.ap_scale, 0.8);
  assert_near(vest.immunities.get(HitKind::FireWound), 0.5);
  assert_eq!(vest.fire_wound_params, None);
  assert!(helmet.is_helmet && !helmet.uses_condition);
  assert_eq!(
    configs.get_armor("jurko_outfit").expect("the outfit").fire_wound_params,
    Some((0.5, 0.5))
  );
  assert!(configs.get_armor("bread").is_none());
  assert!(configs.get("vest_outfit").is_none(), "no creature");
}

#[test]
fn keeps_the_hit_fraction_of_a_bullet_the_outfit_stops_and_wears_it() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    ..
  } = wearer(false);
  let damages: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_spine"), 1.0, 0.3)]);

  // The vest keeps 0.4, the immunity halves, the body counts three quarters.
  assert_near(damages[0].lost, 0.4 * 0.5 * 0.75);
  assert_near(scene.get_condition(outfit), 0.5);
}

#[test]
fn lets_a_bullet_past_the_armour_its_condition_leaves() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    ..
  } = wearer(false);
  let whole: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_spine"), 1.0, 1.0)]);

  scene.set_condition(outfit, 0.5);
  scene.set_health(stalker, 1.0);

  let worn: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_spine"), 1.0, 1.0)]);

  assert_near(whole[0].lost, 0.5 / 0.8 * 0.375);
  assert_near(worn[0].lost, 0.75 / 0.8 * 0.375);
}

#[test]
fn passes_a_bullet_on_a_bone_without_armour_whole_and_unworn() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    ..
  } = wearer(false);
  let damages: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_l_thigh"), 1.0, 0.3)]);

  assert_near(damages[0].lost, 0.375);
  assert_near(scene.get_condition(outfit), 1.0);
}

#[test]
fn wears_the_outfit_before_the_next_hit_of_the_tick() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    ..
  } = wearer(false);
  let shot: Hit = bullet(stalker, Some("bip01_spine"), 1.0, 0.45);
  let damages: Vec<CreatureDamage> = scene.step(&[shot.clone(), shot]);

  assert_near(damages[0].lost, 0.4 * 0.375);
  assert_near(damages[1].lost, 0.2 / (0.45 * 0.8) * 0.375);
  assert_near(scene.get_condition(outfit), 0.0);
}

#[test]
fn meets_the_helmet_after_the_outfit() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    helmet,
  } = wearer(true);
  let damages: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_head"), 0.2, 0.3)]);

  // No outfit armour on the head; the helmet stops it, keeping half, and has no condition to wear.
  assert_near(damages[0].lost, 0.1 * 0.5 * 4.0);
  assert_near(scene.get_condition(outfit), 1.0);
  assert_near(scene.get_condition(helmet.expect("a helmet")), 1.0);
}

#[test]
fn takes_its_protection_off_other_kinds() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    ..
  } = wearer(false);
  let damages: Vec<CreatureDamage> =
    scene.step(&[hit(stalker, HitKind::Strike, 0.5), hit(stalker, HitKind::Burn, 0.5)]);

  // A strike loses the whole protection and wears the vest to 0.95; the burn then loses a tenth of what is left.
  assert_near(damages[0].lost, 0.5 - 0.2);
  assert_near(damages[1].lost, (0.5 - 0.1 * 0.95 * 0.1) * 0.75);
  assert_near(scene.get_condition(outfit), 1.0 - 0.5 * 0.1);
}

#[test]
fn weighs_a_bullet_by_the_other_formula_when_both_its_numbers_are_given() {
  let configs: HealthConfigs = configs();
  let outfit: &ArmorConfig = configs.get_armor("jurko_outfit").expect("the outfit");
  let take = |armor_piercing: f32| {
    outfit
      .take(1.0, armor_piercing, HitKind::FireWound, Some("bip01_spine"), 1.0)
      .0
  };

  assert_near(take(0.2), 0.2);
  assert_near(take(0.5), 0.4);
  assert_near(take(1.5), 1.25 / (1.5 * 0.85));
  assert_near(take(3.0), 1.0);
}

#[test]
fn tells_the_outfit_then_the_helmet_worn_and_leaves_out_other_items() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    helmet,
  } = wearer(true);

  scene.set_condition(outfit, 0.7);

  let model: CreatureDamageModel<'_> = scene.get_damage_model(stalker);
  let worn: Vec<(ObjectId, f32, bool)> = model
    .armors
    .iter()
    .map(|armor| (armor.item, armor.condition, armor.config.is_helmet))
    .collect();

  assert_eq!(worn, [(outfit, 0.7, false), (helmet.expect("a helmet"), 1.0, true)]);

  let other: ObjectId = scene.add_stalker(50);

  scene.wear(other, Some("bread"), None);

  assert!(scene.get_damage_model(other).armors.is_empty());
}
