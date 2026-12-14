//! Script stores: every row digested, values in name order, rows kept offline and forgotten on release.

use std::collections::BTreeMap;

use xrf_game_archive::StateHasher;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::binder::script_binder::ScriptBinder;
use crate::callback::callback_kind::CallbackKind;
use crate::callback::callback_set::CallbackSet;
use crate::store::script_stores::ScriptStores;
use crate::value::named_store::NamedStore;
use crate::value::script_value::ScriptValue;

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

fn stores() -> ScriptStores {
  let mut stores: ScriptStores = ScriptStores::default();
  let mut values: NamedStore = NamedStore::default();

  values.set("visits", ScriptValue::Number(3.0));
  values.set("home", ScriptValue::Vector(Vec3::new(1.0, 2.0, 3.0)));
  stores.values.insert(id(1), values, 0);
  stores.binders.insert(
    id(1),
    ScriptBinder {
      class: String::from("stalker_binder"),
      saved: vec![1, 2, 3],
    },
    0,
  );

  let mut callbacks: CallbackSet = CallbackSet::default();

  callbacks.insert(CallbackKind::Hit);
  stores.callbacks.insert(id(1), callbacks, 0);

  stores
}

#[test]
fn digests_every_row_and_each_change() {
  let base: u64 = StateHasher::hash_of(&stores());
  let digest = |change: fn(&mut ScriptStores)| {
    let mut changed: ScriptStores = stores();

    change(&mut changed);

    StateHasher::hash_of(&changed)
  };

  assert_eq!(digest(|_| {}), base);
  assert_ne!(
    digest(|stores| {
      stores.binders.insert(id(1), ScriptBinder::default(), 1);
    }),
    base
  );
  assert_ne!(
    digest(|stores| {
      if let Some(mut values) = stores.values.get_mut(id(1), 1) {
        values.set("visits", ScriptValue::Number(4.0));
      }
    }),
    base
  );
  assert_ne!(
    digest(|stores| {
      stores.callbacks.remove(id(1));
    }),
    base
  );
}

#[test]
fn reads_values_in_name_order_whatever_order_they_were_set() {
  let mut first: NamedStore = NamedStore::default();
  let mut second: NamedStore = NamedStore::default();
  let table: BTreeMap<String, ScriptValue> = BTreeMap::from([(String::from("a"), ScriptValue::Bool(true))]);

  first.set("b", ScriptValue::Id(id(4)));
  first.set("a", ScriptValue::Table(table.clone()));
  second.set("a", ScriptValue::Table(table));
  second.set("b", ScriptValue::Id(id(4)));

  assert_eq!(StateHasher::hash_of(&first), StateHasher::hash_of(&second));
  assert_eq!(
    first.iter().map(|(name, _)| name).collect::<Vec<&str>>(),
    vec!["a", "b"]
  );
}

#[test]
fn keeps_rows_offline_and_forgets_them_on_release() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let object: ObjectId = registry.create(record(), None).expect("an id");
  let mut stores: ScriptStores = ScriptStores::default();

  stores.values.insert(object, NamedStore::default(), 0);
  stores.callbacks.insert(object, CallbackSet::default(), 0);
  registry.bring_online(object, 0);
  registry.take_offline(object);
  stores.forget(&registry.take_lifecycle());

  assert!(stores.values.contains(object));

  registry.release(object);
  stores.forget(&registry.take_lifecycle());

  assert!(!stores.values.contains(object));
  assert!(!stores.callbacks.contains(object));
}

/// A stalker record at the origin, off the graphs.
fn record() -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name: String::from("stalker_0001"),
    class: ClsId::AiStlS,
    position: Vec3::ZERO,
    direction: Vec3::Z,
    game_vertex: None,
    level_vertex: None,
    story_id: None,
    spawn_id: 0,
    switching: ObjectSwitching::ByDistance,
  }
}
