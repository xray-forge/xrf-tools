//! The looks of the creatures the game creates: a monster stands as its section's visual, a stalker as its specific
//! character's, a spawned trader keeps its packet's look with its character's visual, and a look is never taken by a
//! later object of the same slot.

use std::sync::Arc;

use xrf_character::{CharacterFileKind, CharacterFinding, Characters};
use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::{ObjectCharacter, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::{AlifeClass, ClsId};

use crate::look::game_creature_looks::GameCreatureLooks;
use crate::look::game_object_look::GameObjectLook;
use crate::look::game_object_looks::GameObjectLooks;
use crate::look::game_rest_poses::GameRestPoses;

/// The sections the creatures below are built from.
const SECTIONS: &str = "[dog_weak]\nvisual = monsters\\dog\\dog_red.ogf\n\n[stalker_novice]\nvisual = \
                        actors\\stalker_hero\\stalker_hero_1\ncharacter_profile = stalker_novice\n";

/// The characters the stalkers below are picked as.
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

/// The creatures' looks of `objects`, with no spawned looks beside them.
fn list(objects: &ObjectRegistry, sections: &Ltx) -> GameObjectLooks {
  GameObjectLooks::new(GameCreatureLooks::list(
    objects,
    sections,
    &characters(),
    &GameObjectLooks::default(),
    &GameRestPoses::new(),
  ))
}

/// A record of `section` and `class` carrying `spawn_id`.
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

  let looks: GameObjectLooks = list(&objects, &sections);
  let look: &GameObjectLook = looks.get(dog).expect("the dog's look");

  assert_eq!(&*look.visual, "monsters\\dog\\dog_red");
  assert_eq!(look.group, None);
  // A monster of any class rests in the stand idle every monster class plays.
  assert_eq!(look.pose.as_deref(), Some(GameRestPoses::MONSTER));
  // Its character's visual, never its section's template, resting as a stalker standing unarmed.
  assert_eq!(
    looks.get(stalker).map(|look| &*look.visual),
    Some("actors\\stalker_neutral\\stalker_neutral_1")
  );
  assert_eq!(
    looks.get(stalker).and_then(|look| look.pose.as_deref()),
    Some(GameRestPoses::STALKER)
  );
  assert!(looks.get(faceless).is_none());
  assert!(looks.get(unpicked).is_none());
  assert!(looks.get(placed).is_none());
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

  let spawned: GameObjectLooks = GameObjectLooks::new([GameObjectLook {
    id: placed,
    visual: Arc::from("actors\\stalker_hero\\stalker_hero_1"),
    pose: Some(Arc::from(GameRestPoses::STALKER)),
    group: Some(group),
    offset: Vec3::ZERO,
  }]);
  let creature: Vec<GameObjectLook> =
    GameCreatureLooks::list(&objects, &sections, &characters(), &spawned, &GameRestPoses::new());
  let looks: GameObjectLooks = spawned.extended(creature);
  let look: &GameObjectLook = looks.get(placed).expect("its look");

  assert_eq!(&*look.visual, "actors\\stalker_neutral\\stalker_neutral_1");
  assert_eq!(look.group, Some(group));
  assert_eq!(look.pose.as_deref(), Some(GameRestPoses::STALKER));
}

#[test]
fn rests_each_kind_of_creature_in_its_classs_cycle_and_anything_else_in_its_own_idle() {
  let poses: GameRestPoses = GameRestPoses::new();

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

/// A registry holding a squad of `count` created dogs, and a lone created dog in no squad; answers the members and the
/// lone dog.
fn squad_of(count: usize) -> SquadFixture {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let squad: ObjectId = objects
    // A squad's own class gives it no look; a stalker's does neither.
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

/// A registry with a squad's members and a lone creature.
struct SquadFixture {
  objects: ObjectRegistry,
  members: Vec<ObjectId>,
  lone: ObjectId,
}

/// The offsets `objects`' looks draw `ids` at.
fn list_offsets(objects: &ObjectRegistry, ids: &[ObjectId]) -> Vec<Vec3> {
  let sections: Ltx = Ltx::read_from_str(SECTIONS).expect("sections");
  let looks: GameObjectLooks = list(objects, &sections);

  ids.iter().map(|id| looks.get(*id).expect("a look").offset).collect()
}

#[test]
fn spreads_a_squads_members_round_its_point_the_same_every_build() {
  let fixture: SquadFixture = squad_of(8);
  let offsets: Vec<Vec3> = list_offsets(&fixture.objects, &fixture.members);

  for (index, offset) in offsets.iter().enumerate() {
    assert_eq!(offset.y, 0.0, "kept at the point's height");

    for other in &offsets[index + 1..] {
      assert!(
        offset.distance(*other) >= GameCreatureLooks::RING_SPACING - 1e-3,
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
fn gives_no_look_to_another_object_of_the_same_slot() {
  let visual: Arc<str> = Arc::from("monsters\\dog\\dog_red");
  let first: ObjectId = ObjectId::new(5, 0).expect("an id");
  let next: ObjectId = ObjectId::new(5, 1).expect("an id");
  let look = |id: ObjectId| GameObjectLook {
    id,
    visual: Arc::clone(&visual),
    pose: None,
    group: None,
    offset: Vec3::ZERO,
  };

  // A released spawned object's look: a created object taking its slot a generation on finds nothing.
  let released: GameObjectLooks = GameObjectLooks::new([look(first)]);

  assert!(released.get(next).is_none());

  // The created object's own look: the released one's id finds nothing.
  let created: GameObjectLooks = GameObjectLooks::new([look(next)]);

  assert!(created.get(next).is_some());
  assert!(created.get(first).is_none());
}
