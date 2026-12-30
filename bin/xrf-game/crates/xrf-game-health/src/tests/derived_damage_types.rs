//! Hits of a damage type that derives from another: frost, which is a sort of burn.

use xrf_game_attributes::ModifierOperation;
use xrf_game_contract::{DamageTypes, Hit};
use xrf_game_objects::ObjectId;

use crate::damage::damage_rule::DamageRule;
use crate::damage::damage_rules::DamageRules;
use crate::definition::armor_rule::ArmorRule;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::health_overrides::HealthOverrides;
use crate::hit::hit_stage::HitStage;
use crate::tests::fixtures::{configs_of, damage_rules, find_attribute, immune_to, list_armor_issues};
use crate::tests::scene::{Scene, bullet};

const FROST: &str = "frost";

/// Returns the damage types of the tests with one more, which is of the rule of `burn` and derives from it.
fn rules_with_frost(armor: ArmorRule) -> DamageRules {
  let known: DamageRules = damage_rules();
  let names: DamageTypes = DamageTypes::new(known.iter().map(|rule| rule.name.clone()).chain([String::from(FROST)]));
  let burn: &DamageRule = known.find("burn").expect("burn");
  let frost: DamageRule = DamageRule {
    id: names.find(FROST).expect("frost"),
    name: String::from(FROST),
    derives_from: Some(String::from("burn")),
    armor,
    immunities: vec![find_attribute("immunity_frost"), find_attribute("immunity_burn")],
    protections: vec![find_attribute("protection_frost"), find_attribute("protection_burn")],
    ..burn.clone()
  };

  DamageRules::new(known.iter().cloned().chain([frost]))
}

/// Returns the effect of a hit of frost with a power of 1 on `target`, on no bone.
fn weigh(scene: &Scene, target: ObjectId) -> CreatureHarm {
  let index: usize = damage_rules().iter().count();

  scene.weigh(index, &bullet(target, None, 1.0, 0.0))
}

fn scene_of(immunities: &str, armor: &str) -> Scene {
  Scene::with_configs(configs_of(
    rules_with_frost(ArmorRule::Flat),
    &format!(
      "[creature_health.stalker]\n[creature_health.actor]\n[creature_health.boar]\n\
       [creature_health.dog]\n[hit_immunities.light]\n[hit_immunities.creature]\n{immunities}"
    ),
    &format!("[armor.visual_vest]\nbullets.hit_fraction = 1\n[armor.vest_outfit]\nbullets.hit_fraction = 1\n{armor}"),
  ))
}

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

#[test]
fn takes_the_values_of_the_type_it_derives_from_where_a_table_gives_none_of_its_own() {
  for (immunities, armor, power) in [
    ("", "", 1.0),
    ("factors.burn = 0.5\n", "", 0.5),
    ("factors.burn = 0.5\nfactors.frost = 0.8\n", "", 0.8),
    ("", "protection.burn = 2\n", 0.8),
    ("", "protection.burn = 2\nprotection.frost = 4\n", 0.6),
    ("", "protection.burn = 2\nprotection.frost = 0\n", 1.0),
  ] {
    let mut scene: Scene = scene_of(immunities, armor);
    let actor: ObjectId = scene.add("actor");

    scene.wear(actor, Some("vest_outfit"), None);
    assert_near(weigh(&scene, actor).power_left, power);
  }
}

#[test]
fn takes_its_own_immunity_before_an_override_of_the_type_it_derives_from() {
  for (own, overridden, power) in [
    ("factors.frost = 0.8\nfactors.burn = 0.5\n", ("burn", 0.1), 0.8),
    ("factors.burn = 0.5\n", ("burn", 0.1), 0.1),
    ("factors.frost = 0.8\nfactors.burn = 0.5\n", ("frost", 0.2), 0.2),
  ] {
    let mut scene: Scene = scene_of(own, "");
    let actor: ObjectId = scene.add("actor");

    scene.overrides = Some(HealthOverrides {
      immunities: immune_to(overridden.0, overridden.1),
      ..HealthOverrides::new(actor)
    });
    assert_near(weigh(&scene, actor).power_left, power);
  }
}

#[test]
fn adds_the_modifiers_of_both_types_and_tells_the_items_that_gave_them() {
  let mut scene: Scene = scene_of("factors.burn = 0.5\n", "");
  let actor: ObjectId = scene.add("actor");

  scene.wear_modifier(actor, find_attribute("protection_frost"), 0.1);
  scene.wear_modifier(actor, find_attribute("protection_burn"), 0.2);
  scene.wear_modifier(actor, find_attribute("immunity_burn"), -0.25);

  let hit: Hit = Hit {
    damage_type: rules_with_frost(ArmorRule::Flat).find(FROST).expect("frost").id,
    ..bullet(actor, None, 1.0, 0.0)
  };
  let harm: CreatureHarm = scene.step(&[hit]).remove(0).harm;

  assert_near(harm.power_left, (1.0 - 0.1 - 0.2) * (0.5 - 0.25));

  let [HitStage::Protection { items }, HitStage::Immunity { items: immune }] =
    [&harm.steps[0].stage, &harm.steps[1].stage]
  else {
    panic!("a protection and an immunity: {:?}", harm.steps);
  };

  assert_eq!(
    items.iter().map(|item| item.modifier.magnitude).collect::<Vec<f32>>(),
    [0.1, 0.2]
  );
  assert_eq!(immune.len(), 1);
  assert_eq!(immune[0].modifier.operation, ModifierOperation::Add);
}

#[test]
fn reads_a_protection_from_a_type_whose_derived_type_alone_reads_it() {
  // Armour answers no burn here, so what an armour gives for burns is read where it answers frost.
  let list = |rules: DamageRules, types: &[&str]| -> usize {
    let values: String = types
      .iter()
      .map(|name| format!("protection.{name} = 0.1\nwear.{name} = 0.1\n"))
      .collect();

    list_armor_issues(&format!("[armor.vest]\nbullets.hit_fraction = 1\n{values}"), &rules).count_failures()
  };
  let unread_burn = |armor: ArmorRule| -> DamageRules {
    DamageRules::new(rules_with_frost(armor).iter().cloned().map(|rule| DamageRule {
      armor: if rule.name == "burn" {
        ArmorRule::None
      } else {
        rule.armor
      },
      ..rule
    }))
  };

  assert_eq!(list(unread_burn(ArmorRule::Flat), &["burn"]), 0);
  assert_eq!(list(unread_burn(ArmorRule::None), &["burn"]), 2);
  assert_eq!(
    list(unread_burn(ArmorRule::Flat), &["burn", FROST]),
    2,
    "frost reads its own values, so nothing reads those of burn"
  );
}
