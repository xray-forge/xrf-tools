use std::sync::Arc;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_game_expression::ExpressionFields;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Persistent, Store};

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_logic_context::ScriptLogicContext;
use crate::binder::script_binder::ScriptBinder;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_id::EventId;
use crate::event::emitted_event::EmittedEvent;
use crate::event::event_error::EventError;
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

  /// Emits the event `name`, which tells `fields` to all that waits for it on the next tick, or `delay` of play later.
  ///
  /// An entity that is gone counts as nothing: an optional field is then left out. One that leaves while the event
  /// waits counts so too, and an event that needs it is dropped.
  ///
  /// # Errors
  ///
  /// Refuses an event that is not declared or that nothing waits for, a field it does not have, a value of another
  /// type, a required field without a value, and more than [`EmittedEvent::MAX_WAITING`] events that wait.
  pub fn emit_event(&mut self, name: &str, fields: &ExpressionFields, delay: Duration) -> Result<(), EventError> {
    let ScriptLogicContext {
      definitions,
      event_definitions,
      emitted_events,
      ..
    } = &mut self.context.logic;
    let (event, declared): (EventId, &DeclaredEvent) = event_definitions.find_declared(name)?;
    let fields: ExpressionFields =
      declared.check_fields(fields, |entity| self.context.objects.get_records().contains(entity))?;
    // Handlers hear the game's own events from the game alone.
    let is_handled: bool = declared.native.is_none() && self.context.hooks.handles(name);

    if !is_handled && !definitions.waits_for(event) {
      return Err(EventError::NoListener {
        event: String::from(name),
        is_native: declared.native.is_some(),
      });
    }

    if emitted_events.len() >= EmittedEvent::MAX_WAITING {
      return Err(EventError::TooMany);
    }

    emitted_events.push(EmittedEvent {
      event,
      fields,
      due: self.context.effective_tick,
      delay,
    });

    Ok(())
  }

  /// Cancels the emitted events `name` about `subject` that are not told yet, or those about nobody without one.
  /// Returns how many.
  ///
  /// # Errors
  ///
  /// Refuses an event that is not declared, a subject for one that is about nobody, and none for one that always has
  /// one.
  pub fn cancel_event(&mut self, name: &str, subject: Option<ObjectId>) -> Result<usize, EventError> {
    let ScriptLogicContext {
      event_definitions,
      emitted_events,
      ..
    } = &mut self.context.logic;
    let (event, declared): (EventId, &DeclaredEvent) = event_definitions.find_declared(name)?;
    let waiting: usize = emitted_events.len();

    declared.ensure_cancelled_by(subject.is_some())?;
    emitted_events.retain(|emitted| emitted.event != event || emitted.fields.get_subject() != subject);

    Ok(waiting - emitted_events.len())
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
