use serde::Serialize;

/// Progress of a creature on its way to a goal.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameCreaturePathState {
  /// On its way.
  Walking,
  /// Stopped by a hit, with its way kept.
  Held,
  /// Waiting for the search of its first leg.
  Searching,
  /// Making no progress for a while, as others stand in its way.
  Blocked,
  /// At its goal, or beside the creature that stands on it.
  Arrived,
  /// No way leads to its goal.
  Failed,
}

impl GameCreaturePathState {
  /// Every state, in the order they are counted.
  pub const ALL: [Self; 6] = [
    Self::Walking,
    Self::Held,
    Self::Searching,
    Self::Blocked,
    Self::Arrived,
    Self::Failed,
  ];

  /// Returns the name shown by the panel and the summary.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Walking => "walking",
      Self::Held => "held",
      Self::Searching => "searching",
      Self::Blocked => "blocked",
      Self::Arrived => "arrived",
      Self::Failed => "failed",
    }
  }
}
