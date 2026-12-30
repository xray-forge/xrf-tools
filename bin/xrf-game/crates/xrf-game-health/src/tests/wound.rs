use xrf_game_attributes::AttributeId;
use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;

use crate::hit::creature_damage::CreatureDamage;
use crate::hit::creature_death::CreatureDeath;
use crate::tests::fixtures::find_damage_type;
use crate::tests::scene::{Scene, bullet};
use crate::wound::creature_wound::CreatureWound;
use crate::wound::creature_wounds::CreatureWounds;

fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-5, "{actual} is not {expected}");
}

/// The body's scale turns a power of 0.4 into 0.3 health lost, and its wound scale of 0.5 gives a wound of 0.2 before
/// the draw.
fn wounded() -> (Scene, ObjectId, CreatureDamage) {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);

  scene.set_hit_power(0.4);

  let damage: CreatureDamage = scene.step(&[bullet(stalker, Some("bip01_spine"), 1.0, 0.0)]).remove(0);

  (scene, stalker, damage)
}

#[test]
fn opens_a_wound_on_the_struck_bone_by_its_wound_scale_and_a_draw() {
  let (scene, stalker, damage) = wounded();
  let wounds: &CreatureWounds = scene.get_wounds(stalker).expect("a wound");
  let wound: &CreatureWound = &wounds.get_wounds()[0];

  assert_near(damage.harm.lost, 0.3);
  assert!(
    (0.1..=0.3).contains(&damage.wound),
    "{} is not drawn from 0.2",
    damage.wound
  );
  assert_eq!(wound.bone.as_deref(), Some("bip01_spine"));
  assert_near(wound.get_size_of(find_damage_type("bullet")), damage.wound);
  assert_near(wound.get_size(), damage.wound);
}

#[test]
fn a_creature_that_bleeds_out_names_the_last_one_that_hit_it() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let shooters: [ObjectId; 2] = [scene.add_stalker(50), scene.add_stalker(50)];
  let rifle: ObjectId = scene
    .wear(shooters[1], Some("vest_outfit"), None)
    .outfit
    .expect("an item");

  scene.set_hit_power(0.4);

  for shooter in shooters {
    scene.step(&[Hit {
      owner: shooter,
      weapon: Some(rifle),
      ..bullet(stalker, Some("bip01_spine"), 1.0, 0.0)
    }]);
  }

  assert!(scene.get_health(stalker) > 0.0, "neither hit kills");

  scene.set_health(stalker, 0.001);
  scene.set_time_factor(10.0);
  scene.wait(3);

  assert_eq!(
    scene.deaths,
    [CreatureDeath {
      creature: stalker,
      killer: Some(shooters[1]),
      weapon: Some(rifle),
    }]
  );
  assert!(scene.stores.last_hits.is_empty(), "a told death keeps nothing");
}

#[test]
fn a_creature_offline_since_its_last_hit_names_nobody() {
  let (mut scene, stalker, _) = wounded();

  assert!(scene.get_damage_model(stalker).last_hit.is_some());

  scene.objects.take_offline(stalker);
  scene.forget();

  assert_eq!(scene.get_damage_model(stalker).last_hit, None);
}

#[test]
fn draws_the_same_wounds_from_the_same_seed() {
  assert_eq!(wounded().2, wounded().2);
}

#[test]
fn widens_the_wound_on_a_bone_struck_again() {
  let (mut scene, stalker, _) = wounded();

  scene.step(&[bullet(stalker, Some("bip01_spine"), 1.0, 0.0)]);
  scene.step(&[bullet(stalker, Some("bip01_head"), 1.0, 0.0)]);

  let wounds: &CreatureWounds = scene.get_wounds(stalker).expect("wounds");
  let bones: Vec<Option<&str>> = wounds.get_wounds().iter().map(|wound| wound.bone.as_deref()).collect();

  assert_eq!(bones, [Some("bip01_spine"), Some("bip01_head")]);
}

#[test]
fn bleeds_by_its_wounds_over_game_time_and_closes_them() {
  let (mut scene, stalker, _) = wounded();

  scene.set_time_factor(10.0);

  let size: f32 = scene.get_wounds(stalker).expect("a wound").get_wounds()[0].get_size();
  let health: f32 = scene.get_health(stalker);

  scene.wait(1);

  // The step is 0.1 of a game second. The bleeding is twice the size by 0.1, less 0.001 regained, each a game second.
  assert_near(health - scene.get_health(stalker), (size * 2.0 * 0.1 - 0.001) * 0.1);
  assert_near(
    scene.get_wounds(stalker).expect("a wound").get_wounds()[0].get_size(),
    size - 0.1 * 0.1,
  );

  // The wound closes by 0.01 a tick, and at once below 0.05.
  scene.wait(((size - 0.05) / 0.01).ceil() as u64 + 1);

  assert!(scene.get_wounds(stalker).is_none(), "every wound closed");
}

