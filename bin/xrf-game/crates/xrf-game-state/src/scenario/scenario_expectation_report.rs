use serde::Serialize;

use crate::scenario::scenario_timing::ScenarioTiming;

/// Answer to an expectation of a scenario.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioExpectationReport {
  pub name: String,
  pub when: ScenarioTiming,
  /// Condition as written.
  pub condition: String,
  pub is_met: bool,
  /// Tick that settled it.
  pub tick: u32,
  /// Each term of the condition with the value it read at that tick: `in_combat(guide) reads false`.
  pub terms: Vec<String>,
}
