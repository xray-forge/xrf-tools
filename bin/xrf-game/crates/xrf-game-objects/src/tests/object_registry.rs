use xrf_game_graph::GraphVertexId;
use xrf_game_serialization::StateKeyChanges;
use xrf_math::glam::Vec3;

use crate::id::object_id::ObjectId;
use crate::id::object_table::ObjectTable;
use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;
use crate::record::entity_name::EntityName;
use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_character::ObjectCharacter;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_item::ObjectItem;
use crate::record::object_magazine::ObjectMagazine;
use crate::record::object_place::ObjectPlace;
use crate::record::object_record::ObjectRecord;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_schedule_kind::ObjectScheduleKind;
use crate::record::object_switching::ObjectSwitching;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_weapon::ObjectWeapon;
use crate::registry::object_lifecycle::ObjectLifecycle;
use crate::registry::object_registry::ObjectRegistry;
use crate::registry::object_release::ObjectRelease;
use crate::registry::object_transfer::ObjectTransfer;
use crate::teleport::teleport_cause::TeleportCause;
use crate::tests::fixtures::{LEVEL, OTHER_LEVEL, graph, record};

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

fn registry_of(count: u32) -> ObjectRegistry {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  for index in 0..count {
    assert!(registry.insert(id(index), record(), Some(*LEVEL)));
  }

  registry
}

fn schedule(
  registry: &mut ObjectRegistry,
  index: u32,
  kind: ObjectScheduleKind,
  direct_control: bool,
  health: Option<f32>,
) {
  registry.set_schedule(
    id(index),
    ObjectSchedule {
      kind,
      direct_control,
      updated: None,
    },
  );

  if let Some(health) = health {
    registry.set_creature(id(index), ObjectCreature { health });
  }
}

/// Creates a record of the placement `name` on the first level, with `story_id`.
fn placed(name: &str, story_id: Option<&str>) -> ObjectRecord {
  ObjectRecord {
    placement: PlacementKey::new(Some("zaton"), name).ok(),
    story_id: story_id.map(StoryId::new),
    ..record()
  }
}

#[test]
fn finds_an_object_by_its_placement_key_and_apart_from_it_by_its_story_id() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  assert!(registry.insert(id(3), placed("noah", Some("noah_story")), Some(*LEVEL)));
  assert!(registry.insert(id(5), placed("sword", Some("zaton.noah")), Some(*LEVEL)));

  assert_eq!(registry.find_by_placement("zaton.noah"), Some(id(3)));
  assert_eq!(registry.find_by_story_id("zaton.noah"), Some(id(5)));
  assert_eq!(registry.find_by_placement("noah_story"), None);

  registry.release(id(3));

  assert_eq!(registry.find_by_placement("zaton.noah"), None);
  assert_eq!(registry.find_by_story_id("noah_story"), None);
  assert_eq!(registry.find_by_story_id("zaton.noah"), Some(id(5)));
}

#[test]
fn names_an_object_once_by_a_story_id_no_other_has() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  assert!(registry.insert(id(0), placed("noah", None), Some(*LEVEL)));
  assert!(registry.insert(id(1), placed("dog", None), Some(*LEVEL)));

  assert!(registry.set_story_id(id(0), StoryId::new("noah_story")));
  assert!(!registry.set_story_id(id(0), StoryId::new("other")), "it has one");
  assert!(!registry.set_story_id(id(1), StoryId::new("noah_story")), "taken");
  assert!(!registry.set_story_id(id(9), StoryId::new("nobody")), "no such object");

  assert_eq!(registry.find_by_story_id("noah_story"), Some(id(0)));
  assert_eq!(registry.find_by_story_id("other"), None);
  assert_eq!(registry.find_by_story_id("nobody"), None);

  registry.release(id(0));

  assert!(
    registry.set_story_id(id(1), StoryId::new("noah_story")),
    "a released object gives its name back"
  );
}

#[test]
fn takes_no_object_whose_placement_key_or_story_id_another_has() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  registry.create(placed("noah", Some("noah")), Some(*LEVEL));

  assert!(!registry.insert(id(5), placed("noah", None), Some(*LEVEL)));
  assert_eq!(registry.create(placed("noah_2", Some("noah")), Some(*LEVEL)), None);
  assert_eq!(registry.get_records().len(), 1);
  assert_eq!(registry.create(placed("noah_2", None), Some(*LEVEL)), Some(id(1)));
}

