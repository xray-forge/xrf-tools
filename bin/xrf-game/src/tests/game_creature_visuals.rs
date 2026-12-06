//! Looks of creatures: a created creature is drawn in the visual its record wears, the one its body is read from, a
//! spawned trader dressed by its character keeps its packet's look in its record's visual, creatures stand movable,
//! and an object visual never passes to a later object in the same slot.

use std::sync::Arc;

use xrf_game_objects::{
  ObjectCharacter, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader, ObjectVisual,
};
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::{AlifeClass, ClsId};
use xrf_world::WorldObjectMobility;

use crate::visual::game_creature_visuals::GameCreatureVisuals;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// The visual a dog's section names.
const DOG: &str = "monsters\\dog\\dog_red.ogf";

/// The visual a stalker's specific character names.
const NOVICE: &str = "actors\\stalker_neutral\\stalker_neutral_1";

/// Makes `id` a trader picked as `character`, dressed in the visual it names.
fn assign(objects: &mut ObjectRegistry, id: ObjectId, (character, visual): (&str, Option<&str>)) {
  objects.set_trader(
    id,
    ObjectTrader {
      profile: String::from("novice"),
      character: None,
      rank: None,
      reputation: None,
    },
  );
  objects.assign_character(
    id,
    ObjectCharacter {
      id: String::from(character),
      rank: None,
      reputation: None,
      visual: visual.and_then(ObjectVisual::of_name),
    },
  );
}

/// Lists the creature looks of `objects` without spawned looks.
fn list(objects: &ObjectRegistry) -> GameObjectVisuals {
  GameObjectVisuals::new(GameCreatureVisuals::list(
    objects,
    &GameObjectVisuals::default(),
    &GameIdlePoses::new(),
  ))
}

/// Creates a record of `section` and `class` with `spawn_id`.
fn record(section: &str, class: ClsId, spawn_id: u16) -> ObjectRecord {
  ObjectRecord {
    section: String::from(section),
    name: String::from(section),
    class,
    position: Vec3::ZERO,
    direction: Vec3::ZERO,
    game_vertex: None,
    level_vertex: None,
    story_id: None,
    spawn_id,
    switching: ObjectSwitching::ByDistance,
  }
}

/// Creates a created creature of `section` and `class` in `objects`.
fn create(objects: &mut ObjectRegistry, (section, class): (&str, ClsId)) -> ObjectId {
  objects
    .create(record(section, class, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a creature")
}

#[test]
fn stands_a_created_creature_in_the_visual_its_record_wears() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, ("dog_weak", ClsId::SmDogS));
  let stalker: ObjectId = create(&mut objects, ("stalker_novice", ClsId::AiStlS));
  let unpicked: ObjectId = create(&mut objects, ("stalker_novice", ClsId::AiStlS));
  // A monster the spawn placed is the packet path's, not this one's.
  let placed: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, 7), None)
    .expect("a placed dog");

  for monster in [dog, placed] {
    objects.set_visual(monster, ObjectVisual::of_name(DOG).expect("a visual"));
  }

  assign(&mut objects, stalker, ("novice_1", Some(NOVICE)));

  let object_visuals: GameObjectVisuals = list(&objects);
  let object_visual: &GameObjectVisual = object_visuals.get(dog).expect("the dog's object visual");

  assert_eq!(&*object_visual.visual, "monsters\\dog\\dog_red");
  assert_eq!(object_visual.group, None);
  // A monster of any class rests in the stand idle every monster class plays.
  assert_eq!(object_visual.pose.as_deref(), Some(GameIdlePoses::MONSTER));
  // Its character's visual, resting as a stalker standing unarmed.
  assert_eq!(
    object_visuals.get(stalker).map(|object_visual| &*object_visual.visual),
    Some(NOVICE)
  );
  assert_eq!(
    object_visuals
      .get(stalker)
      .and_then(|object_visual| object_visual.pose.as_deref()),
    Some(GameIdlePoses::STALKER)
  );
  assert!(object_visuals.get(unpicked).is_none());
  assert!(object_visuals.get(placed).is_none());
}

