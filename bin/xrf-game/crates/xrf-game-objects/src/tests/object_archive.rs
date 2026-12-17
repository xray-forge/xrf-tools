use std::time::Duration;

use xrf_game_archive::{
  Archived, Archived as ArchivedDerive, DigestWriter, StateEncoder, StateHasher, StateKeys, StateReadMode,
  StateReadNote, StateReader, StateWriter,
};
use xrf_math::glam::Vec3;
use xrf_weapon::WeaponAddonKind;

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::id::object_table::ObjectTable;
use crate::record::object_ammo::ObjectAmmo;
use crate::record::object_box::ObjectBox;
use crate::record::object_character::ObjectCharacter;
use crate::record::object_creature::ObjectCreature;
use crate::record::object_item::ObjectItem;
use crate::record::object_place::ObjectPlace;
use crate::record::object_record::ObjectRecord;
use crate::record::object_schedule::ObjectSchedule;
use crate::record::object_schedule_kind::ObjectScheduleKind;
use crate::record::object_trader::ObjectTrader;
use crate::record::object_visual::ObjectVisual;
use crate::record::object_weapon::ObjectWeapon;
use crate::registry::object_registry::ObjectRegistry;
use crate::teleport::teleport_cause::TeleportCause;
use crate::tests::fixtures::record;

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

/// Writes `value` as a save.
fn encode<T: Archived>(value: &T) -> Vec<u8> {
  let keys: StateKeys<'_> = StateKeys::default();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  value.write(&mut encoder);
  encoder.finish().expect("a save")
}

/// Reads a save of `bytes` in `mode`, with the notes a tolerant reading made.
fn decode<T: Archived>(bytes: &[u8], mode: StateReadMode) -> (T, Vec<String>) {
  let keys: StateKeys<'_> = StateKeys::default();
  let mut reader: StateReader<'_> = StateReader::new(bytes, mode, &keys).expect("a name table");
  let value: T = reader.read_whole().expect("a value");
  let notes: Vec<String> = reader.get_notes().iter().map(StateReadNote::to_string).collect();

  (value, notes)
}

/// A registry with a row in every table and every index: rows of each concern, a squad, held items, online objects,
/// teleports and a cut among them, a used character, a released id to reuse, and two levels.
fn registry() -> ObjectRegistry {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  for index in 0..8 {
    assert!(registry.insert(id(index), record(), Some(108)));
  }

  assert!(registry.insert(id(9), record(), Some(118)));
  assert!(registry.set_creature(id(0), ObjectCreature { health: 0.75 }));
  assert!(registry.set_schedule(
    id(0),
    ObjectSchedule {
      kind: ObjectScheduleKind::Creature,
      direct_control: false,
      updated: Some(1500),
    },
  ));
  assert!(registry.set_ammo(id(1), ObjectAmmo { rounds: 30 }));
  assert!(registry.set_item(id(2), ObjectItem { condition: 0.5 }));
  assert!(registry.set_weapon(
    id(2),
    ObjectWeapon {
      rounds: 12,
      ammo_type: 1,
      addon_flags: WeaponAddonKind::Scope.get_flag(),
    },
  ));
  assert!(registry.set_box(
    id(3),
    ObjectBox {
      can_take: true,
      is_closed: false,
    },
  ));
  assert!(registry.set_trader(
    id(4),
    ObjectTrader {
      profile: String::from("sim_default"),
      character: None,
      rank: Some(300),
      reputation: None,
      is_infinite_ammo: true,
    },
  ));
  assert!(registry.assign_character(
    id(4),
    ObjectCharacter {
      id: String::from("zat_b30_owl_stalker_trader"),
      rank: Some(500),
      reputation: Some(-20),
      visual: ObjectVisual::of_name("actors\\stalker_neutral\\stalker_neutral_1"),
    },
  ));
  assert!(registry.form_group(id(5), Some(id(9))));
  assert!(registry.join_group(id(5), id(6)));
  assert!(registry.join_group(id(5), id(7)));
  assert!(registry.transfer(id(2), Some(id(0)), 10));
  assert!(registry.transfer(id(1), Some(id(0)), 11));
  assert!(!registry.bring_online(id(0), 12).is_empty());

  let place: ObjectPlace = registry.get_place(id(6)).expect("a place");

  assert!(registry.teleport_to(
    id(6),
    ObjectPlace {
      position: Vec3::new(4.0, 0.5, -2.0),
      ..place
    },
    TeleportCause::Spawn,
  ));

  let created: ObjectId = registry.create(record(), Some(118)).expect("an id");

  registry.release(created);
  registry.take_lifecycle();

  registry
}

#[test]
fn reads_a_registry_back_whole_with_its_indexes_rebuilt_and_its_digest_kept() {
  let registry: ObjectRegistry = registry();
  let (read, notes): (ObjectRegistry, Vec<String>) = decode(&encode(&registry), StateReadMode::Strict);

  assert!(notes.is_empty());
  assert_eq!(read, registry);
  assert_eq!(StateHasher::hash_of(&read), StateHasher::hash_of(&registry));
  assert_eq!(read.count_on_level(108), registry.count_on_level(108));
}

/// Pins the bytes a save of a whole registry writes by their digest, so a change to how any record, table or index is
/// written shows here.
#[test]
fn writes_a_registry_as_the_save_bytes_its_digest_pins() {
  let mut hasher: StateHasher = StateHasher::default();

  hasher.write_bytes(&encode(&registry()));

  assert_eq!(hasher.get_hash(), 0x3dc2_a295_5ddb_09dd);
}

