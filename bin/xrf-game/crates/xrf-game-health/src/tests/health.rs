use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateHasher;

use crate::hit::creature_damage::CreatureDamage;
use crate::hit::hit_target_state::HitTargetState;
use crate::system::health::Health;
use crate::tests::fixtures::find_damage_type;
use crate::tests::scene::{Scene, bullet};
use crate::wound::creature_wounds::CreatureWounds;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

#[test]
fn weighs_a_stalker_hit_by_rank_immunity_and_bone() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let damages: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_spine"), 1.0, 0.5)]);

  // Rank 50 takes hits whole, the immunity takes half, and the body counts 0.75.
  assert_eq!(damages.len(), 1);
  assert_near(damages[0].harm.lost, 0.375);
  assert_near(damages[0].health, 0.625);
  assert_near(scene.get_health(stalker), 0.625);
}

#[test]
fn tells_each_creature_a_tick_takes_from_alive_to_dead_once() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let shooter: ObjectId = scene.add_stalker(50);
  let mut hit: Hit = bullet(stalker, None, 4.0, 0.5);

  hit.owner = shooter;
  scene.step(std::slice::from_ref(&hit));
  scene.step(std::slice::from_ref(&hit));

  assert!(scene.stores.last_hits.is_empty(), "a hit on the dead is not kept");
  assert_eq!(scene.deaths.len(), 1, "a dead creature dies once");
  assert_eq!(
    (scene.deaths[0].creature, scene.deaths[0].killer),
    (stalker, Some(shooter))
  );
}

#[test]
fn tells_once_the_death_of_a_creature_set_to_no_health_and_none_for_one_set_back() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let revived: ObjectId = scene.add_stalker(50);
  let shooter: ObjectId = scene.add_stalker(50);
  let mut hit: Hit = bullet(stalker, None, 0.1, 0.5);

  hit.owner = shooter;

  for id in [stalker, revived] {
    scene.set_health(id, 0.0);
    scene.stores.killed.insert(id, 0, 0);
  }

  scene.set_health(revived, 0.5);
  scene.step(std::slice::from_ref(&hit));
  scene.step(std::slice::from_ref(&hit));

  assert_eq!(
    scene.deaths.len(),
    1,
    "the death is told once, the revived creature's not at all"
  );
  assert_eq!(
    (scene.deaths[0].creature, scene.deaths[0].killer),
    (stalker, Some(shooter))
  );
  assert!(scene.stores.killed.is_empty());
}

#[test]
fn weighs_a_novice_more_and_a_head_four_times() {
  let mut scene: Scene = Scene::new();
  let novice: ObjectId = scene.add_stalker(0);
  let damages: Vec<CreatureDamage> = scene.step(&[bullet(novice, Some("bip01_head"), 0.2, 0.5)]);

  assert_near(damages[0].harm.lost, 0.2 * 1.2 * 0.5 * 4.0);
}

#[test]
fn stops_weak_rounds_at_a_monster_hide() {
  let mut scene: Scene = Scene::new();
  let weak: ObjectId = scene.add("boar");
  let strong: ObjectId = scene.add("boar");
  let damages: Vec<CreatureDamage> = scene.step(&[bullet(weak, None, 1.0, 0.2), bullet(strong, None, 1.0, 0.6)]);

  // The hide's fraction or the share past its armour applies first, then the immunity and the condition's half.
  assert_near(damages[0].harm.lost, 0.2 * 0.5 * 0.5);
  assert_near(damages[1].harm.lost, 0.5 * 0.5 * 0.5);
}

#[test]
fn sums_a_tick_of_hits_before_applying_them() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let hit: Hit = bullet(stalker, None, 1.0, 0.5);
  let damages: Vec<CreatureDamage> = scene.step(&[hit.clone(), hit]);

  assert_near(damages[0].health, 0.25);
  assert_near(damages[1].health, 0.25);
}

