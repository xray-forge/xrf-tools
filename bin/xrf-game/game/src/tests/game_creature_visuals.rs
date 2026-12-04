//! Looks of created creatures: monsters use their section visual, stalkers their specific character visual, spawned
//! traders keep their packet's object visual with the character visual, creatures stand movable, and an object visual
//! never passes to a later object in the same slot.

use std::sync::Arc;

use xrf_character::{CharacterFileKind, CharacterFinding, Characters};
use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::{
  ObjectCharacter, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader,
};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::{AlifeClass, ClsId};
use xrf_world::WorldObjectMobility;

use crate::visual::game_creature_visuals::GameCreatureVisuals;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Sections of the creatures below.
const SECTIONS: &str = "[dog_weak]\nvisual = monsters\\dog\\dog_red.ogf\n\n[stalker_novice]\nvisual = \
                        actors\\stalker_hero\\stalker_hero_1\ncharacter_profile = stalker_novice\n";

/// Characters the stalkers below are picked as.
const CHARACTERS: &str = r#"<xml>
  <specific_character id="novice_1">
    <class>novice</class>
    <visual>actors\stalker_neutral\stalker_neutral_1</visual>
  </specific_character>
  <specific_character id="faceless"><class>novice</class></specific_character>
</xml>"#;

fn characters() -> Characters {
  let mut characters: Characters = Characters::default();
  let findings: Vec<CharacterFinding> = characters.read_bytes(
    "character_desc.xml",
    CHARACTERS.as_bytes(),
    CharacterFileKind::Characters,
    &mut |path: &str| -> XrfResult<Vec<u8>> { Err(XrfError::new_not_found_error(path)) },
  );

  assert!(findings.is_empty(), "{findings:?}");

  characters
}

/// Makes `id` a trader picked as `character`.
fn assign(objects: &mut ObjectRegistry, id: ObjectId, character: &str) {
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
    },
  );
}

/// Lists the creature looks of `objects` without spawned looks.
fn list(objects: &ObjectRegistry, sections: &Ltx) -> GameObjectVisuals {
  GameObjectVisuals::new(GameCreatureVisuals::list(
    objects,
    sections,
    &characters(),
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

#[test]
fn stands_a_created_monster_as_its_sections_visual_and_a_stalker_as_its_characters() {
  let sections: Ltx = Ltx::read_from_str(SECTIONS).expect("sections");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a dog");
  let stalker: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a stalker");
  let faceless: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a stalker");
  let unpicked: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a stalker");
  // A monster the spawn placed is the packet path's, not this one's.
  let placed: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, 7), None)
    .expect("a placed dog");

  assign(&mut objects, stalker, "novice_1");
  assign(&mut objects, faceless, "faceless");

  let object_visuals: GameObjectVisuals = list(&objects, &sections);
  let object_visual: &GameObjectVisual = object_visuals.get(dog).expect("the dog's object visual");

  assert_eq!(&*object_visual.visual, "monsters\\dog\\dog_red");
  assert_eq!(object_visual.group, None);
  // A monster of any class rests in the stand idle every monster class plays.
  assert_eq!(object_visual.pose.as_deref(), Some(GameIdlePoses::MONSTER));
  // Its character's visual, never its section's template, resting as a stalker standing unarmed.
  assert_eq!(
    object_visuals.get(stalker).map(|object_visual| &*object_visual.visual),
    Some("actors\\stalker_neutral\\stalker_neutral_1")
  );
  assert_eq!(
    object_visuals
      .get(stalker)
      .and_then(|object_visual| object_visual.pose.as_deref()),
    Some(GameIdlePoses::STALKER)
  );
  assert!(object_visuals.get(faceless).is_none());
  assert!(object_visuals.get(unpicked).is_none());
  assert!(object_visuals.get(placed).is_none());
}

#[test]
fn gives_a_spawned_trader_its_characters_visual_in_its_packets_look() {
  let sections: Ltx = Ltx::read_from_str(SECTIONS).expect("sections");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let placed: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, 3), None)
    .expect("a placed stalker");
  let group: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Props,
    is_released: false,
    is_detector_hidden: false,
  };

  assign(&mut objects, placed, "novice_1");

  let spawned: GameObjectVisuals = GameObjectVisuals::new([GameObjectVisual {
    id: placed,
    visual: Arc::from("actors\\stalker_hero\\stalker_hero_1"),
    pose: Some(Arc::from(GameIdlePoses::STALKER)),
    group: Some(group),
    offset: Vec3::ZERO,
    mobility: WorldObjectMobility::Movable,
    is_walked: false,
  }]);
  let creature: Vec<GameObjectVisual> =
    GameCreatureVisuals::list(&objects, &sections, &characters(), &spawned, &GameIdlePoses::new());
  let object_visuals: GameObjectVisuals = spawned.extended(creature);
  let object_visual: &GameObjectVisual = object_visuals.get(placed).expect("its object visual");

  assert_eq!(&*object_visual.visual, "actors\\stalker_neutral\\stalker_neutral_1");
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

