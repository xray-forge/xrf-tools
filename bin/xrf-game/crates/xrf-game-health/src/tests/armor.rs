use xrf_definition::DefinitionIssues;
use xrf_game_contract::Hit;
use xrf_game_objects::{EntityName, ObjectId};

use crate::config::health_configs::HealthConfigs;
use crate::damage::damage_rule::DamageRule;
use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::armor_definitions::ArmorDefinitions;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::tests::fixtures::{configs, find_damage_type, read_armors};
use crate::tests::scene::{Scene, bullet};
use crate::tests::scene_worn::SceneWorn;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

struct Wearer {
  scene: Scene,
  stalker: ObjectId,
  outfit: ObjectId,
  helmet: Option<ObjectId>,
}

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

fn hit(target: ObjectId, damage_type: &str, power: f32) -> Hit {
  Hit {
    damage_type: find_damage_type(damage_type),
    ..bullet(target, Some("bip01_spine"), power, 0.0)
  }
}

#[test]
fn reads_the_values_of_the_types_it_names_and_a_bone_in_any_case() {
  let configs: HealthConfigs = configs();
  let vest: &ArmorDefinition = configs.get_armor(&EntityName::new("vest_outfit")).expect("the vest");

  assert_eq!(vest.protection.get("burn"), Some(&0.1));
  assert_eq!(vest.protection.get("shock"), None);
  assert_near(vest.bullets.get_armor(Some("BIP01_Spine")), 0.5);
  assert_near(vest.bullets.get_armor(None), 0.0);
  assert!(configs.get_armor(&EntityName::new("bread")).is_none());
}

#[test]
fn fails_armour_with_a_plate_over_no_bone_and_a_bone_under_two_plates() {
  let issues: DefinitionIssues = read_armors(
    "[armor.vest]\nbullets.hit_fraction = 0.4\nbullets.plates.1.bones = bip01_spine\nbullets.plates.1.armor = 0.5\n\
     bullets.plates.2.bones = bip01_head, BIP01_Spine\nbullets.plates.2.armor = 0.6\nbullets.plates.3.armor = 0.1\n",
  )
  .1;
  let told: Vec<String> = issues.iter().map(ToString::to_string).collect();

  assert_eq!(issues.count_failures(), 2, "{told:?}");
  assert!(
    told.iter().any(|issue| issue.contains("covers 'BIP01_Spine' again")),
    "{told:?}"
  );
  assert!(
    told.iter().any(|issue| issue.contains("bullets.plates.3.bones")),
    "{told:?}"
  );
}

#[test]
fn puts_plates_over_the_bones_of_zones_and_those_they_name() {
  const ZONES: &str = "[body_zone.head]\nbones = bip01_neck, bip01_head\n[body_zone.torso]\nbones = bip01_spine\n\
                       [body_zone.spine]\nbones = BIP01_Spine, bip01_pelvis\n";
  let read = |plates: &str| -> (ArmorDefinitions, Vec<String>) {
    let (armors, issues) = read_armors(&format!("{ZONES}[armor.vest]\nbullets.hit_fraction = 0.4\n{plates}"));

    (armors, issues.iter().map(ToString::to_string).collect())
  };
  let (armors, issues) = read(
    "bullets.plates.1 = { zones = [torso, spine], bones = [tail], armor = 0.5 }\n\
     bullets.plates.2 = { zones = [head], armor = 0.25 }\n",
  );
  let vest: &ArmorDefinition = armors.get(&EntityName::new("vest")).expect("the vest");

  assert_eq!(issues, Vec::<String>::new());
  // A bone of two zones of one plate is under it once.
  assert_eq!(vest.bullets.plates[0].bones, ["tail", "bip01_spine", "bip01_pelvis"]);
  assert_near(vest.bullets.get_armor(Some("Bip01_Head")), 0.25);

  for (plates, expected) in [
    (
      "bullets.plates.1 = { zones = [torso], armor = 0.5 }\nbullets.plates.2 = { zones = [spine], armor = 0.2 }\n",
      "bullets.plates.2.zones: covers 'BIP01_Spine' of the zone 'spine' again",
    ),
    (
      "bullets.plates.1 = { zones = [spine], armor = 0.5 }\n\
       bullets.plates.2 = { zones = [spine, torso], armor = 0.2 }\n",
      "covers 'BIP01_Spine', 'bip01_pelvis' of the zone 'spine' again",
    ),
    (
      "bullets.plates.1 = { zones = [head], armor = 0.5 }\n\
       bullets.plates.2 = { zones = [head], bones = [bip01_neck, bip01_head], armor = 0.2 }\n",
      "bullets.plates.2.bones: covers 'bip01_neck', 'bip01_head' again",
    ),
    (
      "bullets.plates.1 = { zones = [head], armor = 0.5 }\nbullets.plates.2 = { bones = [Bip01_Neck], armor = 0.2 }\n",
      "bullets.plates.2.bones: covers 'Bip01_Neck' again",
    ),
    (
      "bullets.plates.1 = { zones = [hea], armor = 0.5 }\n",
      "nothing declares [body_zone.hea]",
    ),
    (
      "bullets.plates.1 = { zones = [bare], armor = 0.5 }\n[body_zone.bare]\n",
      "[body_zone.bare] bones: is missing",
    ),
  ] {
    let issues: Vec<String> = read(plates).1;

    assert!(
      issues.len() == 1 && issues[0].contains(expected),
      "{expected}: {issues:?}"
    );
  }
}

