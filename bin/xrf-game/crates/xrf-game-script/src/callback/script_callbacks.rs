use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectLifecycle};

use crate::api::game_object_api::GameObjectApi;
use crate::event::script_event::ScriptEvent;
use crate::event::script_event_kind::ScriptEventKind;

/// Event callback, called with the object the event fires on.
pub type ScriptCallback = dyn Fn(&mut GameObjectApi<'_>, ObjectId, &ScriptEvent) + Send + Sync;

/// Callback functions scripts set on objects, by object and kind.
///
/// They are not saved: a save keeps only which events have one, and a load clears the functions.
#[derive(Clone, Default)]
pub struct ScriptCallbacks {
  functions: BTreeMap<(ObjectId, ScriptEventKind), Arc<ScriptCallback>>,
}

impl ScriptCallbacks {
  /// Sets `object`'s callback of `kind` to `function`, or clears it for `None`.
  pub fn set(&mut self, object: ObjectId, kind: ScriptEventKind, function: Option<Arc<ScriptCallback>>) {
    match function {
      Some(function) => self.functions.insert((object, kind), function),
      None => self.functions.remove(&(object, kind)),
    };
  }

  /// Returns `object`'s callback of `kind`, shared so the caller can lend out the world during the call.
  pub(crate) fn get(&self, object: ObjectId, kind: ScriptEventKind) -> Option<Arc<ScriptCallback>> {
    self.functions.get(&(object, kind)).map(Arc::clone)
  }

  pub fn is_empty(&self) -> bool {
    self.functions.is_empty()
  }

  /// Drops the functions of released objects.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.functions.retain(|(object, _), _| !lifecycle.is_released(*object));
  }
}

impl Debug for ScriptCallbacks {
  /// Formats the events each object has callbacks for, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptCallbacks")
      .field("functions", &self.functions.keys().collect::<Vec<_>>())
      .finish()
  }
}
