use serde::Serialize;
use xrf_error::XrfError;

use crate::scenario::game_scenario_mismatch_cause::GameScenarioMismatchCause;

/// First difference of a scenario's second play from its first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameScenarioMismatch {
  /// Tick at which it was found.
  pub tick: u32,
  pub cause: GameScenarioMismatchCause,
  /// Fields of the state that differ, by path; empty when the play broke off.
  pub fields: Vec<String>,
  /// Reason the play broke off.
  pub error: Option<String>,
}

impl GameScenarioMismatch {
  /// Creates the mismatch of a play that broke off at `tick` with `error`.
  pub(crate) fn broken_off(tick: u32, cause: GameScenarioMismatchCause, error: &XrfError) -> Self {
    Self {
      tick,
      cause,
      fields: Vec::new(),
      error: Some(error.to_string()),
    }
  }
}
