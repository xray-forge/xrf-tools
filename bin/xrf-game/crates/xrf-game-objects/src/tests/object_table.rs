use crate::id::object_id::ObjectId;
use crate::id::object_table::ObjectTable;
use crate::registry::object_lifecycle::ObjectLifecycle;
use crate::registry::object_registry::ObjectRegistry;
use crate::tests::fixtures::record;

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

#[test]
fn walks_its_rows_in_id_order_whatever_order_they_were_put_in() {
  let mut table: ObjectTable<u32> = ObjectTable::default();
  let newer: ObjectId = ObjectId::new(3, 2).expect("an id");

  for index in [7, 3, 9, 0, 5] {
    assert_eq!(table.insert(id(index), index), None);
  }

  assert_eq!(table.insert(newer, 33), None);
  // Put again, a row's value is replaced and the old one answered.
  assert_eq!(table.insert(id(9), 90), Some(9));

  assert_eq!(
    table
      .iter()
      .map(|(id, value)| (id.get_raw(), *value))
      .collect::<Vec<_>>(),
    [(0, 0), (3, 3), (newer.get_raw(), 33), (5, 5), (7, 7), (9, 90)]
  );
  assert_eq!(table.len(), 6);

  for (_, value) in table.iter_mut() {
    *value += 1;
  }

  assert_eq!(table.remove(id(3)), Some(4));
  assert_eq!(table.remove(id(3)), None);
  assert_eq!(table.get(newer), Some(&34));
  assert!(!table.contains(id(3)));
  assert_eq!(
    table.iter().map(|(id, _)| id.get_index()).collect::<Vec<_>>(),
    [0, 3, 5, 7, 9]
  );
}

#[test]
fn finds_nothing_by_an_id_of_another_generation_of_a_rows_slot() {
  let mut table: ObjectTable<&str> = ObjectTable::default();
  let older: ObjectId = id(4);
  let newer: ObjectId = ObjectId::new(4, 1).expect("an id");

  table.insert(newer, "newer");

  assert_eq!(table.get(older), None);
  assert!(table.get_mut(older).is_none());
  assert_eq!(table.remove(older), None);
  assert_eq!(table.get(newer), Some(&"newer"));
}

#[test]
fn forgets_the_rows_of_objects_taken_offline_or_released_and_keeps_those_asked() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut table: ObjectTable<u32> = ObjectTable::default();

  for index in 0..4 {
    let created: ObjectId = registry.create(record(), None).expect("an id");

    registry.bring_online(created, 0);
    table.insert(created, index);
  }

  registry.take_lifecycle();
  registry.take_offline(id(1));
  registry.release(id(2));

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  assert!(lifecycle.is_offline(id(1)) && !lifecycle.is_offline(id(2)));

  table.forget_offline(&lifecycle);
  table.forget(&lifecycle);

  assert_eq!(table.iter().map(|(id, _)| id.get_index()).collect::<Vec<_>>(), [0, 3]);

  table.retain(|_, value| *value != 3);

  assert_eq!(table.iter().map(|(id, _)| id.get_index()).collect::<Vec<_>>(), [0]);
}

#[test]
fn walks_its_own_rows_alone_over_a_registry_of_many_more_objects() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut table: ObjectTable<u32> = ObjectTable::default();

  for _ in 0..20_000 {
    registry.create(record(), None).expect("an id");
  }

  // One object in twenty, put last to first.
  for index in (0..1_000_u32).rev() {
    table.insert(id(index * 20), index);
  }

  assert_eq!(registry.get_records().len(), 20_000);
  assert_eq!(table.iter().count(), 1_000);
  assert!(
    table
      .iter()
      .zip(table.iter().skip(1))
      .all(|((before, _), (after, _))| before < after)
  );
}

#[test]
fn moves_its_stamp_on_each_change_and_each_lent_mut_and_never_on_a_read() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut table: ObjectTable<u32> = ObjectTable::default();
  let mut stamp: u64 = table.get_stamp();
  let mut assert_moved = |table: &ObjectTable<u32>, moved: bool, what: &str| {
    assert_eq!(table.get_stamp() != stamp, moved, "{what}");
    stamp = table.get_stamp();
  };

  for index in 0..4 {
    let created: ObjectId = registry.create(record(), None).expect("an id");

    registry.bring_online(created, 0);
    table.insert(created, index);
  }

  assert_moved(&table, true, "insert");
  table.get_mut(id(0));
  assert_moved(&table, true, "a lent row");
  table.iter_mut().for_each(drop);
  assert_moved(&table, true, "a lent walk");
  table.remove(id(0));
  assert_moved(&table, true, "remove");
  table.retain(|_, value| *value != 3);
  assert_moved(&table, true, "a retain dropping a row");

  registry.take_lifecycle();
  registry.release(id(1));
  registry.take_offline(id(2));

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  table.forget(&lifecycle);
  assert_moved(&table, true, "a forget dropping a row");
  table.forget_offline(&lifecycle);
  assert_moved(&table, true, "a forget dropping a row taken offline");

  table.insert(id(5), 5);
  assert_moved(&table, true, "insert");
  table.get(id(5));
  table.contains(id(5));
  table.iter().for_each(drop);
  assert_moved(&table, false, "reads");
  table.get_mut(id(6));
  table.remove(id(6));
  table.retain(|_, _| true);
  table.forget(&lifecycle);
  table.forget_offline(&ObjectLifecycle::default());
  assert_moved(&table, false, "a miss or a walk dropping nothing changes nothing");
}

#[test]
fn equals_a_table_of_the_same_rows_whatever_its_stamp() {
  let mut written: ObjectTable<u32> = ObjectTable::default();
  let mut fresh: ObjectTable<u32> = ObjectTable::default();

  written.insert(id(1), 1);
  written.insert(id(2), 2);
  written.remove(id(2));
  written.get_mut(id(1));
  fresh.insert(id(1), 1);

  assert_ne!(written.get_stamp(), fresh.get_stamp());
  assert_eq!(written, fresh);

  fresh.insert(id(1), 10);

  assert_ne!(written, fresh, "rows still count");
}
