use xrf_game_objects::{ObjectLifecycle, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::binder::script_binder::ScriptBinder;
use crate::callback::callback_set::CallbackSet;
use crate::value::named_store::NamedStore;

/// What scripts keep per object in the game world, saved and digested: each bound object's binder, the values mods
/// keep on any object by name, and the callback kinds set on each. Rows outlive going offline, as a server object
/// keeps its script data offline, and end with the object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptStores {
  pub binders: Store<ScriptBinder>,
  pub values: Store<NamedStore>,
  pub callbacks: Store<CallbackSet>,
}

impl ScriptStores {
  /// Forgets the rows of released objects.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.binders.forget(lifecycle);
    self.values.forget(lifecycle);
    self.callbacks.forget(lifecycle);
  }
}

impl StateDigest for ScriptStores {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      binders,
      values,
      callbacks,
    } = self;

    binders.digest(hasher);
    values.digest(hasher);
    callbacks.digest(hasher);
  }
}
