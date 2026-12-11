use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;

/// How one part of a game spawn differs from another's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSpawnDifference {
  /// What the part holds, such as `patrols`.
  pub part: &'static str,
  /// How many of them differ, one only either spawn holds among them.
  pub count: usize,
  /// The first of them, and how it differs.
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