/// Digests each value through the archive's digest writing and through the hand digests it replaced the bytes of.
#[test]
fn digests_leaves_through_the_archive_as_their_hand_digests_do() {
  fn assert_same<T: Archived>(value: &T) {
    let mut written: StateHasher = StateHasher::default();

    value.write(&mut DigestWriter::new(&mut written));

    assert_eq!(written.get_hash(), StateHasher::hash_of(value));
  }

  assert_same(&7_u8);
  assert_same(&-7_i32);
  assert_same(&u64::MAX);
  assert_same(&f32::NAN);
  assert_same(&-0.0_f64);
  assert_same(&true);
  assert_same(&String::from("stalker"));
  assert_same(&Some(3_u16));
  assert_same(&None::<u16>);
  assert_same(&vec![1_u32, 2, 3]);
  assert_same(&[1.0_f32, 2.0, 3.0]);
  assert_same(&Duration::from_micros(1_500_250));
  assert_same(&Vec3::new(1.0, -2.0, 3.5));
  assert_same(&id(4));
}

#[test]
fn refuses_a_save_cut_short_or_with_bytes_after_its_value() {
  let bytes: Vec<u8> = encode(&registry());
  let keys: StateKeys<'_> = StateKeys::default();

  for cut in [1, bytes.len() / 2, bytes.len() - 1] {
    let read = StateReader::new(&bytes[..cut], StateReadMode::Tolerant, &keys)
      .and_then(|mut reader| reader.read_whole::<ObjectRegistry>());

    assert!(read.is_err(), "a save cut at {cut} of {} reads", bytes.len());
  }

  let mut longer: Vec<u8> = bytes;

  longer.push(0);

  let mut reader: StateReader<'_> = StateReader::new(&longer, StateReadMode::Tolerant, &keys).expect("a name table");

  assert!(reader.read_whole::<ObjectRegistry>().is_err());
}

#[test]
fn writes_each_name_once_however_many_rows_name_it() {
  let one: usize = encode(&vec![record()]).len();
  let two: usize = encode(&vec![record(), record()]).len();
  let mut digest: StateHasher = StateHasher::default();

  record().write(&mut DigestWriter::new(&mut digest));

  assert!(two - one < one / 2, "a second record of {one} bytes adds {}", two - one);
  assert!(DigestWriter::new(&mut digest).is_digest());
}

#[derive(ArchivedDerive)]
struct RecordsAlone {
  records: IdMap<ObjectRecord>,
}

/// A registry read tolerantly from a save holding its records alone, its allocator missing, reserves every record's
/// slot again, so the next object created never takes the slot of one that stands.
#[test]
fn reserves_every_records_slot_again_when_a_save_lacks_the_allocator() {
  let registry: ObjectRegistry = registry();
  let older: Vec<u8> = encode(&RecordsAlone {
    records: registry.get_records().clone(),
  });
  let (mut read, notes): (ObjectRegistry, Vec<String>) = decode(&older, StateReadMode::Tolerant);
  let created: ObjectId = read.create(record(), Some(108)).expect("an id");

  assert!(!notes.is_empty());
  assert!(
    registry
      .get_records()
      .iter()
      .all(|(id, _)| id.get_index() != created.get_index())
  );
  assert_eq!(
    read.count_on_level(108),
    1,
    "levels were not in the save, only the created object stands on one"
  );
}

#[test]
fn refuses_a_registry_save_without_records_even_tolerantly() {
  #[derive(ArchivedDerive)]
  struct LevelsAlone {
    levels: IdMap<u8>,
  }

  let bytes: Vec<u8> = encode(&LevelsAlone {
    levels: IdMap::default(),
  });
  let keys: StateKeys<'_> = StateKeys::default();
  let mut reader: StateReader<'_> = StateReader::new(&bytes, StateReadMode::Tolerant, &keys).expect("a name table");

  assert!(reader.read_whole::<ObjectRegistry>().is_err());
}

/// A stamp is no state: tables of the same rows write the same save and digest whatever their stamps, and read back
/// equal.
#[test]
fn writes_and_digests_a_table_the_same_whatever_its_stamp() {
  let mut map: IdMap<u32> = IdMap::default();
  let mut stamped_map: IdMap<u32> = IdMap::default();
  let mut table: ObjectTable<u32> = ObjectTable::default();
  let mut stamped_table: ObjectTable<u32> = ObjectTable::default();

  for index in [1, 4] {
    map.insert(id(index), index);
    stamped_map.insert(id(index), index);
    table.insert(id(index), index);
    stamped_table.insert(id(index), index);
  }

  stamped_map.get_mut(id(1));
  stamped_map.iter_mut().for_each(drop);
  stamped_table.get_mut(id(4));
  stamped_table.iter_mut().for_each(drop);

  assert_ne!(map.get_stamp(), stamped_map.get_stamp());
  assert_ne!(table.get_stamp(), stamped_table.get_stamp());
  assert_eq!(encode(&map), encode(&stamped_map));
  assert_eq!(encode(&table), encode(&stamped_table));
  assert_eq!(StateHasher::hash_of(&map), StateHasher::hash_of(&stamped_map));
  assert_eq!(StateHasher::hash_of(&table), StateHasher::hash_of(&stamped_table));

  let (read_map, _): (IdMap<u32>, Vec<String>) = decode(&encode(&stamped_map), StateReadMode::Strict);
  let (read_table, _): (ObjectTable<u32>, Vec<String>) = decode(&encode(&stamped_table), StateReadMode::Strict);

  assert_eq!(read_map, map);
  assert_eq!(read_table, table);
}
