use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Persistent, Store};

use crate::binder::script_binder::ScriptBinder;
use crate::handler::handler_scope::HandlerScope;
use crate::handler::handler_subscriptions::HandlerSubscriptions;
use crate::hooks::script_hooks::ScriptHooks;
use crate::value::named_store::NamedStore;

/// Script data kept for each object of the game world, saved and digested: binders, named values and the
/// handlers subscribed to it.
///
/// Rows are kept while an object is offline, as a server object keeps its script data, and end with the object.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct ScriptStores {
  pub binders: Store<ScriptBinder, Persistent>,
  pub values: Store<NamedStore, Persistent>,
  pub subscriptions: Store<HandlerSubscriptions, Persistent>,
}

impl ScriptStores {
  /// Removes the rows of released objects.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      binders,
      values,
      subscriptions,
    } = self;

    binders.forget(lifecycle);
    values.forget(lifecycle);
    subscriptions.forget(lifecycle);
  }

  /// Returns whether `object` is subscribed to the handler `name`.
  pub fn is_subscribed(&self, object: ObjectId, name: &str) -> bool {
    self
      .subscriptions
      .get(object)
      .is_some_and(|row| row.handlers.contains(name))
  }

  /// Returns the number of objects subscribed to the handler `name`.
  pub fn count_subscribers(&self, name: &str) -> usize {
    self
      .subscriptions
      .iter()
      .filter(|(_, row)| row.handlers.contains(name))
      .count()
  }

  /// Ends the subscriptions to handlers that `hooks` do not define for single objects, as in a save from a game with
  /// other scripts, and returns a line for each such handler.
  pub fn reconcile(&mut self, hooks: &ScriptHooks, tick: u64) -> Vec<String> {
    let unknown: Vec<(ObjectId, Arc<str>)> = self
      .subscriptions
      .iter()
      .flat_map(|(object, row)| row.handlers.iter().map(move |name| (object, Arc::clone(name))))
      .filter(|(_, name)| hooks.find_scope(name) != Some(HandlerScope::Object))
      .collect();
    let mut counts: BTreeMap<Arc<str>, usize> = BTreeMap::new();

    for (object, name) in unknown {
      self.unsubscribe(object, &name, tick);
      *counts.entry(name).or_default() += 1;
    }

    counts
      .into_iter()
      .map(|(name, count)| {
        format!("{count} subscribed objects lose the handler '{name}', which no script defines for single objects")
      })
      .collect()
  }

  /// Ends the subscription of `object` to the handler `name`; `false` when it had none.
  pub(crate) fn unsubscribe(&mut self, object: ObjectId, name: &str, tick: u64) -> bool {
    if !self.is_subscribed(object, name) {
      return false;
    }

    let is_last: bool = self.subscriptions.get_mut(object, tick).is_some_and(|mut row| {
      row.handlers.remove(name);

      row.handlers.is_empty()
    });

    if is_last {
      self.subscriptions.remove(object);
    }

    true
  }
}
