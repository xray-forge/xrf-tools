use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::time::Duration;

use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_script::CallbackKind;

use crate::script::game_object_api::GameObjectApi;
use crate::script::script_event::ScriptEvent;

/// An event callback: told the object it fires on and the event, with the world behind the API.
pub(crate) type ScriptCallback = dyn Fn(&mut GameObjectApi<'_>, ObjectId, &ScriptEvent) + Send + Sync;

/// A binder class's update (`object_binder:update`): told its object and the tick's step.
pub(crate) type BinderUpdate = dyn Fn(&mut GameObjectApi<'_>, ObjectId, Duration) + Send + Sync;

/// The functions scripts set on objects, outside the saved state: each object's callbacks by kind and its binder's
/// update. What a save keeps of them, the kinds set and the binder class, lives in the script stores; a load sets the
/// functions again from the binder.
#[derive(Clone, Default)]
pub(crate) struct ScriptCallbacks {
  functions: BTreeMap<(ObjectId, CallbackKind), Arc<ScriptCallback>>,
  binders: BTreeMap<ObjectId, Arc<BinderUpdate>>,
}

impl ScriptCallbacks {
  /// Sets `object`'s callback of `kind` to `function`, or clears it for `None`.
  pub(crate) fn set(&mut self, (object, kind): (ObjectId, CallbackKind), function: Option<Arc<ScriptCallback>>) {
    match function {
      Some(function) => self.functions.insert((object, kind), function),
      None => self.functions.remove(&(object, kind)),
    };
  }

  /// Returns `object`'s callback of `kind`, shared so the caller may lend the world out while it calls.
  pub(crate) fn get(&self, object: ObjectId, kind: CallbackKind) -> Option<Arc<ScriptCallback>> {
    self.functions.get(&(object, kind)).map(Arc::clone)
  }

  /// Sets `object`'s binder update.
  pub(crate) fn set_binder(&mut self, object: ObjectId, update: Arc<BinderUpdate>) {
    self.binders.insert(object, update);
  }

  /// Returns every binder update with its object, in id order, shared for the same reason as `get`.
  pub(crate) fn get_binders(&self) -> Vec<(ObjectId, Arc<BinderUpdate>)> {
    self
      .binders
      .iter()
      .map(|(object, update)| (*object, Arc::clone(update)))
      .collect()
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.functions.is_empty() && self.binders.is_empty()
  }

  pub(crate) fn has_binders(&self) -> bool {
    !self.binders.is_empty()
  }

  /// Forgets the functions of released objects.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self { functions, binders } = self;

    functions.retain(|(object, _), _| !lifecycle.is_released(*object));
    binders.retain(|object, _| !lifecycle.is_released(*object));
  }
}

impl Debug for ScriptCallbacks {
  /// Formats which object holds which callback kinds and binders, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptCallbacks")
      .field("functions", &self.functions.keys().collect::<Vec<_>>())
      .field("binders", &self.binders.keys().collect::<Vec<_>>())
      .finish()
  }
}
