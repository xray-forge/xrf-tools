//! The spawn's values by spawn id: an object created during play finds none, even where a value carries its id.

use xrf_game_objects::ObjectRecord;

use crate::look::spawn_id_index::SpawnIdIndex;

/// A value of the spawn: its name and the spawn id it carries.
struct Packet {
  name: &'static str,
  spawn_id: u16,
}

#[test]
fn finds_no_value_for_a_created_object_even_where_one_carries_its_id() {
  let index: SpawnIdIndex<Packet> = SpawnIdIndex::new(
    [
      Packet {
        name: "crate",
        spawn_id: 5,
      },
      Packet {
        name: "stray",
        spawn_id: ObjectRecord::NO_SPAWN_ID,
      },
    ],
    |packet| packet.spawn_id,
  );

  assert_eq!(index.find(5).map(|packet| packet.name), Some("crate"));
  assert!(index.find(ObjectRecord::NO_SPAWN_ID).is_none());
  assert_eq!(index.count_unkeyed(), 1);
}
