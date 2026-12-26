use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_script::CallbackKind;

use crate::script::game_object_api::GameObjectApi;
use crate::script::script_event::ScriptEvent;

/// Event callback, called with the object the event fires on.
pub(crate) type ScriptCallback = dyn Fn(&mut GameObjectApi<'_>, ObjectId, &ScriptEvent) + Send + Sync;

/// Update of a binder class (`object_binder:update`), called with its object and the tick's step.
pub(crate) type BinderUpdate = dyn Fn(&mut GameObjectApi<'_>, ObjectId, Duration) + Send + Sync;

/// Callback functions scripts set on objects, by object and kind.
///
/// They are not saved: a save keeps only which kinds are set, and a load clears the functions.
#[derive(Clone, Default)]
pub(crate) struct ScriptCallbacks {
  functions: BTreeMap<(ObjectId, CallbackKind), Arc<ScriptCallback>>,
}

impl ScriptCallbacks {
  /// Sets `object`'s callback of `kind` to `function`, or clears it for `None`.
  pub(crate) fn set(&mut self, object: ObjectId, kind: CallbackKind, function: Option<Arc<ScriptCallback>>) {
    match function {
      Some(function) => self.functions.insert((object, kind), function),
      None => self.functions.remove(&(object, kind)),
    };
  }

  /// Returns `object`'s callback of `kind`, shared so the caller can lend out the world during the call.
  pub(crate) fn get(&self, object: ObjectId, kind: CallbackKind) -> Option<Arc<ScriptCallback>> {
    self.functions.get(&(object, kind)).map(Arc::clone)
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.functions.is_empty()
  }

  /// Drops the functions of released objects.
  pub(crate) fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.functions.retain(|(object, _), _| !lifecycle.is_released(*object));
  }
}

impl Debug for ScriptCallbacks {
  /// Formats the callback kinds set on each object, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptCallbacks")
      .field("functions", &self.functions.keys().collect::<Vec<_>>())
      .finish()
  }
}