#[test]
fn fails_values_that_no_hit_reads_and_types_that_nothing_declares() {
  let issues: DefinitionIssues = read_armors(
    "[armor.vest]\nbullets.hit_fraction = 0.4\nprotection.bullet = 0.1\nprotection.hunger = 0.1\n\
     protection.impakt = 0.1\nwear.hunger = 0.1\nwear.bullet = 1\n",
  )
  .1;

  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "definitions.ltx:3: failure: [armor.vest] protection.bullet: is against a damage type that only plates stop: \
       write its armour under bullets",
      "definitions.ltx:4: failure: [armor.vest] protection.hunger: is against a damage type that no armour stops",
      "definitions.ltx:5: failure: [armor.vest] protection.impakt: nothing declares [damage_type.impakt]; did you mean \
       'impact'?",
      "definitions.ltx:6: failure: [armor.vest] wear.hunger: is by a damage type that passes armour without wearing it",
    ]
  );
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

  // The vest keeps 0.4, the immunity takes half, and the body counts 0.75.
  assert_near(damages[0].harm.lost, 0.4 * 0.5 * 0.75);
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

  assert_near(whole[0].harm.lost, 0.5 / 0.8 * 0.375);
  assert_near(worn[0].harm.lost, 0.75 / 0.8 * 0.375);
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

  assert_near(damages[0].harm.lost, 0.375);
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

  assert_near(damages[0].harm.lost, 0.4 * 0.375);
  assert_near(damages[1].harm.lost, 0.2 / (0.45 * 0.8) * 0.375);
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

  // The outfit has no armour on the head. The helmet stops the bullet, keeps half, and has no condition to wear.
  assert_near(damages[0].harm.lost, 0.1 * 0.5 * 4.0);
  assert_near(scene.get_condition(outfit), 1.0);
  assert_near(scene.get_condition(helmet.expect("a helmet")), 1.0);
}

#[test]
fn takes_its_protection_off_other_damage_types() {
  let Wearer {
    mut scene,
    stalker,
    outfit,
    ..
  } = wearer(false);
  let damages: Vec<CreatureDamage> = scene.step(&[hit(stalker, "impact", 0.5), hit(stalker, "burn", 0.5)]);

  // A strike loses the whole protection and wears the vest to 0.95. The burn then loses a tenth of what is left.
  assert_near(damages[0].harm.lost, 0.5 - 0.2);
  assert_near(damages[1].harm.lost, (0.5 - 0.1 * 0.95 * 0.1) * 0.75);
  assert_near(scene.get_condition(outfit), 1.0 - 0.5 * 0.1);
}

#[test]
fn weighs_a_bullet_by_bands_of_piercing_where_they_are_given() {
  let configs: HealthConfigs = configs();
  let outfit: &ArmorDefinition = configs.get_armor(&EntityName::new("jurko_outfit")).expect("the outfit");
  let bullet: &DamageRule = configs.get_rules().find("bullet").expect("the bullet");
  let take = |armor_piercing: f32| outfit.take(1.0, armor_piercing, bullet, Some("bip01_spine"), 1.0).0;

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
  let worn: Vec<(ObjectId, f32)> = model.armors.iter().map(|armor| (armor.item, armor.condition)).collect();

  assert_eq!(worn, [(outfit, 0.7), (helmet.expect("a helmet"), 1.0)]);

  let other: ObjectId = scene.add_stalker(50);

  scene.wear(other, Some("bread"), None);

  assert!(scene.get_damage_model(other).armors.is_empty());
}
