use xrf_game_archive::StateHasher;
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry};

use crate::stores::online::Online;
use crate::stores::persistent::Persistent;
use crate::stores::row_mut::RowMut;
use crate::stores::store::Store;
use crate::tests::fixtures::record;

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

fn digest(store: &Store<u32, Persistent>) -> u64 {
  StateHasher::hash_of(store)
}

#[test]
fn walks_its_rows_in_id_order_whatever_order_they_were_put_in() {
  let mut store: Store<u32, Persistent> = Store::default();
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
fn walks_rows_far_apart_and_none_once_they_are_gone() {
  let mut store: Store<u32, Persistent> = Store::default();
  let list = |store: &Store<u32, Persistent>| store.iter().map(|(_, value)| *value).collect::<Vec<u32>>();

  for index in [9_000, 63, 64, 700] {
    store.insert(id(index), index, 1);
  }

  assert_eq!(list(&store), [63, 64, 700, 9_000]);

  store.remove(id(64));

  for (_, mut value) in store.iter_mut(2) {
    *value += 1;
  }

  assert_eq!(list(&store), [64, 701, 9_001]);

  for index in [63, 700, 9_000] {
    store.remove(id(index));
  }

  assert!(store.is_empty() && list(&store).is_empty());
  store.insert(id(64), 5, 3);
  assert_eq!(list(&store), [5]);
}

#[test]
fn lends_a_default_row_where_there_is_none_and_the_row_there_otherwise() {
  let mut store: Store<u32, Persistent> = Store::default();

  store.insert(id(1), 10, 4);

  assert_eq!(*store.get_mut_or_default(id(1), 6), 10);
  assert_eq!(store.get_changed_tick(id(1)), Some(4), "a row only read keeps its tick");
  assert_eq!(*store.get_mut_or_default(id(2), 6), 0);
  assert_eq!(store.get_changed_tick(id(2)), Some(6));
  assert_eq!(store.len(), 2);
}

#[test]
fn stamps_a_row_changed_only_when_its_value_is_borrowed_mutably() {
  let mut store: Store<u32, Persistent> = Store::default();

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
fn stamps_a_row_updated_if_changed_only_when_its_value_then_differs() {
  let mut store: Store<u32, Persistent> = Store::default();

  store.insert(id(1), 10, 4);

  // Written over with the value it held, and changed and changed back, the row keeps its tick.
  assert_eq!(store.update_if_changed(id(1), 6, |value| *value = 10), Some(()));
  assert_eq!(
    store.update_if_changed(id(1), 7, |value| {
      *value += 1;
      *value -= 1;
    }),
    Some(())
  );
  assert_eq!(store.get_changed_tick(id(1)), Some(4));

  // Changed, it is stamped at the tick given, and the change's answer comes back.
  assert_eq!(
    store.update_if_changed(id(1), 8, |value| std::mem::replace(value, 11)),
    Some(10)
  );
  assert_eq!(store.get(id(1)), Some(&11));
  assert_eq!(store.get_changed_tick(id(1)), Some(8));

  // A walk's rows compare alike, and an id with no row runs nothing.
  for (_, mut row) in store.iter_mut(9) {
    row.update_if_changed(|value| *value = 11);
  }

  assert_eq!(store.get_changed_tick(id(1)), Some(8));
  assert_eq!(
    store.update_if_changed(id(2), 9, |_| unreachable!("no row")),
    None::<()>
  );
}

#[test]
fn digests_rows_and_their_change_ticks_whatever_its_empty_slots() {
  let mut sparse: Store<u32, Persistent> = Store::default();
  let mut dense: Store<u32, Persistent> = Store::default();

  sparse.insert(id(40), 7, 2);
  sparse.insert(id(1), 5, 2);
  sparse.remove(id(40));
  dense.insert(id(1), 5, 2);

  assert_eq!(digest(&sparse), digest(&dense));

  dense.insert(id(1), 5, 3);

  assert_ne!(digest(&sparse), digest(&dense));
}

#[test]
fn forgets_released_rows_in_every_store_and_offline_rows_in_online_stores_alone() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut online: Store<u32, Online> = Store::default();
  let mut persistent: Store<u32, Persistent> = Store::default();
  let mut create_online = |value: u32| -> ObjectId {
    let created: ObjectId = registry.create(record(), None).expect("an id");

    registry.bring_online(created, 0);
    online.insert(created, value, 0);
    persistent.insert(created, value, 0);

    created
  };
  let released: ObjectId = create_online(1);
  let offline: ObjectId = create_online(2);
  let staying: ObjectId = create_online(3);

  registry.take_lifecycle();
  registry.release(released);
  registry.take_offline(offline);

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  online.forget(&lifecycle);
  persistent.forget(&lifecycle);

  assert_eq!(online.iter().map(|(id, _)| id).collect::<Vec<ObjectId>>(), [staying]);
  assert_eq!(
    persistent.iter().map(|(id, _)| id).collect::<Vec<ObjectId>>(),
    [offline, staying]
  );
}

#[test]
fn yields_released_rows_before_offline_ones_and_keeps_those_a_stopped_walk_did_not_reach() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut store: Store<u32, Online> = Store::default();
  let mut create_online = |value: u32| -> ObjectId {
    let created: ObjectId = registry.create(record(), None).expect("an id");

    registry.bring_online(created, 0);
    store.insert(created, value, 0);

    created
  };
  let offline: ObjectId = create_online(1);
  let released: ObjectId = create_online(2);

  registry.take_lifecycle();
  registry.release(released);
  registry.take_offline(offline);

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();
  let mut stopped: Store<u32, Online> = store.clone();

  assert_eq!(
    store.extract_forgotten(&lifecycle).collect::<Vec<(ObjectId, u32)>>(),
    [(released, 2), (offline, 1)]
  );
  assert!(store.is_empty());
  assert_eq!(stopped.extract_forgotten(&lifecycle).next(), Some((released, 2)));
  assert_eq!(stopped.iter().map(|(id, _)| id).collect::<Vec<ObjectId>>(), [offline]);
}