#[test]
fn places_the_objects_of_a_changed_level_on_its_nearest_vertex_and_those_of_a_lost_one_on_none() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut changes: StateKeyChanges = StateKeyChanges::default();
  let stale = |x: f32| ObjectRecord {
    position: Vec3::new(x, 0.0, 0.0),
    game_vertex: Some(GraphVertexId::of_index(0)),
    ..record()
  };
  let vertex = |registry: &ObjectRegistry, index: u32| {
    registry
      .get_records()
      .get(id(index))
      .and_then(|record| record.game_vertex)
      .map(GraphVertexId::get_index)
  };

  registry.insert(id(0), stale(95.0), Some(*LEVEL));
  registry.insert(id(1), stale(5.0), Some(*LEVEL));
  registry.insert(id(2), stale(95.0), Some(*OTHER_LEVEL));
  registry.insert(id(3), stale(95.0), None);
  changes.add("levels", [String::from("zaton")]);

  assert_eq!(registry.reconcile(&graph(), &changes), 2);
  assert_eq!(
    [0, 1, 2, 3].map(|index| vertex(&registry, index)),
    [Some(1), Some(0), Some(0), None]
  );
}

#[test]
fn indexes_the_objects_standing_on_each_level_as_they_move() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  registry.insert(id(0), record(), Some(*LEVEL));
  registry.insert(id(5), record(), Some(*LEVEL));
  registry.insert(id(9), record(), Some(*OTHER_LEVEL));

  assert_eq!(registry.count_on_level(*LEVEL), 2);
  assert_eq!(registry.count_on_level(*OTHER_LEVEL), 1);
  assert_eq!(
    registry.get_level_objects(*LEVEL).collect::<Vec<_>>(),
    vec![id(0), id(5)]
  );

  assert!(registry.teleport_to(
    id(0),
    ObjectPlace {
      position: Vec3::X,
      direction: Vec3::ZERO,
      level: Some(*OTHER_LEVEL),
      game_vertex: Some(GraphVertexId::of_index(40)),
    },
    TeleportCause::Pose
  ));

  assert_eq!(
    registry.get_level_objects(*OTHER_LEVEL).collect::<Vec<_>>(),
    vec![id(0), id(9)]
  );
  assert_eq!(registry.get_level(id(0)), Some(*OTHER_LEVEL));
  assert_eq!(
    registry.get_records().get(id(0)).map(|record| record.game_vertex),
    Some(Some(GraphVertexId::of_index(40)))
  );

  // A move across levels updates the index as a teleport does.
  assert!(registry.move_to(
    id(5),
    ObjectPlace {
      position: Vec3::Y,
      direction: Vec3::new(0.0, 1.5, 0.0),
      level: Some(*OTHER_LEVEL),
      game_vertex: Some(GraphVertexId::of_index(42)),
    }
  ));
  assert_eq!(
    registry.get_level_objects(*OTHER_LEVEL).collect::<Vec<_>>(),
    vec![id(0), id(5), id(9)]
  );
  assert_eq!(registry.count_on_level(*LEVEL), 0);
  assert_eq!(
    registry.get_records().get(id(5)).map(|record| record.direction),
    Some(Vec3::new(0.0, 1.5, 0.0)),
    "a move turns it as written"
  );
  assert_eq!(registry.get_place(id(0)).map(|place| place.direction), Some(Vec3::ZERO));

  let nowhere: ObjectPlace = ObjectPlace {
    position: Vec3::ZERO,
    direction: Vec3::ZERO,
    level: None,
    game_vertex: None,
  };

  assert!(!registry.teleport_to(id(3), nowhere, TeleportCause::Pose));
  assert!(!registry.move_to(id(3), nowhere));
  assert_eq!(registry.get_teleports(id(3)).count, 0);
}

fn moved(registry: &ObjectRegistry, index: u32, position: Vec3) -> ObjectPlace {
  ObjectPlace {
    position,
    ..registry.get_place(id(index)).expect("a place")
  }
}

#[test]
fn counts_a_teleport_of_the_object_teleported_alone_and_a_move_nowhere() {
  let mut registry: ObjectRegistry = registry_of(3);

  assert_eq!(
    registry.get_place(id(1)),
    Some(ObjectPlace {
      position: Vec3::ZERO,
      direction: Vec3::Z,
      level: Some(*LEVEL),
      game_vertex: Some(GraphVertexId::of_index(1)),
    })
  );

  let reached: ObjectPlace = moved(&registry, 1, Vec3::new(0.0, 0.0, 0.1));

  assert!(registry.move_to(id(1), reached));
  assert_eq!(registry.get_place(id(1)), Some(reached));
  assert_eq!(
    registry.get_teleports(id(1)).count,
    0,
    "moved there, not teleported there"
  );

  let teleported: ObjectPlace = moved(&registry, 1, Vec3::new(300.0, 4.0, -20.0));

  assert!(registry.teleport_to(id(1), teleported, TeleportCause::Pose));
  assert!(registry.teleport_to(id(1), teleported, TeleportCause::Pose));
  assert_eq!(registry.get_place(id(1)), Some(teleported));
  assert_eq!(registry.get_teleports(id(1)).count, 2);
  assert_eq!(registry.get_teleports(id(0)).count, 0);
  assert_eq!(registry.get_teleports(id(2)).count, 0);

  assert!(registry.move_to(id(1), moved(&registry, 1, Vec3::ONE)));
  assert_eq!(registry.get_teleports(id(1)).count, 2);
}

