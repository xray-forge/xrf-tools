use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;

/// A difference between one part of two game spawns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSpawnDifference {
  /// Name of the part, such as `patrols`.
  pub part: &'static str,
  /// Number of items that differ, including those only one spawn holds.
  pub count: usize,
  /// Description of the first differing item.
  pub example: String,
}

impl Display for GameSpawnDifference {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(
      formatter,
      "{} {} differ, such as {}",
      self.count, self.part, self.example
    )
  }
}
