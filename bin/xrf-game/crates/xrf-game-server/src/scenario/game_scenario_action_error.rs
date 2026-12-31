use serde::Serialize;

/// Action of a scenario's script that the game refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameScenarioActionError {
  /// Name of the step.
  pub step: String,
  /// Tick that refused it.
  pub tick: u32,
  /// Action as written.
  pub action: String,
  pub reason: String,
}
