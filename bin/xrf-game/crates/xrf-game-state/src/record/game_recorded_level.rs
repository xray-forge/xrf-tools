use serde::{Deserialize, Serialize};

/// Level a recorded level replacement entered, by its game graph name; a replay builds it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRecordedLevel {
  pub level: String,
}
