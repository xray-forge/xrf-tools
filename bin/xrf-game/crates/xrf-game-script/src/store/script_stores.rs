use xrf_game_archive::Archived;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_world::{Persistent, Store};

use crate::binder::script_binder::ScriptBinder;
use crate::callback::callback_set::CallbackSet;
use crate::value::named_store::NamedStore;

/// What scripts keep per object in the game world, saved and digested: each bound object's binder, the values mods
/// keep on any object by name, and the callback kinds set on each. Rows outlive going offline, as a server object
/// keeps its script data offline, and end with the object.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct ScriptStores {
  pub binders: Store<ScriptBinder, Persistent>,
  pub values: Store<NamedStore, Persistent>,
  pub callbacks: Store<CallbackSet, Persistent>,
}

impl ScriptStores {
  /// Forgets the rows of released objects.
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
