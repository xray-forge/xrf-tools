use serde::Serialize;

/// State of a creature off its feet or worn down by hits.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameCreatureFallState {
  /// Falling limp, until the body hardly moves.
  Falling,
  /// Alive at rest, about to get up.
  Lying,
  /// Alive at rest past its time to get up, as it has no room to stand.
  Pinned,
  /// Getting up.
  Rising,
  /// On its feet, playing a stagger motion.
  Staggering,
  /// On its feet, worn down by hits but not staggered yet.
  Worn,
  /// Dead at rest.
  Dead,
}

impl GameCreatureFallState {
  /// Every state, in the order they are counted.
  pub const ALL: [Self; 7] = [
    Self::Falling,
    Self::Lying,
    Self::Pinned,
    Self::Rising,
    Self::Staggering,
    Self::Worn,
    Self::Dead,
  ];

  /// Returns the name shown by the panel and the summary.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Falling => "falling",
      Self::Lying => "lying",
      Self::Pinned => "pinned",
      Self::Rising => "getting up",
      Self::Staggering => "staggering",
      Self::Worn => "worn",
      Self::Dead => "dead",
    }
  }
}