#[test]
fn writes_no_record_for_a_move_to_where_the_object_stands_to_the_bit() {
  let mut registry: ObjectRegistry = registry_of(2);
  let stamp: u64 = registry.get_records().get_stamp();
  let standing: ObjectPlace = registry.get_place(id(1)).expect("a place");

  assert!(registry.move_to(id(1), standing));
  assert!(registry.teleport_to(id(1), standing, TeleportCause::Pose));
  assert_eq!(registry.get_records().get_stamp(), stamp, "nothing written");
  assert_eq!(
    registry.get_teleports(id(1)).count,
    1,
    "a teleport in place still counted"
  );

  // Equal to the standing place by `==` but with another signed zero, so it is written.
  let signed: ObjectPlace = moved(&registry, 1, Vec3::new(-0.0, 0.0, 0.0));

  assert_eq!(signed, standing);
  assert!(registry.move_to(id(1), signed));
  assert_ne!(registry.get_records().get_stamp(), stamp);
  assert!(registry.get_place(id(1)).expect("a place").is_same(&signed));
}

#[test]
fn starts_a_created_objects_count_at_none_and_its_first_teleport_at_one() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let created: ObjectId = registry.create(record(), Some(*LEVEL)).expect("an id");

  assert_eq!(registry.get_teleports(created).count, 0);
  assert!(registry.teleport_to(created, moved(&registry, 0, Vec3::X), TeleportCause::Pose));
  assert_eq!(registry.get_teleports(created).count, 1);
}

#[test]
fn carries_a_squad_with_its_first_members_moves_and_teleports_on_the_squads_own_level() {
  let mut registry: ObjectRegistry = registry_of(5);

  // Squad 0 of members 1 and 2 stands on another level than its members; object 3 is alone.
  assert!(registry.teleport_to(
    id(0),
    ObjectPlace {
      level: Some(*OTHER_LEVEL),
      ..moved(&registry, 0, Vec3::ZERO)
    },
    TeleportCause::Pose
  ));
  assert!(registry.join_group(id(0), id(1)));
  assert!(registry.join_group(id(0), id(2)));

  let squad = |registry: &ObjectRegistry| -> ObjectPlace { registry.get_place(id(0)).expect("a place") };
  let first: ObjectPlace = ObjectPlace {
    direction: Vec3::new(0.0, 1.0, 0.0),
    game_vertex: Some(GraphVertexId::of_index(7)),
    ..moved(&registry, 1, Vec3::new(3.0, 1.0, 4.0))
  };

  assert!(registry.move_to(id(1), first));
  assert_eq!(
    squad(&registry),
    ObjectPlace {
      level: Some(*OTHER_LEVEL),
      ..first
    }
  );
  assert_eq!(
    registry.get_teleports(id(0)).count,
    1,
    "a member's move counts no teleport of its squad"
  );

  // Moves and teleports of another member or a lone object leave the squad in place.
  let standing: ObjectPlace = squad(&registry);

  assert!(registry.move_to(id(2), moved(&registry, 2, Vec3::X)));
  assert!(registry.teleport_to(id(2), moved(&registry, 2, Vec3::Y), TeleportCause::Pose));
  assert!(registry.teleport_to(id(3), moved(&registry, 3, Vec3::Z), TeleportCause::Pose));
  assert_eq!(squad(&registry), standing);
  assert_eq!(registry.get_teleports(id(0)).count, 1);

  // A teleport of the first member also teleports and counts the squad.
  assert!(registry.teleport_to(
    id(1),
    moved(&registry, 1, Vec3::new(50.0, 0.0, 0.0)),
    TeleportCause::Pose
  ));
  assert_eq!(squad(&registry).position, Vec3::new(50.0, 0.0, 0.0));
  assert_eq!(squad(&registry).level, Some(*OTHER_LEVEL));
  assert_eq!(registry.get_teleports(id(0)).count, 2);
  assert_eq!(registry.get_teleports(id(1)).count, 1);
  assert_eq!(registry.get_level_objects(*OTHER_LEVEL).collect::<Vec<_>>(), [id(0)]);
}

