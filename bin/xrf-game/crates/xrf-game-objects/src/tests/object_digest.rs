use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_game_archive::StateHasher;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;
use xrf_weapon::WeaponAddonKind;

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::id::object_ids::ObjectIds;
use crate::id::object_table::ObjectTable;
use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_character::ObjectCharacter;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_group::ObjectGroup;
use crate::record::object_item::ObjectItem;
use crate::record::object_member::ObjectMember;
use crate::record::object_online::ObjectOnline;
use crate::record::object_place::ObjectPlace;
use crate::record::object_record::ObjectRecord;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_schedule_kind::ObjectScheduleKind;
use crate::record::object_switching::ObjectSwitching;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::record::object_weapon::ObjectWeapon;
use crate::registry::object_registry::ObjectRegistry;
use crate::teleport::teleport_cause::TeleportCause;
use crate::tests::fixtures::{DigestChange, assert_each_change_digests_apart, record};

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

/// Creates a trader whose spawn names its character.
fn trader() -> ObjectTrader {
  ObjectTrader {
    profile: String::from("sim_default_stalker"),
    character: Some(String::from("sim_default_stalker_1")),
    rank: Some(1),
    reputation: Some(2),
    is_infinite_ammo: false,
  }
}

/// Creates three stalkers on level 1, the first a trader with a named character.
fn registry() -> ObjectRegistry {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  for _ in 0..3 {
    registry.create(record(), Some(1));
  }

  assert!(registry.set_trader(id(0), trader()));

  registry
}

#[test]
fn moves_with_each_field_of_a_record() {
  // Every field is named, so one added does not build until a change below covers it.
  let ObjectRecord {
    section: _,
    name: _,
    class: _,
    position: _,
    direction: _,
    game_vertex: _,
    level_vertex: _,
    story_id: _,
    spawn_id: _,
    switching: _,
  } = record();

  assert_each_change_digests_apart(
    &record(),
    &[
      DigestChange::new("section", |record| record.section = String::from("bandit")),
      DigestChange::new("name", |record| record.name = String::from("stalker_0002")),
      DigestChange::new("class", |record| record.class = ClsId::SActor),
      DigestChange::new("position", |record| record.position = Vec3::X),
      DigestChange::new("direction", |record| record.direction = Vec3::X),
      DigestChange::new("game vertex", |record| record.game_vertex = None),
      DigestChange::new("level vertex", |record| record.level_vertex = Some(3)),
      DigestChange::new("story id", |record| record.story_id = Some(0)),
      DigestChange::new("spawn id", |record| record.spawn_id = 1),
      DigestChange::new("switching", |record| record.switching = ObjectSwitching::AlwaysOnline),
    ],
  );
}

#[test]
fn moves_with_each_field_of_a_concern_row() {
  let ObjectSchedule {
    kind: _,
    direct_control: _,
    updated: _,
  } = ObjectSchedule {
    kind: ObjectScheduleKind::Creature,
    direct_control: false,
    updated: None,
  };
  let ObjectTrader {
    profile: _,
    character: _,
    rank: _,
    reputation: _,
    is_infinite_ammo: _,
  } = trader();
  let ObjectGroup { members: _, smart: _ } = ObjectGroup::default();

  assert_each_change_digests_apart(
    &ObjectCreature { health: 1.0 },
    &[DigestChange::new("health", |creature| creature.health = 0.5)],
  );
  assert_each_change_digests_apart(
    &ObjectAmmo { rounds: 30 },
    &[DigestChange::new("rounds", |ammo| ammo.rounds = 29)],
  );
  assert_each_change_digests_apart(
    &ObjectItem { condition: 1.0 },
    &[DigestChange::new("condition", |item| item.condition = 0.5)],
  );
  assert_each_change_digests_apart(
    &ObjectWeapon {
      rounds: 30,
      ammo_type: 0,
      addon_flags: 0,
    },
    &[
      DigestChange::new("rounds", |weapon| weapon.rounds = 29),
      DigestChange::new("ammo type", |weapon| weapon.ammo_type = 1),
      DigestChange::new("addon flags", |weapon| {
        weapon.addon_flags = WeaponAddonKind::Scope.get_flag();
      }),
    ],
  );
  assert_each_change_digests_apart(
    &ObjectBox::default(),
    &[
      DigestChange::new("can take", |row| row.can_take = false),
      DigestChange::new("closed", |row| row.is_closed = true),
    ],
  );
  assert_each_change_digests_apart(
    &ObjectSchedule {
      kind: ObjectScheduleKind::Creature,
      direct_control: false,
      updated: None,
    },
    &[
      DigestChange::new("kind", |schedule| schedule.kind = ObjectScheduleKind::Group),
      DigestChange::new("direct control", |schedule| schedule.direct_control = true),
      DigestChange::new("updated", |schedule| schedule.updated = Some(0)),
    ],
  );
  assert_each_change_digests_apart(
    &trader(),
    &[
      DigestChange::new("profile", |trader| trader.profile = String::from("trader")),
      DigestChange::new("character", |trader| trader.character = None),
      DigestChange::new("rank", |trader| trader.rank = None),
      DigestChange::new("reputation", |trader| trader.reputation = Some(-2)),
      DigestChange::new("infinite ammo", |trader| trader.is_infinite_ammo = true),
    ],
  );
  assert_each_change_digests_apart(
    &ObjectGroup::default(),
    &[
      DigestChange::new("members", |group| group.members.push(ObjectId::of_index(1))),
      DigestChange::new("smart", |group| group.smart = Some(ObjectId::of_index(1))),
    ],
  );
  assert_each_change_digests_apart(
    &ObjectMember { group: id(0) },
    &[DigestChange::new("group", |member| member.group = id(1))],
  );
  assert_each_change_digests_apart(
    &ObjectOnline { since: 0 },
    &[DigestChange::new("since", |online| online.since = 1)],
  );
}

