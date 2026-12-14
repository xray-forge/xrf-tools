use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_game_script::{CallbackKind, CallbackSet, NamedStore, ScriptBinder, ScriptValue};
use xrf_game_world::{Persistent, Store};

use crate::script::game_object_api::GameObjectApi;
use crate::script::script_callbacks::{BinderUpdate, ScriptCallback};

impl GameObjectApi<'_> {
  /// Returns the value object `id` keeps as `name`; `None` when it keeps none.
  pub fn get_value(&self, id: ObjectId, name: &str) -> Option<&ScriptValue> {
    self
      .world
      .stores
      .scripts
      .values
      .get(id)
      .and_then(|values| values.get(name))
  }

  /// Keeps `value` on object `id` as `name`; false for no such object.
  pub fn set_value(&mut self, id: ObjectId, name: &str, value: ScriptValue) -> bool {
    if self.world.objects.get_records().get(id).is_none() {
      return false;
    }

    let tick: u64 = self.tick;
    let values: &mut Store<NamedStore, Persistent> = &mut self.world.stores.scripts.values;

    match values.get_mut(id, tick) {
      Some(mut store) => {
        store.set(name, value);
      }
      None => {
        let mut store: NamedStore = NamedStore::default();

        store.set(name, value);
        values.insert(id, store, tick);
      }
    }

    true
  }

  /// Binds object `id` to binder class `class`, whose update runs for it each tick while it is online; false for no
  /// such object or class. A rebound object keeps the bytes its binder saved.
  pub fn bind(&mut self, id: ObjectId, class: &str) -> bool {
    let Some(update): Option<Arc<BinderUpdate>> = self.hooks.binders.get(class).map(Arc::clone) else {
      return false;
    };

    if self.world.objects.get_records().get(id).is_none() {
      return false;
    }

    let binders: &mut Store<ScriptBinder, Persistent> = &mut self.world.stores.scripts.binders;
    let saved: Vec<u8> = binders.remove(id).map(|binder| binder.saved).unwrap_or_default();

    binders.insert(
      id,
      ScriptBinder {
        class: String::from(class),
        saved,
      },
      self.tick,
    );
    self.callbacks.set_binder(id, update);

    true
  }

  /// Writes the bytes object `id`'s binder saves, as its `save` writes them at a real save; false for an object with
  /// no binder.
  pub fn set_binder_data(&mut self, id: ObjectId, saved: Vec<u8>) -> bool {
    match self.world.stores.scripts.binders.get_mut(id, self.tick) {
      Some(mut binder) => {
        binder.saved = saved;

        true
      }
      None => false,
    }
  }

  /// Sets object `id`'s callback of `kind` (`game_object:set_callback`), or clears it for `None`; false for no such
  /// object.
  pub fn set_callback(&mut self, id: ObjectId, kind: CallbackKind, callback: Option<Arc<ScriptCallback>>) -> bool {
    if self.world.objects.get_records().get(id).is_none() {
      return false;
    }

    let tick: u64 = self.tick;
    let sets: &mut Store<CallbackSet, Persistent> = &mut self.world.stores.scripts.callbacks;
    let mut set: CallbackSet = sets.get(id).copied().unwrap_or_default();

    if callback.is_some() {
      set.insert(kind);
    } else {
      set.remove(kind);
    }

    if set.is_empty() {
      sets.remove(id);
    } else {
      sets.insert(id, set, tick);
    }

    self.callbacks.set((id, kind), callback);

    true
  }
}
