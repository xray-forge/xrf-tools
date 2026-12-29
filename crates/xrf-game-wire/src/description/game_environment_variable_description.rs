use serde::{Deserialize, Serialize};

/// Environment variable the game reads when it starts. Its value on this machine is never part of the description.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameEnvironmentVariableDescription {
  /// Name of the variable (`RUST_LOG`).
  pub name: String,
  /// Effect of the variable.
  pub about: String,
  /// Values it takes, as text with its words in backticks.
  pub takes: String,
  /// Text of what applies when it is unset or invalid.
  pub default: String,
}