#[test]
fn tells_every_variant_of_a_kind_apart() {
  let schedules: BTreeSet<u64> = [
    ObjectScheduleKind::Creature,
    ObjectScheduleKind::SmartZone,
    ObjectScheduleKind::Group,
  ]
  .iter()
  .map(StateHasher::hash_of)
  .collect();
  let switching: BTreeSet<u64> = [
    ObjectSwitching::ByDistance,
    ObjectSwitching::AlwaysOnline,
    ObjectSwitching::AlwaysOffline,
    ObjectSwitching::Group,
    ObjectSwitching::Never,
  ]
  .iter()
  .map(StateHasher::hash_of)
  .collect();

  assert_eq!(schedules.len(), 3);
  assert_eq!(switching.len(), 5);
}

#[test]
fn moves_with_an_ids_slot_and_generation() {
  assert_ne!(StateHasher::hash_of(&id(0)), StateHasher::hash_of(&id(1)));
  assert_ne!(
    StateHasher::hash_of(&id(0)),
    StateHasher::hash_of(&ObjectId::new(0, 1).expect("an id"))
  );
  assert_each_change_digests_apart(
    &ObjectIds::default(),
    &[
      DigestChange::new("next", |ids| {
        ids.take();
      }),
      DigestChange::new("free", |ids| ids.release(ObjectId::of_index(0))),
    ],
  );
}

#[test]
fn tells_an_empty_table_from_one_holding_a_default_row() {
  let mut map: IdMap<u64> = IdMap::default();
  let mut table: ObjectTable<u64> = ObjectTable::default();

  map.insert(id(0), 0);
  table.insert(id(0), 0);

  assert_ne!(
    StateHasher::hash_of(&map),
    StateHasher::hash_of(&IdMap::<u64>::default())
  );
  assert_ne!(
    StateHasher::hash_of(&table),
    StateHasher::hash_of(&ObjectTable::<u64>::default())
  );
}

#[test]
fn digests_a_table_by_its_rows_whatever_order_they_came_in_or_slots_it_left_empty() {
  let mut forward: IdMap<u32> = IdMap::default();
  let mut backward: IdMap<u32> = IdMap::default();
  let mut sparse: ObjectTable<u32> = ObjectTable::default();
  let mut reversed: ObjectTable<u32> = ObjectTable::default();

  for index in [1, 4] {
    forward.insert(id(index), index);
    sparse.insert(id(index), index);
  }

  for index in [4, 1] {
    backward.insert(id(index), index);
    reversed.insert(id(index), index);
  }

  assert_eq!(StateHasher::hash_of(&forward), StateHasher::hash_of(&backward));
  assert_eq!(StateHasher::hash_of(&sparse), StateHasher::hash_of(&reversed));

  // A slot emptied leaves the dense table longer than its rows: no read tells it apart, nor does the digest.
  backward.insert(id(9), 9);
  backward.remove(id(9));

  assert_eq!(StateHasher::hash_of(&forward), StateHasher::hash_of(&backward));

  // A row at another generation of a slot is another row.
  let mut later: IdMap<u32> = IdMap::default();

  later.insert(ObjectId::new(1, 1).expect("an id"), 1);
  later.insert(id(4), 4);

  assert_ne!(StateHasher::hash_of(&forward), StateHasher::hash_of(&later));
}