#[test]
fn renames_an_object_that_exists() {
  let mut registry: ObjectRegistry = registry_of(1);

  assert!(registry.set_name(id(0), String::from("stalker_0000")));
  assert_eq!(
    registry.get_records().get(id(0)).map(|record| record.name.as_str()),
    Some("stalker_0000")
  );
  assert!(!registry.set_name(id(4), String::from("nobody")));
}

#[test]
fn puts_nothing_at_an_id_whose_slot_an_object_holds() {
  let mut registry: ObjectRegistry = registry_of(1);

  assert!(!registry.insert(id(0), record(), Some(*OTHER_LEVEL)));
  assert!(!registry.insert(ObjectId::new(0, 1).expect("a generation"), record(), Some(*OTHER_LEVEL)));
  assert_eq!(registry.get_level(id(0)), Some(*LEVEL));
}

#[test]
fn brings_an_object_online_and_offline_with_what_it_holds() {
  let mut registry: ObjectRegistry = registry_of(5);

  registry.set_parent(id(2), Some(id(1)));
  registry.set_parent(id(3), Some(id(2)));

  assert_eq!(registry.get_children(id(1)), [id(2)]);
  assert_eq!(registry.bring_online(id(1), 7), vec![id(1), id(2), id(3)]);
  assert!(!registry.is_online(id(4)));
  assert_eq!(registry.get_online().get(id(3)).map(|row| row.since), Some(7));

  // An object already online keeps its tick and is not returned again.
  assert_eq!(registry.bring_online(id(1), 9), Vec::<ObjectId>::new());
  assert_eq!(registry.get_online().get(id(1)).map(|row| row.since), Some(7));

  assert_eq!(registry.take_offline(id(1)).len(), 3);
  assert!(registry.get_online().is_empty());
}

#[test]
fn takes_everything_offline_but_one_object_and_what_it_holds() {
  let mut registry: ObjectRegistry = registry_of(6);

  // Object 1 holds 2, which holds 3; the squad of 5 and unheld objects go offline.
  registry.set_parent(id(2), Some(id(1)));
  registry.set_parent(id(3), Some(id(2)));
  registry.form_group(id(4), None);
  registry.join_group(id(4), id(5));

  for index in [0, 1, 4] {
    registry.bring_online(id(index), 7);
  }

  registry.take_lifecycle();
  registry.take_offline_except(id(1));

  let online: Vec<ObjectId> = registry.get_online().iter().map(|(id, _)| id).collect();

  assert_eq!(online, [id(1), id(2), id(3)]);
  assert_eq!(registry.get_online().get(id(1)).map(|row| row.since), Some(7));
  assert_eq!(registry.take_lifecycle().get_offline(), [id(0), id(4), id(5)]);
}

#[test]
fn moves_what_an_object_holds_and_refuses_a_loop() {
  let mut registry: ObjectRegistry = registry_of(3);

  assert!(registry.set_parent(id(1), Some(id(0))));
  assert!(registry.set_parent(id(2), Some(id(1))));
  // An object cannot be held by what it holds.
  assert!(!registry.set_parent(id(0), Some(id(2))));
  assert!(!registry.set_parent(id(0), Some(id(0))));
  assert!(!registry.set_parent(id(0), Some(id(9))));

  assert!(registry.set_parent(id(1), None));
  assert_eq!(registry.get_parent(id(1)), None);
  assert!(registry.get_children(id(0)).is_empty());
  assert!(registry.set_parent(id(1), Some(id(0))));
  assert_eq!(registry.get_children(id(0)), [id(1)]);
}

#[test]
fn transfers_an_object_online_or_offline_with_its_new_holder_and_what_it_holds() {
  let mut registry: ObjectRegistry = registry_of(5);

  registry.bring_online(id(0), 1);
  registry.set_parent(id(3), Some(id(2)));

  // To an online holder: online at the tick, with everything it holds.
  assert!(registry.transfer(id(2), Some(id(0)), 4));
  assert_eq!(registry.get_children(id(0)), [id(2)]);
  assert_eq!(registry.get_online().get(id(3)).map(|row| row.since), Some(4));

  // To an offline holder: offline with it.
  assert!(registry.transfer(id(2), Some(id(1)), 5));
  assert!(!registry.is_online(id(2)));
  assert!(!registry.is_online(id(3)));

  // Without a holder: unchanged.
  assert!(registry.transfer(id(2), None, 6));
  assert!(!registry.is_online(id(2)));
  assert!(registry.transfer(id(4), Some(id(0)), 7));
  assert!(registry.transfer(id(4), None, 8));
  assert!(registry.is_online(id(4)));

  // Refused like `set_parent`, changing nothing.
  let stamp: u64 = registry.get_children_stamp();

  assert!(!registry.transfer(id(0), Some(id(9)), 9));
  assert!(registry.is_online(id(0)));
  assert_eq!(registry.get_parent(id(0)), None);
  assert_eq!(
    registry.get_children_stamp(),
    stamp,
    "a refused transfer holds nothing new"
  );

  // Each transfer advances the stamp.
  assert!(registry.transfer(id(4), Some(id(0)), 10));
  assert!(registry.get_children_stamp() > stamp);
}

