//! Values that the game sets for one creature in place of its own.

use xrf_game_attributes::AttributeId;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::ObjectId;

use crate::definition::hit_immunity_overrides::HitImmunityOverrides;
use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_damage_model::CreatureDamageModel;
use crate::hit::health_overrides::HealthOverrides;
use crate::hit::hit_immunities_source::HitImmunitiesSource;
use crate::tests::fixtures::VEST_VISUAL;
use crate::tests::scene::{Scene, bullet};
use crate::tests::scene_worn::SceneWorn;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

#[test]
fn weighs_the_hits_of_one_creature_alone_by_its_overrides() {
  let mut scene: Scene = Scene::new();
  let player: ObjectId = scene.add_stalker(50);
  let other: ObjectId = scene.add_stalker(50);

  scene.overrides = Some(HealthOverrides {
    damage_taken: 0.5,
    immunities: HitImmunityOverrides {
      fire_wound: Some(0.8),
      ..HitImmunityOverrides::default()
    },
    ..HealthOverrides::new(player)
  });

  let damages: Vec<CreatureDamage> = scene.step(&[
    bullet(player, Some("bip01_spine"), 1.0, 0.5),
    bullet(other, Some("bip01_spine"), 1.0, 0.5),
  ]);

  // The immunity of the override, half of the damage and the body's 0.75; the other keeps its own immunity of 0.5.
  assert_near(damages[0].lost, 0.8 * 0.5 * 0.75);
  assert_near(damages[1].lost, 0.5 * 0.75);
}

#[test]
fn overrides_the_kinds_of_hit_it_names_over_the_creature_and_its_visual() {
  let mut scene: Scene = Scene::new();
  let player: ObjectId = scene.add_stalker(50);
  let burn: f32 = scene.get_damage_model(player).immunities.get(HitKind::Burn);

  scene.overrides = Some(HealthOverrides {
    immunities: HitImmunityOverrides {
      fire_wound: Some(0.8),
      ..HitImmunityOverrides::default()
    },
    ..HealthOverrides::new(player)
  });

  let model: CreatureDamageModel<'_> = scene.get_damage_model(player);

  assert_eq!(model.immunities_source, HitImmunitiesSource::Overrides);
  assert_near(model.immunities.get(HitKind::FireWound), 0.8);
  assert_near(model.immunities.get(HitKind::Burn), burn);

  scene.set_visual(player, VEST_VISUAL);
  assert_near(scene.get_damage_model(player).immunities.get(HitKind::FireWound), 0.8);

  scene.overrides = Some(HealthOverrides::new(player));
  assert_eq!(
    scene.get_damage_model(player).immunities_source,
    HitImmunitiesSource::Visual,
    "overrides of no kind of hit"
  );
}

#[test]
fn gives_a_last_chance_to_a_creature_that_has_none_and_takes_away_one_that_it_has() {
  let mut scene: Scene = Scene::new();
  let player: ObjectId = scene.add_stalker(50);
  let boar: ObjectId = scene.add("boar");
  let killing = |target: ObjectId| -> Hit { bullet(target, None, 100.0, 1.0) };

  scene.overrides = Some(HealthOverrides {
    killing_hit_threshold: Some(0.2),
    last_chance_health: Some(0.1),
    invulnerable_time: Some(0.02),
    ..HealthOverrides::new(player)
  });
  scene.step(&[killing(player)]);
  assert_near(scene.get_health(player), 0.1);

  // Spared for two ticks of 10 ms after the one of the hit, then below the threshold.
  scene.step(&[killing(player)]);
  scene.step(&[killing(player)]);
  assert_near(scene.get_health(player), 0.1);
  scene.step(&[killing(player)]);
  assert!(scene.get_health(player) <= 0.0, "{}", scene.get_health(player));

  scene.overrides = Some(HealthOverrides {
    killing_hit_threshold: Some(0.0),
    last_chance_health: Some(0.0),
    ..HealthOverrides::new(boar)
  });
  scene.step(&[killing(boar)]);
  assert!(scene.get_health(boar) <= 0.0, "{}", scene.get_health(boar));
}

#[test]
fn scales_the_wound_and_the_radiation_of_a_hit_but_not_the_wear_of_armour() {
  let take = |damage_taken: f32| -> (CreatureDamage, f32, f32) {
    let mut scene: Scene = Scene::new();
    let player: ObjectId = scene.add_stalker(50);
    let worn: SceneWorn = scene.wear(player, Some("vest_outfit"), None);

    scene.overrides = Some(HealthOverrides {
      damage_taken,
      ..HealthOverrides::new(player)
    });

    let damage: CreatureDamage = scene
      .step(&[
        bullet(player, Some("bip01_spine"), 0.5, 0.3),
        Hit {
          kind: HitKind::Radiation,
          ..bullet(player, None, 0.4, 0.0)
        },
      ])
      .remove(0);

    (
      damage,
      scene.get_attribute(player, AttributeId::RADIATION),
      scene.get_condition(worn.outfit.expect("the vest")),
    )
  };
  let (whole, whole_radiation, whole_condition) = take(1.0);
  let (half, half_radiation, half_condition) = take(0.5);

  assert!(whole.wound > 0.0 && whole_radiation > 0.0 && whole_condition < 1.0);
  assert_near(half.lost, whole.lost * 0.5);
  assert_near(half.wound, whole.wound * 0.5);
  assert_near(half_radiation, whole_radiation * 0.5);
  assert_near(half_condition, whole_condition);
}

#[test]
fn lets_modifiers_change_an_override_and_gives_the_hook_the_power_it_leaves() {
  let mut scene: Scene = Scene::new();
  let player: ObjectId = scene.add_stalker(50);

  scene.overrides = Some(HealthOverrides {
    damage_taken: 0.5,
    immunities: HitImmunityOverrides {
      fire_wound: Some(0.8),
      ..HitImmunityOverrides::default()
    },
    ..HealthOverrides::new(player)
  });
  scene.boost(player, AttributeId::IMMUNITY_FIRE_WOUND, -0.2);
  scene.raise_hit_power(0.1);

  let damages: Vec<CreatureDamage> = scene.step(&[bullet(player, Some("bip01_spine"), 1.0, 0.5)]);

  // The override less its boost, half of the damage, what the hook adds, and the body's 0.75.
  assert_near(damages[0].lost, ((0.8 - 0.2) * 0.5 + 0.1) * 0.75);
}
