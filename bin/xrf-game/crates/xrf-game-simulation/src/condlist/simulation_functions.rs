use std::sync::Arc;

use xrf_game_hooks::HookRegistry;

use crate::condlist::simulation_info_portions::SimulationInfoPortions;

/// Condlist condition function (`=name(a:b)`, `!name(a:b)`): whether it holds for the info portions and parameters.
pub type SimulationCondition = dyn Fn(&SimulationInfoPortions, &[String]) -> bool + Send + Sync;

/// Condlist condition functions looked up by name in the hook registry, like X-Ray's `xr_conditions[name]`, so mod
/// scripts can add or replace them. None are implemented yet: unregistered conditions return false where X-Ray aborts.
/// Effects will be `xr_effects.<name>` entries once picks run them.
pub struct SimulationFunctions;

impl SimulationFunctions {
  /// Returns the hook name of condition `name` (`xr_conditions.<name>`).
  pub fn get_condition_hook(name: &str) -> String {
    format!("xr_conditions.{name}")
  }

  /// Returns condition `name` from `hooks`, if registered.
  pub fn find_condition(hooks: &HookRegistry, name: &str) -> Option<Arc<SimulationCondition>> {
    hooks.find(&Self::get_condition_hook(name))
  }
}