#[test]
fn lets_neither_a_dead_creature_nor_an_empty_ammo_box_go_offline() {
  let mut registry: ObjectRegistry = registry_of(5);

  registry.set_creature(id(1), ObjectCreature { health: 0.7 });
  registry.set_creature(id(2), ObjectCreature { health: 0.0 });
  registry.set_ammo(id(3), ObjectAmmo { rounds: 30 });
  registry.set_ammo(id(4), ObjectAmmo { rounds: 0 });

  // A plain object, a living creature and a full box may go offline; a dead creature and an empty box may not.
  assert!(registry.may_go_offline(id(0)));
  assert!(registry.may_go_offline(id(1)));
  assert!(!registry.may_go_offline(id(2)));
  assert!(registry.may_go_offline(id(3)));
  assert!(!registry.may_go_offline(id(4)));
  assert!(!registry.set_creature(id(9), ObjectCreature { health: 1.0 }));
}

#[test]
fn creates_objects_past_every_id_handed_out() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  assert_eq!(registry.create(record(), Some(*LEVEL)), Some(id(0)));
  assert_eq!(registry.create(record(), Some(*LEVEL)), Some(id(1)));
  assert_eq!(registry.get_records().len(), 2);
  assert!(!registry.is_online(id(1)));

  // Inserting an object at an id moves creation past it.
  registry.insert(id(40), record(), Some(*LEVEL));
  assert_eq!(registry.create(record(), Some(*LEVEL)), Some(id(41)));
}

#[test]
fn releases_an_object_with_what_it_holds_and_hands_its_slot_out_a_generation_on() {
  let mut registry: ObjectRegistry = registry_of(4);
  let secondary: ObjectMagazine = ObjectMagazine {
    item: id(1),
    is_secondary: true,
  };

  registry.set_parent(id(1), Some(id(0)));
  registry.set_creature(id(1), ObjectCreature { health: 1.0 });
  registry.set_item(id(1), ObjectItem { condition: 0.5 });
  registry.set_weapon(
    id(1),
    ObjectWeapon {
      rounds: 30,
      ammo_type: 1,
    },
  );
  registry.set_magazine(secondary, ObjectWeapon::NEW);
  registry.set_box(id(0), ObjectBox::default());
  registry.join_group(id(3), id(0));
  registry.bring_online(id(3), 0);
  registry.teleport_to(id(1), moved(&registry, 1, Vec3::X), TeleportCause::Pose);
  registry.teleport_to(id(2), moved(&registry, 2, Vec3::X), TeleportCause::Pose);

  let released: ObjectRelease = registry.release(id(0));

  assert_eq!(released.get_ids(), [id(0), id(1)]);
  assert!(registry.release(id(0)).is_empty());

  assert_eq!(registry.get_records().len(), 2);
  assert!(registry.get_creatures().is_empty());
  assert!(registry.get_items().is_empty());
  assert!(registry.get_weapons().is_empty());
  assert_eq!(registry.get_magazine(secondary), None);
  assert!(!registry.set_magazine(secondary, ObjectWeapon::NEW), "its item is gone");
  assert!(registry.get_boxes().is_empty());
  assert!(registry.get_group_members(id(3)).is_empty());
  assert!(registry.get_members().is_empty());
  assert_eq!(registry.get_online().len(), 1);
  assert_eq!(
    registry.get_level_objects(*LEVEL).collect::<Vec<_>>(),
    vec![id(2), id(3)]
  );
  assert_eq!(registry.get_parent(id(1)), None);
  assert!(registry.get_children(id(0)).is_empty());
  assert_eq!(registry.get_teleports(id(1)).count, 0);
  assert_eq!(registry.get_teleports(id(2)).count, 1);

  let reused: Option<ObjectId> = registry.create(record(), None);

  // The lowest freed slot at the next generation; the old id finds nothing.
  assert_eq!(reused, ObjectId::new(0, 1));
  assert!(registry.get_records().get(id(0)).is_none());
  assert_eq!(registry.create(record(), None), ObjectId::new(1, 1));
  assert_eq!(
    registry.get_teleports(ObjectId::new(1, 1).expect("an id")).count,
    0,
    "a newcomer's count starts anew"
  );
  assert_eq!(registry.create(record(), None), Some(id(4)));
}