/// Each registry table changes through its writing method; tables written together, such as indexes or squad members,
/// change together.
#[test]
fn moves_with_each_table_of_the_registry() {
  assert_each_change_digests_apart(
    &registry(),
    &[
      DigestChange::new("records", |registry| {
        registry.set_name(ObjectId::of_index(0), String::from("renamed"));
      }),
      DigestChange::new("creatures", |registry| {
        registry.set_creature(ObjectId::of_index(0), ObjectCreature { health: 1.0 });
      }),
      DigestChange::new("ammo", |registry| {
        registry.set_ammo(ObjectId::of_index(1), ObjectAmmo { rounds: 3 });
      }),
      DigestChange::new("items", |registry| {
        registry.set_item(ObjectId::of_index(1), ObjectItem { condition: 0.9 });
      }),
      DigestChange::new("weapons", |registry| {
        registry.set_weapon(
          ObjectId::of_index(1),
          ObjectWeapon {
            rounds: 0,
            ammo_type: 0,
            addon_flags: 0,
          },
        );
      }),
      DigestChange::new("boxes", |registry| {
        registry.set_box(ObjectId::of_index(1), ObjectBox::default());
      }),
      DigestChange::new("schedules", |registry| {
        registry.set_schedule(
          ObjectId::of_index(0),
          ObjectSchedule {
            kind: ObjectScheduleKind::Creature,
            direct_control: true,
            updated: None,
          },
        );
      }),
      DigestChange::new("groups", |registry| {
        registry.form_group(ObjectId::of_index(2), None);
      }),
      DigestChange::new("groups and members", |registry| {
        registry.join_group(ObjectId::of_index(2), ObjectId::of_index(0));
      }),
      DigestChange::new("traders", |registry| {
        registry.set_trader(ObjectId::of_index(1), trader());
      }),
      DigestChange::new("visuals", |registry| {
        registry.set_visual(
          ObjectId::of_index(1),
          ObjectVisual {
            name: Arc::from("actors\\stalker_neutral\\stalker_neutral_1"),
          },
        );
      }),
      // The trader's own row already names the character with its rank and reputation, so only the used set changes.
      DigestChange::new("used characters", |registry| {
        registry.assign_character(
          ObjectId::of_index(0),
          ObjectCharacter {
            id: String::from("sim_default_stalker_1"),
            rank: Some(1),
            reputation: Some(2),
            visual: None,
          },
        );
      }),
      DigestChange::new("online", |registry| {
        registry.bring_online(ObjectId::of_index(1), 5);
      }),
      // Teleported where it stood, so only the count changes.
      DigestChange::new("teleports", |registry| {
        let place: ObjectPlace = registry.get_place(ObjectId::of_index(0)).expect("a place");

        registry.teleport_to(ObjectId::of_index(0), place, TeleportCause::Pose);
      }),
      // A cut where it stood: its count and its cuts change.
      DigestChange::new("cuts", |registry| {
        let place: ObjectPlace = registry.get_place(ObjectId::of_index(0)).expect("a place");

        registry.teleport_to(ObjectId::of_index(0), place, TeleportCause::Spawn);
      }),
      DigestChange::new("levels and each level's objects", |registry| {
        let place: ObjectPlace = registry.get_place(ObjectId::of_index(0)).expect("a place");

        registry.move_to(
          ObjectId::of_index(0),
          ObjectPlace {
            level: Some(2),
            ..place
          },
        );
      }),
      DigestChange::new("parents and children", |registry| {
        registry.set_parent(ObjectId::of_index(1), Some(ObjectId::of_index(0)));
      }),
      // An object created and released leaves every table as it was but the ids handed out.
      DigestChange::new("ids", |registry| {
        let created: ObjectId = registry.create(record(), Some(1)).expect("an id");
        let _released = registry.release(created);
      }),
    ],
  );
}

#[test]
fn digests_two_registries_holding_the_same_objects_alike_whatever_order_they_were_put_in() {
  let filled = |order: [u32; 3]| -> u64 {
    let mut registry: ObjectRegistry = ObjectRegistry::default();

    for index in order {
      assert!(registry.insert(id(index), record(), Some(1)));
    }

    for index in order {
      assert!(registry.set_creature(id(index), ObjectCreature { health: 1.0 }));
      registry.bring_online(id(index), 0);
    }

    assert!(registry.set_parent(id(2), Some(id(0))));

    StateHasher::hash_of(&registry)
  };

  assert_eq!(filled([0, 1, 2]), filled([2, 0, 1]));
}