#[test]
fn leaves_a_killed_creature_at_its_last_chance_and_takes_nothing_more_from_the_dead() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let killing: Hit = bullet(stalker, Some("bip01_head"), 10.0, 0.5);

  // With a threshold of 0, a killing hit leaves the last-chance health of 0 and no time without harm.
  scene.step(std::slice::from_ref(&killing));
  assert_near(scene.get_health(stalker), 0.0);

  // The hit on the body is still reported with its full effect, but the health stays where it was.
  let wounds: Option<CreatureWounds> = scene.get_wounds(stalker).cloned();
  let damages: Vec<CreatureDamage> = scene.step(std::slice::from_ref(&killing));

  assert_eq!(damages.len(), 1);
  assert!(damages[0].harm.lost > 0.0);
  assert_eq!(damages[0].target_state, HitTargetState::Dead);
  assert_near(damages[0].health, 0.0);
  assert_near(scene.get_health(stalker), 0.0);
  assert_eq!(scene.get_wounds(stalker).cloned(), wounds, "the dead open no wound");
}

#[test]
fn spares_a_creature_its_last_chance() {
  let mut scene: Scene = Scene::new();
  let boar: ObjectId = scene.add("boar");
  let killing: Hit = bullet(boar, None, 100.0, 1.0);

  let kept: Vec<CreatureDamage> = scene.step(std::slice::from_ref(&killing));

  assert_eq!(kept[0].target_state, HitTargetState::Spared, "by the hit itself");
  assert_near(scene.get_health(boar), 0.1);

  // The creature is spared for a second of 10 ms ticks, counting the tick it was spared in.
  scene.wait(99);
  assert_eq!(
    scene.step(std::slice::from_ref(&killing))[0].target_state,
    HitTargetState::Spared
  );
  assert_near(scene.get_health(boar), 0.1);

  assert_eq!(
    scene.step(std::slice::from_ref(&killing))[0].target_state,
    HitTargetState::Alive,
    "it dies of this one"
  );
  assert_near(scene.get_health(boar), Health::MIN_HEALTH);
}

#[test]
fn digests_a_spared_creature() {
  let mut scene: Scene = Scene::new();
  let boar: ObjectId = scene.add("boar");
  let unspared: u64 = StateHasher::hash_of(&scene.stores);

  scene.step(&[bullet(boar, None, 100.0, 1.0)]);

  assert_ne!(
    StateHasher::hash_of(&scene.stores),
    unspared,
    "the span it is spared moves the digest"
  );
}

#[test]
fn hands_the_hook_the_weakened_power() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_hit_power(0.1);

  let damages: Vec<CreatureDamage> = scene.step(&[bullet(stalker, Some("bip01_head"), 1.0, 0.5)]);

  assert_near(damages[0].harm.lost, 0.4);
}

#[test]
fn takes_no_health_for_radiation_or_from_objects_without_a_creature_section() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let unknown: ObjectId = scene.add("box");
  let radiation: Hit = Hit {
    damage_type: find_damage_type("radiation"),
    ..bullet(stalker, None, 1.0, 0.0)
  };
  let damages: Vec<CreatureDamage> = scene.step(&[radiation, bullet(unknown, None, 1.0, 0.0)]);

  assert_eq!(damages.len(), 1, "only the creature tells its hit");
  assert_near(damages[0].harm.lost, 0.0);
  assert_near(scene.get_health(stalker), 1.0);
}

#[test]
fn limps_below_one_health_until_above_another() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");
  let stalker: ObjectId = scene.add_stalker(0);

  for (health, is_limping) in [(0.15, false), (0.09, true), (0.15, true), (0.21, false), (0.15, false)] {
    scene.set_health(actor, health);
    scene.set_health(stalker, health);
    scene.limp(1.0);

    assert_eq!(scene.stores.limping.contains(actor), is_limping, "at {health}");
    assert!(!scene.stores.limping.contains(stalker), "at {health}");
  }
}

#[test]
fn limps_from_either_condition_until_both_recover() {
  let mut scene: Scene = Scene::new();
  let actor: ObjectId = scene.add("actor");

  for (health, stamina, is_limping) in [
    (0.15, 1.0, false),
    (0.15, 0.1, true),
    (0.15, 1.0, true),
    (0.25, 0.2, true),
    (0.25, 0.3, false),
    (0.05, 1.0, true),
    (1.0, 0.2, true),
    (1.0, 1.0, false),
  ] {
    scene.set_health(actor, health);
    scene.limp(stamina);

    assert_eq!(
      scene.stores.limping.contains(actor),
      is_limping,
      "at health {health} and stamina {stamina}"
    );
  }
}