#[test]
fn hands_a_table_kept_outside_it_what_a_release_let_go_and_a_stale_id_misses_the_slots_newcomer() {
  let mut registry: ObjectRegistry = registry_of(4);
  let mut kept: ObjectTable<&str> = ObjectTable::default();

  registry.set_parent(id(2), Some(id(1)));

  for index in 0..4 {
    kept.insert(id(index), "kept");
  }

  assert_eq!(registry.release(id(1)).get_ids(), [id(1), id(2)]);
  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  kept.retain(|id, _| !lifecycle.is_released(id));

  assert_eq!(kept.iter().map(|(id, _)| id).collect::<Vec<_>>(), [id(0), id(3)]);

  // The freed slots are reused at the next generation, and old ids find nothing of the new objects.
  let newcomer: ObjectId = registry.create(record(), Some(*LEVEL)).expect("an id");

  assert_eq!(newcomer, ObjectId::new(1, 1).expect("an id"));
  kept.insert(newcomer, "newcomer");
  assert_eq!(kept.get(id(1)), None);
  assert_eq!(kept.get(newcomer), Some(&"newcomer"));
  assert!(registry.get_records().get(id(1)).is_none());
  assert!(kept.remove(id(1)).is_none());
  assert_eq!(kept.len(), 3);
}

#[test]
fn logs_what_its_methods_create_release_and_switch_until_the_lifecycle_is_taken() {
  let mut registry: ObjectRegistry = registry_of(3);

  registry.set_parent(id(2), Some(id(1)));
  registry.bring_online(id(1), 0);
  assert!(registry.teleport_to(id(0), moved(&registry, 0, Vec3::X), TeleportCause::Pose));

  let created: ObjectId = registry.create(record(), Some(*LEVEL)).expect("an id");

  registry.take_offline(id(1));
  assert!(!registry.release(id(1)).is_empty());

  // Inserting, placing and parenting are not logged; held objects switch and are released with their holder.
  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  assert_eq!(lifecycle.get_created(), [created]);
  assert_eq!(lifecycle.get_online(), [id(1), id(2)]);
  assert_eq!(lifecycle.get_offline(), [id(1), id(2)]);
  assert_eq!(lifecycle.get_released(), [id(1), id(2)]);
  assert!(lifecycle.is_released(id(2)) && !lifecycle.is_released(id(0)));
  assert!(registry.get_lifecycle().is_empty(), "taken whole");

  registry.bring_online(id(0), 1);
  registry.bring_online(id(0), 2);

  assert_eq!(
    registry.take_lifecycle().get_online(),
    [id(0)],
    "once, as it was online already"
  );
}

#[test]
fn releases_a_squad_and_lets_its_members_go() {
  let mut registry: ObjectRegistry = registry_of(3);

  registry.form_group(id(0), Some(id(2)));
  registry.join_group(id(0), id(1));

  assert_eq!(registry.release(id(0)).get_ids(), [id(0)]);
  assert!(registry.get_members().is_empty());
  assert!(registry.get_records().contains(id(1)));
}

#[test]
fn switches_a_squad_with_its_members_and_keeps_members_off_the_schedule() {
  let mut registry: ObjectRegistry = registry_of(4);

  schedule(&mut registry, 0, ObjectScheduleKind::Group, true, None);
  schedule(&mut registry, 1, ObjectScheduleKind::Creature, true, Some(1.0));
  schedule(&mut registry, 2, ObjectScheduleKind::Creature, true, Some(1.0));
  registry.set_parent(id(3), Some(id(2)));
  registry.form_group(id(0), Some(id(3)));
  registry.join_group(id(0), id(1));
  registry.join_group(id(0), id(2));

  assert_eq!(registry.get_group_members(id(0)), [id(1), id(2)]);
  assert_eq!(
    registry.get_groups().get(id(0)).and_then(|group| group.smart),
    Some(id(3))
  );
  assert_eq!(
    registry.get_members().get(id(2)).map(|member| member.group),
    Some(id(0))
  );
  // The squad is updated instead of its members.
  assert!(registry.needs_update(id(0)));
  assert!(!registry.needs_update(id(1)));

  registry.bring_online(id(0), 5);

  // Members and what they hold switch with the squad.
  assert_eq!(registry.get_online().len(), 4);

  registry.take_offline(id(0));

  assert!(registry.get_online().is_empty());
}

fn trader(profile: &str) -> ObjectTrader {
  ObjectTrader {
    profile: String::from(profile),
    character: None,
    rank: None,
    reputation: None,
    is_infinite_ammo: false,
  }
}

fn character(id: &str, rank: i32) -> ObjectCharacter {
  ObjectCharacter {
    id: String::from(id),
    rank: Some(rank),
    reputation: Some(0),
    visual: None,
  }
}

