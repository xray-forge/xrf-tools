/// How far a level the view holds has streamed, after a world partition cell's states: `Loaded` resident and settled
/// with no viewport showing it, `Active` shown and settled, drawn and played. A later state meets a goal of an earlier
/// one, so a level shown ready stands loaded too.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum GameLevelStreamingState {
  /// Streaming in, or shown before it stands ready.
  Loading,
  /// Kept loaded beside the level shown, every part of it resident and settled.
  Loaded,
  /// Shown, every part of it resident and settled.
  Active,
}

impl GameLevelStreamingState {
  /// Returns its name, as the status read gives it.
  pub fn get_name(&self) -> &'static str {
    match self {
      Self::Loading => "loading",
      Self::Loaded => "loaded",
      Self::Active => "active",
    }
  }
}
