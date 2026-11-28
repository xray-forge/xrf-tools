//! The looks of the creatures the game creates: a monster stands as its section's visual, a stalker and a spawned
//! object get none from this path, and a look is never taken by a later object of the same slot.

use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::look::game_creature_looks::GameCreatureLooks;
use crate::look::game_object_look::GameObjectLook;
use crate::look::game_object_looks::GameObjectLooks;

/// The sections the creatures below are built from.
const SECTIONS: &str = "[dog_weak]\nvisual = monsters\\dog\\dog_red.ogf\n\n[stalker_novice]\nvisual = \
                        actors\\stalker_hero\\stalker_hero_1\ncharacter_profile = stalker_novice\n";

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
fn stands_a_created_monster_as_its_sections_visual_and_a_stalker_as_nothing() {
  let sections: Ltx = Ltx::read_from_str(SECTIONS).expect("sections");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let dog: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a dog");
  let stalker: ObjectId = objects
    .create(record("stalker_novice", ClsId::AiStlS, ObjectRecord::NO_SPAWN_ID), None)
    .expect("a stalker");
  // A monster the spawn placed is the packet path's, not this one's.
  let placed: ObjectId = objects
    .create(record("dog_weak", ClsId::SmDogS, 7), None)
    .expect("a placed dog");
  let looks: GameObjectLooks = GameObjectLooks::new(GameCreatureLooks::list(&objects, &sections));

  let look: &GameObjectLook = looks.get(dog).expect("the dog's look");

  assert_eq!(&*look.visual, "monsters\\dog\\dog_red");
  assert_eq!(look.group, None);
  assert!(looks.get(stalker).is_none());
  assert!(looks.get(placed).is_none());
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
  let looks: GameObjectLooks = GameObjectLooks::new(GameCreatureLooks::list(objects, &sections));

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
