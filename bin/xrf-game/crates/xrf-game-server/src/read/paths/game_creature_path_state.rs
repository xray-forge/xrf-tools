use serde::Serialize;

/// How a creature sent somewhere gets on.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameCreaturePathState {
  /// On its way.
  Walking,
  /// Standing off a hit, its way kept.
  Held,
  /// Waiting for its first leg to be searched.
  Searching,
  /// Not getting on for long though its way leads on, as others stand in it.
  Blocked,
  /// At its goal, or beside whoever stands on it.
  Arrived,
  /// No way leads to its goal.
  Failed,
}

impl GameCreaturePathState {
  /// Every state in the order they are counted.
  pub const ALL: [Self; 6] = [
    Self::Walking,
    Self::Held,
    Self::Searching,
    Self::Blocked,
    Self::Arrived,
    Self::Failed,
  ];

  /// Returns the word the panel and the summary say.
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
