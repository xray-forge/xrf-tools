use serde::Serialize;

/// What a creature off its feet, or worn down by hits, does.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameCreatureFallState {
  /// Its body falls limp, until it hardly moves.
  Falling,
  /// Alive at rest, about to get up.
  Lying,
  /// Alive at rest for longer than it need, as there is no room to stand.
  Pinned,
  /// Getting up.
  Rising,
  /// On its feet, held by a motion hits brought on.
  Staggering,
  /// On its feet, worn by hits that have yet to stagger it.
  Worn,
  /// Dead at rest.
  Dead,
}

impl GameCreatureFallState {
  /// Every state in the order they are counted.
  pub const ALL: [Self; 7] = [
    Self::Falling,
    Self::Lying,
    Self::Pinned,
    Self::Rising,
    Self::Staggering,
    Self::Worn,
    Self::Dead,
  ];

  /// Returns the word the panel and the summary say.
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
