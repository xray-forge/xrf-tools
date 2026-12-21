use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::AlifeHooks;
use xrf_game_death::DeathHooks;
use xrf_game_health::HealthHooks;
use xrf_game_hooks::{HookKind, HookListing};
use xrf_game_inventory::InventoryHooks;
use xrf_game_script::CallbackKind;
use xrf_game_simulation::{CharacterHooks, SimulationFunctions};
use xrf_game_sound::SoundHooks;
use xrf_game_weapons::WeaponHooks;

use crate::script::before_hit_guards::BeforeHitGuards;
use crate::script::movement_listeners::MovementListeners;
use crate::script::script_callbacks::{BinderUpdate, ScriptCallback};
use crate::script::script_function::ScriptFunction;
use crate::script::script_module::ScriptModule;

/// Every hook the game calls, as typed fields resolved once at game start: each system's own, the before-hit guards
/// scripts bind by the engine's global names, the global event callbacks by kind, and the binder classes by name. A
/// step calls the function a field holds, with no type check, and looks up by name only a bound object's binder class.
#[derive(Clone, Default)]
pub struct ResolvedHooks {
  pub alife: AlifeHooks,
  pub(crate) characters: CharacterHooks,
  pub(crate) death: DeathHooks,
  /// Condlist conditions by name, which condlists look up as they are read.
  pub(crate) functions: SimulationFunctions,
  pub(crate) health: HealthHooks,
  pub inventory: InventoryHooks,
  /// The actor's jump and landing listeners, by the engine's global names.
  pub(crate) movement: MovementListeners,
  pub(crate) sound: SoundHooks,
  pub(crate) weapons: WeaponHooks,
  pub(crate) before_hit: BeforeHitGuards,
  /// Callbacks told every object's events of a kind, in registration order.
  pub(crate) callbacks: BTreeMap<CallbackKind, Vec<Arc<ScriptCallback>>>,
  /// Binder classes' updates by class name, which each bound object's row names.
  pub(crate) binders: BTreeMap<String, Arc<BinderUpdate>>,
}

impl ResolvedHooks {
  /// Resolves `module`'s functions and callbacks over the systems' defaults: a before-hit guard or movement listener
  /// replaces the one of its global name, a binder becomes the class of its name, and a callback joins those of its
  /// kind.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a function whose name no hook of its shape has, a function of the wrong shape for
  /// its hook, and a callback whose kind name no kind has.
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

    for (kind, callback) in module.get_callbacks() {
      let kind: CallbackKind = CallbackKind::from_name(kind)
        .ok_or_else(|| XrfError::invalid(format!("No callback kind is named '{kind}'")))?;

      hooks.callbacks.entry(kind).or_default().push(Arc::clone(callback));
    }

    Ok(hooks)
  }

  /// Returns every hook with its kind and whether it holds its default, in name order, global callbacks under
  /// `callback.<kind>`.
  pub fn list(&self) -> Vec<HookListing> {
    let mut listings: Vec<HookListing> = [
      self.alife.list(),
      self.characters.list(),
      self.death.list(),
      self.functions.list(),
      self.health.list(),
      self.inventory.list(),
      self.movement.list(),
      self.sound.list(),
      self.weapons.list(),
      self.before_hit.list(),
    ]
    .concat();

    listings.extend(self.callbacks.keys().map(|kind| HookListing {
      name: format!("callback.{}", kind.get_name()),
      kind: HookKind::Event,
      is_default: false,
    }));
    listings.sort_by(|first, second| first.name.cmp(&second.name));

    listings
  }

  /// Returns whether any global callback is registered.
  pub(crate) fn has_callbacks(&self) -> bool {
    !self.callbacks.is_empty()
  }
}

impl Debug for ResolvedHooks {
  /// Formats the hooks' listings, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ResolvedHooks")
      .field("hooks", &self.list())
      .field("binders", &self.binders.keys().collect::<Vec<&String>>())
      .finish()
  }
}
