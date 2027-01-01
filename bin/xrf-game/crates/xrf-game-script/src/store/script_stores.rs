use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Persistent, Store};

use crate::binder::script_binder::ScriptBinder;
use crate::callback::callback_set::CallbackSet;
use crate::value::named_store::NamedStore;

/// Script data kept for each object of the game world, saved and digested: binders, named values and the events it
/// has callbacks for.
///
/// Rows are kept while an object is offline, as a server object keeps its script data, and end with the object.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct ScriptStores {
  pub binders: Store<ScriptBinder, Persistent>,
  pub values: Store<NamedStore, Persistent>,
  pub callbacks: Store<CallbackSet, Persistent>,
}

impl ScriptStores {
  /// Removes the rows of released objects.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      binders,
      values,
      callbacks,
    } = self;

    binders.forget(lifecycle);
    values.forget(lifecycle);
    callbacks.forget(lifecycle);
  }
}
