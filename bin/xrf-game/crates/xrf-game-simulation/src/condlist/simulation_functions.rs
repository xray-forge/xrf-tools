use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_hooks::{HookKind, HookListing};

use crate::condlist::simulation_info_portions::SimulationInfoPortions;

/// Condition function of a condlist (`=name(a:b)`, `!name(a:b)`), which takes the info portions and its parameters.
pub type SimulationCondition = dyn Fn(&SimulationInfoPortions, &[String]) -> bool + Send + Sync;

/// Condition functions of condlists by name, X-Ray's `xr_conditions[name]`, which mod scripts add or replace before the
/// game starts.
///
/// None is implemented yet. An unknown condition returns false, where X-Ray aborts.
#[derive(Clone, Default)]
pub struct SimulationFunctions {
  conditions: BTreeMap<String, Arc<SimulationCondition>>,
}

impl SimulationFunctions {
  /// Sets condition `name` to `condition` and returns the earlier one, so it can be wrapped.
  pub fn set_condition(&mut self, name: &str, condition: Arc<SimulationCondition>) -> Option<Arc<SimulationCondition>> {
    self.conditions.insert(String::from(name), condition)
  }

  /// Returns condition `name`, if it is set.
  pub fn find_condition(&self, name: &str) -> Option<&SimulationCondition> {
    self.conditions.get(name).map(|condition| &**condition)
  }

  /// Lists every condition by its script name (`xr_conditions.<name>`), in name order. None is a default.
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
  /// Formats the names of the conditions.
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.debug_set().entries(self.conditions.keys()).finish()
  }
}