#[test]
fn gives_a_spawned_trader_its_characters_visual_in_its_packets_look() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let placed: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, 3), None)
    .expect("a placed stalker");
  let undressed: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, 4), None)
    .expect("a placed stalker");
  let group: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Props,
    is_released: false,
    is_detector_hidden: false,
  };
  let packet = |id: ObjectId| GameObjectVisual {
    id,
    visual: Arc::from("actors\\stalker_hero\\stalker_hero_1"),
    pose: Some(Arc::from(GameIdlePoses::STALKER)),
    group: Some(group),
    mobility: WorldObjectMobility::Movable,
    is_walked: false,
  };

  objects.set_visual(
    undressed,
    ObjectVisual::of_name("actors\\stalker_hero\\stalker_hero_1").expect("a visual"),
  );
  assign(&mut objects, placed, ("novice_1", Some(NOVICE)));

  let spawned: GameObjectVisuals = GameObjectVisuals::new([packet(placed), packet(undressed)]);
  let creature: Vec<GameObjectVisual> = GameCreatureVisuals::list(&objects, &spawned, &GameIdlePoses::new());

  // Only the dressed one is listed again; the other keeps its packet's look as it is.
  assert_eq!(
    creature
      .iter()
      .map(|object_visual| object_visual.id)
      .collect::<Vec<ObjectId>>(),
    vec![placed]
  );

  let object_visuals: GameObjectVisuals = spawned.extended(creature);
  let object_visual: &GameObjectVisual = object_visuals.get(placed).expect("its object visual");

  assert_eq!(&*object_visual.visual, NOVICE);
  assert_eq!(object_visual.group, Some(group));
  assert_eq!(object_visual.pose.as_deref(), Some(GameIdlePoses::STALKER));
}

#[test]
fn rests_each_kind_of_creature_in_its_classs_cycle_and_anything_else_in_its_own_idle() {
  let poses: GameIdlePoses = GameIdlePoses::new();

  assert_eq!(
    poses.get(&AlifeClass::SeStalker).as_deref(),
    Some("norm_torso_0_idle_0")
  );
  assert_eq!(
    poses.get(&AlifeClass::ClearSkySeStalker).as_deref(),
    Some("norm_torso_0_idle_0")
  );
  assert_eq!(poses.get(&AlifeClass::SeMonster).as_deref(), Some("stand_idle_0"));
  assert_eq!(
    poses.get(&AlifeClass::ClearSkySeMonster).as_deref(),
    Some("stand_idle_0")
  );
  // A trader sits at its counter, and a prop or a lamp plays its own `idle`.
  assert_eq!(poses.get(&AlifeClass::CseAlifeTrader), None);
  assert_eq!(poses.get(&AlifeClass::CseAlifeObjectHangingLamp), None);
  // One `Arc` a cycle, so every creature of a class names its pose by the same one.
  assert!(Arc::ptr_eq(
    &poses.get(&AlifeClass::SeMonster).expect("a cycle"),
    &poses.get(&AlifeClass::ClearSkySeMonster).expect("a cycle")
  ));
}

#[test]
fn stands_every_creature_movable_and_anything_else_static() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = create(&mut objects, ("dog_weak", ClsId::SmDogS));
  let stalker: ObjectId = create(&mut objects, ("stalker_novice", ClsId::AiStlS));
  let prop: ObjectId = objects
    .create(record("crate", ClsId::OPhysS, 4), None)
    .expect("a crate");

  for creature in [dog, stalker] {
    assert!(objects.set_creature(creature, ObjectCreature { health: 1.0 }));
  }

  objects.set_visual(dog, ObjectVisual::of_name(DOG).expect("a visual"));
  assign(&mut objects, stalker, ("novice_1", Some(NOVICE)));

  let object_visuals: GameObjectVisuals = list(&objects);

  for creature in [dog, stalker] {
    assert_eq!(
      object_visuals.get(creature).map(|object_visual| object_visual.mobility),
      Some(WorldObjectMobility::Movable)
    );
  }

  // A spawned object's visual stands as the registry says it is: a creature or not.
  assert_eq!(
    GameObjectVisuals::get_mobility(&objects, dog),
    WorldObjectMobility::Movable
  );
  assert_eq!(
    GameObjectVisuals::get_mobility(&objects, prop),
    WorldObjectMobility::Static
  );
}

#[test]
fn gives_no_look_to_another_object_of_the_same_slot() {
  let visual: Arc<str> = Arc::from("monsters\\dog\\dog_red");
  let first: ObjectId = ObjectId::new(5, 0).expect("an id");
  let next: ObjectId = ObjectId::new(5, 1).expect("an id");
  let object_visual = |id: ObjectId| GameObjectVisual {
    id,
    visual: Arc::clone(&visual),
    pose: None,
    group: None,
    mobility: WorldObjectMobility::Movable,
    is_walked: false,
  };

  // A released spawned object's object visual: a created object taking its slot a generation on finds nothing.
  let released: GameObjectVisuals = GameObjectVisuals::new([object_visual(first)]);

  assert!(released.get(next).is_none());

  // The created object's own object visual: the released one's id finds nothing.
  let created: GameObjectVisuals = GameObjectVisuals::new([object_visual(next)]);

  assert!(created.get(next).is_some());
  assert!(created.get(first).is_none());
}
