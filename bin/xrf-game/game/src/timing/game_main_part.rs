/// Main thread iteration part, bounded like its profiler scope: events down the layers, flow, console answers, layer
/// update and draw. The event wait is not a part and is excluded from the iteration time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameMainPart {
  Events,
  Flow,
  Console,
  LayersUpdate,
  Draw,
}

impl GameMainPart {
  /// Every part in iteration order.
  pub(crate) const ALL: [Self; 5] = [Self::Events, Self::Flow, Self::Console, Self::LayersUpdate, Self::Draw];

  /// Returns the readout name, the profiler scope name without the thread.
  pub(crate) const fn get_name(self) -> &'static str {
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
