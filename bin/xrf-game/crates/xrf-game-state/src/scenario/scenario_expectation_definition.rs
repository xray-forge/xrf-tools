use xrf_game_definition::Definition;
use xrf_game_expression::Condition;

use crate::scenario::scenario_timing::ScenarioTiming;

/// What must be true in a scenario.
#[derive(Debug, Definition)]
pub struct ScenarioExpectationDefinition {
  /// When the condition must hold.
  pub when: ScenarioTiming,
  /// First tick it is asked at.
  #[field(default = 1, min = 1, unit = "ticks")]
  pub from: u32,
  /// Last tick it is asked at: the scenario's last without one.
  #[field(min = 1, unit = "ticks")]
  pub tick: Option<u32>,
  /// Condition asked between two ticks. It may name the scenario's objects.
  pub r#if: Condition,
}