#[test]
fn opens_no_wound_by_a_strike_or_on_the_dead() {
  let mut scene: Scene = Scene::new();
  let stalker: ObjectId = scene.add_stalker(50);
  let dead: ObjectId = scene.add_stalker(50);

  scene.set_health(dead, 0.0);

  let damages: Vec<CreatureDamage> = scene.step(&[
    Hit {
      damage_type: find_damage_type("impact"),
      ..bullet(stalker, Some("bip01_spine"), 1.0, 0.0)
    },
    bullet(dead, Some("bip01_spine"), 1.0, 0.0),
  ]);

  assert_eq!((damages[0].wound, damages[1].wound), (0.0, 0.0));
  assert!(scene.get_wounds(stalker).is_none() && scene.get_wounds(dead).is_none());
}

#[test]
fn regains_health_unwounded_and_leaves_the_whole_and_the_dead_alone() {
  let mut scene: Scene = Scene::new();
  let hurt: ObjectId = scene.add_stalker(50);
  let whole: ObjectId = scene.add_stalker(50);
  let dead: ObjectId = scene.add_stalker(50);
  let boar: ObjectId = scene.add("boar");

  scene.set_health(hurt, 0.5);
  scene.set_health(dead, 0.0);
  scene.set_health(boar, 0.5);
  scene.set_time_factor(10.0);
  scene.wait(10);

  assert_near(scene.get_health(hurt), 0.5 + 0.001);
  assert_near(scene.get_health(whole), 1.0);
  assert_near(scene.get_health(dead), 0.0);
  assert_near(scene.get_health(boar), 0.5);
}

#[test]
fn closes_a_wound_type_by_type() {
  let mut wound: CreatureWound = CreatureWound::new(None);
  let [bullet, explosion, cut] = ["bullet", "explosion", "cut"].map(find_damage_type);

  wound.open(bullet, 0.5);
  wound.open(explosion, 0.2);
  wound.open(cut, 20.0);

  assert_near(wound.get_size_of(cut), CreatureWound::MAX_SIZE);

  wound.close(0.15, 0.1);

  assert_near(wound.get_size_of(bullet), 0.35);
  assert_near(wound.get_size_of(explosion), 0.0);
  assert!(!wound.is_closed());
}

// The boar's hide of 0.3 stops a bullet that pierces 0.2, which keeps its hit fraction of 0.2 but opens no wound. A
// bullet that pierces 0.6 goes through and opens one.
#[test]
fn a_bullet_the_hide_stops_opens_no_wound() {
  let mut scene: Scene = Scene::new();
  let boar: ObjectId = scene.add("boar");
  let stopped: CreatureDamage = scene.step(&[bullet(boar, None, 1.0, 0.2)]).remove(0);

  assert!(stopped.harm.lost > 0.0);
  assert_near(stopped.wound, 0.0);
  assert!(scene.get_wounds(boar).is_none());

  let pierced: CreatureDamage = scene.step(&[bullet(boar, None, 1.0, 0.6)]).remove(0);

  assert!(pierced.wound > 0.0);
  assert!(scene.get_wounds(boar).is_some());
}

#[test]
fn an_instant_change_closes_each_wound_by_its_size_and_gives_health() {
  let (mut scene, stalker, damage) = wounded();
  let health: f32 = scene.get_health(stalker);

  // The change is smaller than the wound, so the wound only narrows. Game time stands still, so nothing bleeds.
  scene.change(stalker, AttributeId::HEALTH, 0.2);
  scene.change(stalker, AttributeId::WOUNDS, damage.wound / 2.0);
  scene.step(&[]);

  assert_near(scene.get_health(stalker), health + 0.2);
  assert_near(
    scene.get_wounds(stalker).expect("a wound").get_wounds()[0].get_size(),
    damage.wound / 2.0,
  );

  // The whole share of a bandage closes the wound, and the creature's row is removed.
  scene.change(stalker, AttributeId::WOUNDS, 1.0);
  scene.step(&[]);

  assert!(scene.get_wounds(stalker).is_none());
}

#[test]
fn an_instant_change_does_nothing_for_the_dead() {
  let (mut scene, stalker, _) = wounded();

  scene.set_health(stalker, 0.0);
  scene.change(stalker, AttributeId::HEALTH, 0.5);
  scene.change(stalker, AttributeId::WOUNDS, 1.0);
  scene.step(&[]);

  assert_near(scene.get_health(stalker), 0.0);
  assert!(scene.get_wounds(stalker).is_some(), "a body's wounds stay");
}
