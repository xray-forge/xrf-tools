//! Steps of a hit: each stage that changed its power, and the power it left.

use xrf_game_contract::Hit;
use xrf_game_objects::{EntityName, ObjectId};

use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_harm::CreatureHarm;
use crate::hit::hit_item_modifier::HitItemModifier;
use crate::hit::hit_stage::HitStage;
use crate::hit::hit_step::HitStep;
use crate::tests::fixtures::{VEST_VISUAL, find_attribute, find_damage_type};
use crate::tests::scene::{Scene, bullet};
use crate::tests::scene_worn::SceneWorn;

fn list_stages(harm: &CreatureHarm) -> Vec<HitStage> {
  harm.steps.iter().map(|step| step.stage.clone()).collect()
}

#[test]
fn counts_the_hits_that_kill_and_none_for_the_dead_or_for_a_hit_without_harm() {
  let harm: CreatureHarm = {
    let mut scene: Scene = Scene::new();
    let stalker: ObjectId = scene.add_stalker(0);

    scene.step(&[bullet(stalker, None, 0.5, 0.0)]).remove(0).harm
  };

  for (health, lost, hits) in [
    (1.0, 0.25, Some(4)),
    (1.0, 0.3, Some(4)),
    // Five hits leave 3e-8 of the health.
    (1.0, 0.2, Some(6)),
    (1.0, 0.0001, Some(10_000)),
    (0.5, 2.0, Some(1)),
    (1.0, 0.0, None),
    (0.0, 0.5, None),
  ] {
    let harm: CreatureHarm = CreatureHarm { lost, ..harm.clone() };

    assert_eq!(harm.count_hits(health), hits, "{lost} of {health}");
  }
}

#[test]
fn lists_each_stage_that_changed_the_power_in_order_and_ends_at_the_power_left() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(0);
  let worn: SceneWorn = scene.wear(stalker, Some("vest_outfit"), Some("bare_helmet"));

  scene.set_visual(stalker, VEST_VISUAL);
  scene.wear_modifier(stalker, find_attribute("protection_bullet"), 0.01);
  scene.raise_hit_power(0.5);

  let harm: CreatureHarm = scene
    .step(&[bullet(stalker, Some("bip01_spine"), 1.0, 0.0)])
    .remove(0)
    .harm;
  let stages: Vec<HitStage> = list_stages(&harm);

  // The helmet has no plate over the spine, and nothing sets the damage taken, so neither is a step.
  assert!(
    matches!(
      stages.as_slice(),
      [
        HitStage::Rank,
        HitStage::VisualArmor,
        HitStage::WornArmor { .. },
        HitStage::Protection { .. },
        HitStage::Immunity { .. },
        HitStage::Script,
      ]
    ),
    "{stages:?}"
  );
  assert_eq!(
    stages[2],
    HitStage::WornArmor {
      item: worn.outfit.expect("an outfit"),
      entity: EntityName::new("vest_outfit"),
    }
  );
  assert_eq!(harm.steps.last().map(|step| step.power), Some(harm.power_left));

  let HitStage::Protection { items } = &stages[3] else {
    panic!("a protection: {stages:?}");
  };

  assert_eq!(
    items
      .iter()
      .map(|HitItemModifier { item, modifier, .. }| (*item, modifier.magnitude))
      .collect::<Vec<(ObjectId, f32)>>(),
    [(stalker, 0.01)],
    "the source that gives it"
  );
}

#[test]
fn takes_no_step_for_a_hit_that_nothing_weakens() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");
  let damage: CreatureDamage = scene
    .step(&[Hit {
      damage_type: find_damage_type("shock"),
      ..bullet(actor, None, 0.25, 0.0)
    }])
    .remove(0);

  assert_eq!(damage.harm.steps, []);
  assert_eq!(damage.harm.power_left, 0.25);
}

#[test]
fn previews_a_hit_as_it_would_land_without_the_script_and_without_landing_it() {
  let mut scene: Scene = Scene::new();
  let boar: ObjectId = scene.add("boar");
  let hit: Hit = bullet(boar, None, 0.5, 0.0);

  scene.raise_hit_power(1.0);

  let preview: CreatureHarm = scene.preview(&hit);

  assert_eq!(
    preview.steps,
    [
      HitStep {
        stage: HitStage::Hide,
        power: 0.5 * 0.2,
      },
      HitStep {
        stage: HitStage::Immunity { items: Vec::new() },
        power: 0.5 * 0.2 * 0.5,
      },
    ]
  );
  assert_eq!(scene.get_health(boar), 1.0);

  let landed: CreatureHarm = scene.step(&[hit]).remove(0).harm;

  assert_eq!(landed.steps[..2], preview.steps);
  assert_eq!(landed.steps.len(), 3, "the script's step");
}