#[test]
fn counts_the_characters_picks_give_out_in_order_and_keeps_them_past_a_release() {
  let mut registry: ObjectRegistry = registry_of(3);

  assert!(registry.set_trader(id(0), trader("novice")));
  assert!(registry.set_trader(id(1), trader("novice")));
  // A trader row naming its character, as a spawn's may, does not mark it used.
  assert!(registry.set_trader(
    id(2),
    ObjectTrader {
      character: Some(String::from("story")),
      ..trader("story")
    }
  ));
  assert!(!registry.set_trader(id(9), trader("novice")));
  assert!(registry.get_used_characters().is_empty());

  assert!(registry.assign_character(id(1), character("novice_b", 10)));
  assert!(registry.assign_character(id(0), character("novice_a", 20)));
  assert_eq!(
    registry
      .get_used_characters()
      .iter()
      .map(String::as_str)
      .collect::<Vec<&str>>(),
    ["novice_a", "novice_b"]
  );
  assert_eq!(registry.get_traders().get(id(0)).and_then(|row| row.rank), Some(20));

  // A trader's old character is freed when it gets another.
  assert!(registry.assign_character(id(0), character("novice_c", 30)));
  assert!(!registry.get_used_characters().contains("novice_a"));

  // A released trader's row is removed, but its character stays used, as in X-Ray's registry.
  assert!(!registry.release(id(0)).is_empty());
  assert!(registry.get_traders().get(id(0)).is_none());
  assert!(registry.get_used_characters().contains("novice_c"));
  assert!(!registry.assign_character(id(0), character("novice_d", 0)));
}

#[test]
fn moves_a_member_from_one_squad_to_another() {
  let mut registry: ObjectRegistry = registry_of(3);

  registry.join_group(id(0), id(2));
  registry.join_group(id(1), id(2));

  assert!(registry.get_group_members(id(0)).is_empty());
  assert_eq!(registry.get_group_members(id(1)), [id(2)]);
  assert!(!registry.join_group(id(1), id(1)));
}

#[test]
fn needs_updating_offline_by_kind_control_and_health() {
  let mut registry: ObjectRegistry = registry_of(8);

  schedule(&mut registry, 0, ObjectScheduleKind::Creature, true, Some(0.7));
  schedule(&mut registry, 1, ObjectScheduleKind::Creature, true, Some(0.000_05));
  schedule(&mut registry, 2, ObjectScheduleKind::Creature, false, Some(0.7));
  schedule(&mut registry, 3, ObjectScheduleKind::SmartTerrain, true, None);
  schedule(&mut registry, 4, ObjectScheduleKind::SmartTerrain, false, None);
  schedule(&mut registry, 5, ObjectScheduleKind::Group, false, None);
  schedule(&mut registry, 6, ObjectScheduleKind::Creature, true, Some(0.7));
  registry.bring_online(id(6), 0);

  let needs: Vec<bool> = (0..8).map(|index| registry.needs_update(id(index))).collect();

  // Needed by a living creature and a smart zone under A-Life's control, and by any squad. Not needed by a nearly dead
  // creature, one a script controls, an online one, or one without a schedule row.
  assert_eq!(needs, vec![true, false, false, true, false, true, false, false]);
}

#[test]
fn creates_an_object_in_play_named_by_its_slot_of_no_placement_where_it_is_put() {
  let mut registry: ObjectRegistry = registry_of(12);
  let place: ObjectPlace = ObjectPlace {
    position: Vec3::new(1.0, 2.0, 3.0),
    direction: Vec3::new(0.0, 0.5, 0.0),
    level: Some(*LEVEL),
    game_vertex: Some(GraphVertexId::of_index(4)),
  };
  let created: ObjectId = registry
    .create_in_play(&EntityName::new("wpn_ak74"), place)
    .expect("a free id");

  assert_eq!(
    registry.get_records().get(created),
    Some(&ObjectRecord {
      entity: EntityName::new("wpn_ak74"),
      name: String::from("wpn_ak740012"),
      position: place.position,
      direction: place.direction,
      game_vertex: Some(GraphVertexId::of_index(4)),
      placement: None,
      story_id: None,
      switching: ObjectSwitching::ByDistance,
      is_level_scoped: false,
    })
  );
  assert_eq!(registry.get_place(created), Some(place));
  assert!(!registry.is_online(created));
}

#[test]
fn tells_a_living_creature_from_a_dead_one_and_from_no_creature() {
  let mut registry: ObjectRegistry = registry_of(3);

  registry.set_creature(id(0), ObjectCreature { health: 0.01 });
  registry.set_creature(id(1), ObjectCreature { health: 0.0 });

  assert_eq!(
    [0, 1, 2].map(|index| registry.is_alive(id(index))),
    [true, false, false]
  );
}