/// Creates a registry with a squad of `count` created dogs and a lone created dog; returns the members and the lone
/// dog.
fn squad_of(count: usize) -> SquadFixture {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let squad: ObjectId = objects
    // A squad's own class gives it no object visual; a stalker's does neither.
    .create(record("squad", ClsId::AiStlS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a squad");
  let members: Vec<ObjectId> = (0..count)
    .map(|_| {
      let member: ObjectId = objects
        .create(record("dog_weak", ClsId::SmDogS, ObjectRecord::NO_SPAWN_ID), None)
        .expect("a member");

      assert!(objects.join_group(squad, member));

      member
    })
    .collect();
  let lone: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a lone dog");

  SquadFixture { objects, members, lone }
}

/// Registry with squad members and a lone creature.
struct SquadFixture {
  objects: ObjectRegistry,
  members: Vec<ObjectId>,
  lone: ObjectId,
}

/// Returns the offsets the looks of `objects` draw `ids` at.
fn list_offsets(objects: &ObjectRegistry, ids: &[ObjectId]) -> Vec<Vec3> {
  let sections: Ltx = Ltx::read_from_str(SECTIONS).expect("sections");
  let object_visuals: GameObjectVisuals = list(objects, &sections);

  ids
    .iter()
    .map(|id| object_visuals.get(*id).expect("an object visual").offset)
    .collect()
}

#[test]
fn spreads_a_squads_members_round_its_point_the_same_every_build() {
  let fixture: SquadFixture = squad_of(8);
  let offsets: Vec<Vec3> = list_offsets(&fixture.objects, &fixture.members);

  for (index, offset) in offsets.iter().enumerate() {
    assert_eq!(offset.y, 0.0, "kept at the point's height");

    for other in &offsets[index + 1..] {
      assert!(
        offset.distance(*other) >= GameCreatureVisuals::RING_SPACING - 1e-3,
        "members {offset} and {other} stand too close"
      );
    }
  }

  assert_eq!(list_offsets(&fixture.objects, &fixture.members), offsets);
  // An object of no squad stands at its own place.
  assert_eq!(list_offsets(&fixture.objects, &[fixture.lone]), [Vec3::ZERO]);
}

#[test]
fn keeps_a_squad_of_one_at_its_point() {
  let fixture: SquadFixture = squad_of(1);

  assert_eq!(list_offsets(&fixture.objects, &fixture.members), [Vec3::ZERO]);
}

#[test]
fn stands_every_creature_movable_and_anything_else_static() {
  let sections: Ltx = Ltx::read_from_str(SECTIONS).expect("sections");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a dog");
  let stalker: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a stalker");
  let prop: ObjectId = objects
    .create(record("crate", ClsId::OPhysS, 4), None)
    .expect("a crate");

  for creature in [dog, stalker] {
    assert!(objects.set_creature(creature, ObjectCreature { health: 1.0 }));
  }

  assign(&mut objects, stalker, "novice_1");

  let object_visuals: GameObjectVisuals = list(&objects, &sections);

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
    offset: Vec3::ZERO,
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
