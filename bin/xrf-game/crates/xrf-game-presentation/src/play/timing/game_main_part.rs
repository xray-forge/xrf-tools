/// Part of a main thread iteration, with the same bounds as its profiler scope. The event wait is not a part.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameMainPart {
  Events,
  Flow,
  Console,
  LayersUpdate,
  Draw,
}

impl GameMainPart {
  /// Every part in iteration order.
  pub const ALL: [Self; 5] = [Self::Events, Self::Flow, Self::Console, Self::LayersUpdate, Self::Draw];

  /// Returns the name in the readout, which is the profiler scope's without the thread.
  pub const fn get_name(self) -> &'static str {
    match self {
      Self::Events => "events",
      Self::Flow => "flow",
      Self::Console => "console",
      Self::LayersUpdate => "layers update",
      Self::Draw => "draw",
    }
  }

  /// Returns the index in `ALL`.
  pub(crate) fn get_index(self) -> usize {
    self as usize
  }
}