#[test]
fn tells_of_each_change_of_holder_in_order_until_taken() {
  let mut registry: ObjectRegistry = registry_of(3);
  let transfer = |object: u32, from: Option<u32>, to: Option<u32>| ObjectTransfer {
    object: id(object),
    entity: record().entity,
    from: from.map(id),
    to: to.map(id),
  };

  registry.take_lifecycle();

  assert!(registry.transfer(id(2), Some(id(0)), 1));
  // Given to the one that holds it.
  assert!(registry.transfer(id(2), Some(id(0)), 1));
  assert!(registry.transfer(id(2), Some(id(1)), 1));
  registry.release(id(2));

  assert_eq!(
    registry.take_lifecycle().get_transfers(),
    [
      transfer(2, None, Some(0)),
      transfer(2, Some(0), Some(1)),
      transfer(2, Some(1), None),
    ]
  );
  assert!(registry.take_lifecycle().get_transfers().is_empty());

  // What a released object holds leaves it too.
  assert!(registry.transfer(id(1), Some(id(0)), 2));
  registry.take_lifecycle();
  registry.release(id(0));

  assert_eq!(registry.take_lifecycle().get_transfers(), [transfer(1, Some(0), None)]);
}

#[test]
fn lists_what_an_object_carries_at_any_depth_and_tells_of_all_of_it_as_it_moves() {
  let mut registry: ObjectRegistry = registry_of(6);

  // 0 holds 1 and 4, 1 holds 2, and 2 holds 3.
  for (held, holder) in [(1, 0), (2, 1), (3, 2), (4, 0)] {
    assert!(registry.transfer(id(held), Some(id(holder)), 0));
  }

  assert_eq!(
    registry.iter_carried(id(0)).collect::<Vec<ObjectId>>(),
    [id(1), id(2), id(3), id(4)]
  );
  assert_eq!(registry.iter_carried(id(3)).count(), 0);
  assert!(registry.is_carrying(id(0), id(3)));
  assert!(!registry.is_carrying(id(3), id(0)));
  assert!(!registry.is_carrying(id(0), id(0)), "nothing carries itself");
  assert_eq!(registry.find_carrier(id(3)), Some(id(0)), "not what holds it");
  assert_eq!(registry.find_carrier(id(0)), None);

  registry.take_lifecycle();
  assert!(registry.transfer(id(1), Some(id(5)), 1));

  let told: Vec<(ObjectId, Option<ObjectId>, Option<ObjectId>)> = registry
    .take_lifecycle()
    .get_transfers()
    .iter()
    .map(|transfer| (transfer.object, transfer.from, transfer.to))
    .collect();

  assert_eq!(
    told,
    [1, 2, 3].map(|object| (id(object), Some(id(0)), Some(id(5)))),
    "what is inside goes along"
  );

  // A move within what one carries leaves it with the same one.
  assert!(registry.transfer(id(3), Some(id(5)), 1));
  assert_eq!(
    registry
      .take_lifecycle()
      .get_transfers()
      .iter()
      .map(|transfer| (transfer.object, transfer.from, transfer.to))
      .collect::<Vec<_>>(),
    [(id(3), Some(id(5)), Some(id(5)))]
  );
  assert!(registry.transfer(id(3), Some(id(2)), 1));
  registry.take_lifecycle();

  // A release tells of each once: by the one that carried it, else by the object itself.
  let mut release = |released: u32| -> Vec<(ObjectId, Option<ObjectId>, Option<ObjectId>)> {
    registry.release(id(released));

    registry
      .take_lifecycle()
      .get_transfers()
      .iter()
      .map(|transfer| (transfer.object, transfer.from, transfer.to))
      .collect()
  };

  assert_eq!(release(2), [2, 3].map(|object| (id(object), Some(id(5)), None)));
  assert_eq!(release(5), [(id(1), Some(id(5)), None)]);
}

#[test]
fn creates_an_object_for_its_level_always_online_and_releases_it_with_the_level() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let id: ObjectId = objects
    .create_in_level(
      &EntityName::new("grenade_f1"),
      ObjectPlace {
        position: Vec3::X,
        direction: Vec3::ZERO,
        level: Some(*LEVEL),
        game_vertex: None,
      },
    )
    .expect("an object");
  let record: &ObjectRecord = objects.get_records().get(id).expect("a record");

  assert!(record.is_level_scoped && record.placement.is_none());
  assert_eq!(record.switching, ObjectSwitching::AlwaysOnline);

  objects.release_level_objects();
  assert!(objects.get_records().get(id).is_none());
}
