use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry, StateHasher};

use crate::stores::row_mut::RowMut;
use crate::stores::store::Store;
use crate::tests::fixtures::record;

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

fn digest(store: &Store<u32>) -> u64 {
  StateHasher::hash_of(store)
}

#[test]
fn walks_its_rows_in_id_order_whatever_order_they_were_put_in() {
  let mut store: Store<u32> = Store::default();
  let newer: ObjectId = ObjectId::new(3, 2).expect("an id");

  for index in [7, 0, 9, 5] {
    assert_eq!(store.insert(id(index), index, 1), None);
  }

  assert_eq!(store.insert(newer, 33, 1), None);
  // Put again, a row's value is replaced and the old one answered.
  assert_eq!(store.insert(id(9), 90, 1), Some(9));

  assert_eq!(
    store
      .iter()
      .map(|(id, value)| (id.get_raw(), *value))
      .collect::<Vec<(u64, u32)>>(),
    [(0, 0), (newer.get_raw(), 33), (5, 5), (7, 7), (9, 90)]
  );
  assert_eq!(store.len(), 5);
  // A stale id of a slot finds nothing, nor removes the newer row.
  assert_eq!(store.get(id(3)), None);
  assert_eq!(store.remove(id(3)), None);
  assert_eq!(store.remove(newer), Some(33));
  assert_eq!(store.len(), 4);
}

#[test]
fn stamps_a_row_changed_only_when_its_value_is_borrowed_mutably() {
  let mut store: Store<u32> = Store::default();

  store.insert(id(1), 10, 4);
  store.insert(id(2), 20, 4);

  {
    let read: RowMut<'_, u32> = store.get_mut(id(1), 6).expect("a row");

    assert_eq!(*read, 10);
    assert_eq!(read.get_changed_tick(), 4);
  }

  if let Some(mut row) = store.get_mut(id(2), 7) {
    *row += 1;
  }

  assert_eq!(store.get_changed_tick(id(1)), Some(4));
  assert_eq!(store.get_changed_tick(id(2)), Some(7));
  assert_eq!(
    store
      .iter_changed_since(5)
      .map(|(id, value)| (id, *value))
      .collect::<Vec<(ObjectId, u32)>>(),
    [(id(2), 21)]
  );

  for (_, mut row) in store.iter_mut(8) {
    if *row > 15 {
      *row += 1;
    }
  }

  assert_eq!(store.get_changed_tick(id(1)), Some(4));
  assert_eq!(store.get_changed_tick(id(2)), Some(8));
}

#[test]
fn digests_rows_and_their_change_ticks_whatever_its_empty_slots() {
  let mut sparse: Store<u32> = Store::default();
  let mut dense: Store<u32> = Store::default();

  sparse.insert(id(40), 7, 2);
  sparse.insert(id(1), 5, 2);
  sparse.remove(id(40));
  dense.insert(id(1), 5, 2);

  assert_eq!(digest(&sparse), digest(&dense));

  dense.insert(id(1), 5, 3);

  assert_ne!(digest(&sparse), digest(&dense));
}

#[test]
fn forgets_the_rows_of_released_objects() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let first: ObjectId = registry.create(record(), None).expect("an id");
  let second: ObjectId = registry.create(record(), None).expect("an id");
  let mut store: Store<u32> = Store::default();

  store.insert(first, 1, 0);
  store.insert(second, 2, 0);
  registry.release(first);

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  store.forget(&lifecycle);

  assert!(!store.contains(first));
  assert_eq!(store.get(second), Some(&2));
}
