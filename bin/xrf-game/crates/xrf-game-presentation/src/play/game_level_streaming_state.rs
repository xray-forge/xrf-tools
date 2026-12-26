/// Streaming state of a level the view holds, after the cell states of a world partition.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum GameLevelStreamingState {
  /// Streaming in, or shown before it is ready.
  Loading,
  /// Every part resident and settled, but not shown.
  Loaded,
  /// Shown, with every part resident and settled.
  Active,
}

impl GameLevelStreamingState {
  /// Returns the name the status read reports.
  pub fn get_name(&self) -> &'static str {
    match self {
      Self::Loading => "loading",
      Self::Loaded => "loaded",
      Self::Active => "active",
    }
  }
}
