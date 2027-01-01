use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::ObjectId;
use xrf_game_world::{Persistent, Store};

use crate::api::game_object_api::GameObjectApi;
use crate::binder::script_binder::ScriptBinder;
use crate::handler::handler_scope::HandlerScope;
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

  /// Subscribes object `id` to the handler `name`, which then hears the object's events until it is unsubscribed or the
  /// object is gone. A save keeps the subscription, and a second one changes nothing.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an object that does not exist, for a name no script defines, and for a handler that
  /// is called for every object.
  pub fn subscribe(&mut self, id: ObjectId, name: &str) -> XrfResult<()> {
    if self.context.objects.get_records().get(id).is_none() {
      return Err(XrfError::invalid(format!(
        "No object '{id}' to subscribe to handler '{name}'"
      )));
    }

    match self.context.hooks.find_scope(name) {
      Some(HandlerScope::Object) => {}
      Some(HandlerScope::Global) => {
        return Err(XrfError::invalid(format!(
          "Handler '{name}' is called for every object, so none is subscribed to it"
        )));
      }
      None => return Err(XrfError::invalid(format!("No script defines the handler '{name}'"))),
    }

    if !self.context.stores.is_subscribed(id, name) {
      self
        .context
        .stores
        .subscriptions
        .get_mut_or_default(id, self.context.tick)
        .handlers
        .insert(Arc::from(name));
    }

    Ok(())
  }

  /// Ends the subscription of object `id` to the handler `name`; `false` when it had none.
  pub fn unsubscribe(&mut self, id: ObjectId, name: &str) -> bool {
    self.context.stores.unsubscribe(id, name, self.context.tick)
  }
}
