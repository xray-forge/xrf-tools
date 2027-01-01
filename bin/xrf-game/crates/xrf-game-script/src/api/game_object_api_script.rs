use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_game_world::{Persistent, Store};

use crate::api::game_object_api::GameObjectApi;
use crate::binder::script_binder::ScriptBinder;
use crate::callback::callback_set::CallbackSet;
use crate::callback::script_callbacks::ScriptCallback;
use crate::event::script_event_kind::ScriptEventKind;
use crate::value::named_store::NamedStore;
use crate::value::script_value::ScriptValue;

impl GameObjectApi<'_> {
  /// Returns the value stored on object `id` as `name`, if any.
  pub fn get_value(&self, id: ObjectId, name: &str) -> Option<&ScriptValue> {
    self.context.stores.values.get(id).and_then(|values| values.get(name))
  }

  /// Stores `value` on object `id` as `name`; `false` when the object does not exist.
  pub fn set_value(&mut self, id: ObjectId, name: &str, value: ScriptValue) -> bool {
    if self.context.objects.get_records().get(id).is_none() {
      return false;
    }

    let tick: u64 = self.context.tick;
    let values: &mut Store<NamedStore, Persistent> = &mut self.context.stores.values;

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

  /// Binds object `id` to binder class `class`, whose update runs each tick while the object is online; `false` for an
  /// unknown object or class.
  ///
  /// A rebound object keeps its binder's saved bytes.
  pub fn bind(&mut self, id: ObjectId, class: &str) -> bool {
    if !self.context.hooks.binders.contains_key(class) || self.context.objects.get_records().get(id).is_none() {
      return false;
    }

    let binders: &mut Store<ScriptBinder, Persistent> = &mut self.context.stores.binders;
    let saved: Vec<u8> = binders.remove(id).map(|binder| binder.saved).unwrap_or_default();

    binders.insert(
      id,
      ScriptBinder {
        class: String::from(class),
        saved,
      },
      self.context.tick,
    );

    true
  }

  /// Sets the bytes the binder of object `id` saves; `false` without a binder.
  pub fn set_binder_data(&mut self, id: ObjectId, saved: Vec<u8>) -> bool {
    match self.context.stores.binders.get_mut(id, self.context.tick) {
      Some(mut binder) => {
        binder.saved = saved;

        true
      }
      None => false,
    }
  }

  /// Sets the callback of `kind` on object `id` (`game_object:set_callback`), or clears it for `None`; `false` when the
  /// object does not exist.
  pub fn set_callback(&mut self, id: ObjectId, kind: ScriptEventKind, callback: Option<Arc<ScriptCallback>>) -> bool {
    if self.context.objects.get_records().get(id).is_none() {
      return false;
    }

    let tick: u64 = self.context.tick;
    let sets: &mut Store<CallbackSet, Persistent> = &mut self.context.stores.callbacks;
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

    self.context.callbacks.set(id, kind, callback);

    true
  }
}
