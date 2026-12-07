use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_game_hooks::{HookKind, HookListing};

use crate::condlist::simulation_info_portions::SimulationInfoPortions;

/// Condlist condition function (`=name(a:b)`, `!name(a:b)`): whether it holds for the info portions and parameters.
pub type SimulationCondition = dyn Fn(&SimulationInfoPortions, &[String]) -> bool + Send + Sync;

/// Condlist condition functions by name, like X-Ray's `xr_conditions[name]`, which mod scripts add or replace before
/// the game starts. None are implemented yet: an unknown condition returns false where X-Ray aborts. Effects will be
/// `xr_effects.<name>` entries once picks run them.
#[derive(Clone, Default)]
pub struct SimulationFunctions {
  conditions: BTreeMap<String, Arc<SimulationCondition>>,
}

impl SimulationFunctions {
  /// Sets condition `name` to `condition`, returning the one it held, for wrapping.
  pub fn set_condition(&mut self, name: &str, condition: Arc<SimulationCondition>) -> Option<Arc<SimulationCondition>> {
    self.conditions.insert(String::from(name), condition)
  }

  /// Returns condition `name`, if set.
  pub fn find_condition(&self, name: &str) -> Option<&SimulationCondition> {
    self.conditions.get(name).map(|condition| &**condition)
  }

  /// Lists every condition set, by its script name (`xr_conditions.<name>`) in name order; none is a default.
  pub fn list(&self) -> Vec<HookListing> {
    self
      .conditions
      .keys()
      .map(|name| HookListing {
        name: format!("xr_conditions.{name}"),
        kind: HookKind::Condition,
        is_default: false,
      })
      .collect()
  }
}

impl std::fmt::Debug for SimulationFunctions {
  /// Formats the condition names, without the functions.
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.debug_set().entries(self.conditions.keys()).finish()
  }
}
