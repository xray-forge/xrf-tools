//! Hits under damage types of any names: health takes its rules from the definitions, never from a name it knows.

use xrf_game_attributes::AttributeId;
use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;

use crate::damage::damage_rule::DamageRule;
use crate::damage::damage_rules::DamageRules;
use crate::hit::creature_harm::CreatureHarm;
use crate::tests::fixtures::{ARMORS, CREATURES, configs_of, damage_rules};
use crate::tests::scene::{Scene, bullet};

fn rename(name: &str) -> String {
  format!("my_{name}")
}

/// Renames the damage type of each value in `definitions`, and no other word of them.
fn rename_values(definitions: &str) -> String {
  definitions
    .lines()
    .map(|line| match line.split_once('.') {
      Some((field @ ("factors" | "protection" | "wear"), rest)) => format!("{field}.{}\n", rename(rest)),
      _ => format!("{line}\n"),
    })
    .collect()
}

/// Returns the effect of a hit of every damage type on the bones of three creatures, with the creatures modified.
fn weigh_all(mut scene: Scene) -> Vec<CreatureHarm> {
  let stalker: ObjectId = scene.add_stalker(0);
  let actor: ObjectId = scene.add("actor");
  let boar: ObjectId = scene.add("boar");

  scene.wear(stalker, Some("vest_outfit"), Some("bare_helmet"));
  scene.boost(actor, AttributeId::PROTECTION_RADIATION, 0.3);
  scene.boost(boar, AttributeId::IMMUNITY_BULLET, -0.1);

  let mut harms: Vec<CreatureHarm> = Vec::new();

  for index in 0..damage_rules().iter().count() {
    for (target, bone) in [
      (stalker, Some("bip01_spine")),
      (stalker, Some("bip01_head")),
      (actor, None),
      (boar, None),
    ] {
      let hit: Hit = bullet(target, bone, 0.8, 0.45);

      harms.push(scene.weigh(index, &hit));
    }
  }

  harms
}

#[test]
fn takes_the_same_hits_alike_with_every_damage_type_renamed() {
  let renamed: DamageRules = DamageRules::new(damage_rules().iter().map(|rule| DamageRule {
    name: rename(&rule.name),
    ..rule.clone()
  }));
  let harms: Vec<CreatureHarm> = weigh_all(Scene::new());

  assert_eq!(
    weigh_all(Scene::with_configs(configs_of(
      renamed,
      &rename_values(CREATURES),
      &rename_values(ARMORS)
    ))),
    harms
  );

  // The hits differ by their types, so a type that lost its values would show.
  let lost = |index: usize| harms[index * 4].lost;

  assert!(lost(0) != lost(5) && lost(5) != lost(6) && lost(6) != lost(9));
}
