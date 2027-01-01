use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::{DefinitionChoice, DefinitionValue};
use xrf_game_hooks::{HookKind, HookListing};

use crate::binder::binder_update::BinderUpdate;
use crate::callback::script_callbacks::ScriptCallback;
use crate::event::script_event_kind::ScriptEventKind;
use crate::hooks::before_hit_guards::BeforeHitGuards;
use crate::hooks::movement_listeners::MovementListeners;
use crate::module::script_function::ScriptFunction;
use crate::module::script_module::ScriptModule;
use crate::store::script_stores::ScriptStores;

/// Hooks that open the game to scripts, resolved once at game start into typed fields, so a run calls them without a
/// type check. Only a bound object's binder class is looked up by name.
#[derive(Clone, Default)]
pub struct ScriptHooks {
  pub(crate) before_hit: BeforeHitGuards,
  /// Jump and landing listeners of the actor.
  pub(crate) movement: MovementListeners,
  /// Global callbacks by event, in registration order.
  pub(crate) callbacks: BTreeMap<ScriptEventKind, Vec<Arc<ScriptCallback>>>,
  /// Updates of binder classes, by class name.
  pub(crate) binders: BTreeMap<String, Arc<BinderUpdate>>,
}

impl ScriptHooks {
  /// Resolves the functions and callbacks of `module` over the defaults.
  ///
  /// A before-hit guard or movement listener replaces the one of its global name, a binder defines the class of its
  /// name, and a callback is added to those of its event.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a function's name or shape matches no hook, or a callback names an
  /// unknown event.
  pub fn resolve(module: &ScriptModule) -> XrfResult<Self> {
    let mut hooks: Self = Self::default();

    for (name, function) in module.get_functions() {
      match function {
        ScriptFunction::BeforeHit(guard) => {
          hooks
            .before_hit
            .find_by_name(name)
            .ok_or_else(|| XrfError::invalid(format!("No before-hit hook is named '{name}'")))?
            .replace(Arc::clone(guard));
        }
        ScriptFunction::Movement(listener) => {
          hooks
            .movement
            .find_by_name(name)
            .ok_or_else(|| XrfError::invalid(format!("No movement listener is named '{name}'")))?
            .replace(Arc::clone(listener));
        }
        ScriptFunction::Binder(update) => {
          hooks.binders.insert(name.clone(), Arc::clone(update));
        }
        ScriptFunction::Callback(_) if hooks.before_hit.find_by_name(name).is_some() => {
          return Err(XrfError::invalid(format!(
            "Hook '{name}' takes a before-hit guard, not a {}",
            function.get_shape()
          )));
        }
        ScriptFunction::Callback(_) => {
          return Err(XrfError::invalid(format!(
            "No hook named '{name}' takes a {}; register callbacks by kind",
            function.get_shape()
          )));
        }
      }
    }

    for (event, callback) in module.get_callbacks() {
      let kind: ScriptEventKind = ScriptEventKind::parse(event)
        .map_err(|problem| XrfError::invalid(format!("The event of a callback {problem}")))?;

      hooks.callbacks.entry(kind).or_default().push(Arc::clone(callback));
    }

    Ok(hooks)
  }

  /// Returns every hook with its kind and whether it is the default, with global callbacks as `callback.<event>`.
  pub fn list(&self) -> Vec<HookListing> {
    let mut listings: Vec<HookListing> = [self.movement.list(), self.before_hit.list()].concat();

    listings.extend(self.callbacks.keys().map(|kind| HookListing {
      name: format!("callback.{}", kind.get_name()),
      kind: HookKind::Event,
      is_default: false,
    }));

    listings
  }

  /// Returns whether a script listens to the actor's jumps or landings.
  pub fn has_movement_listeners(&self) -> bool {
    !self.movement.is_default()
  }

  /// Returns whether any global callback is registered.
  pub fn has_callbacks(&self) -> bool {
    !self.callbacks.is_empty()
  }

  /// Warns once of all binder classes that bound objects of `stores` name and no script defines, as in a save from a
  /// game with other scripts. Those objects keep their rows and are not updated.
  pub fn warn_unknown_binders(&self, stores: &ScriptStores) {
    let unknown: BTreeSet<&str> = stores
      .binders
      .iter()
      .map(|(_, binder)| binder.class.as_str())
      .filter(|class| !self.binders.contains_key(*class))
      .collect();

    if !unknown.is_empty() {
      log::warn!("Objects bound to binder classes no script defines are not updated: {unknown:?}");
    }
  }
}

impl Debug for ScriptHooks {
  /// Formats the hook listings and the binder classes, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptHooks")
      .field("hooks", &self.list())
      .field("binders", &self.binders.keys().collect::<Vec<&String>>())
      .finish()
  }
}
