/// A part of the main thread's iteration as its profiler scopes bound it, timed on its own: the platform's events taken
/// down the layers, the flow moved on, the console's answers settled, the layers' update, and their draw. The wait for
/// the events is no part: it is left out of the iteration's time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameMainPart {
  Events,
  Flow,
  Console,
  LayersUpdate,
  Draw,
}

impl GameMainPart {
  /// Every part, in the iteration's order.
  pub(crate) const ALL: [Self; 5] = [Self::Events, Self::Flow, Self::Console, Self::LayersUpdate, Self::Draw];

  /// What the readouts call it, as its profiler scope does without the thread's name.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Events => "events",
      Self::Flow => "flow",
      Self::Console => "console",
      Self::LayersUpdate => "layers update",
      Self::Draw => "draw",
    }
  }

  /// Its place in `ALL`.
  pub(crate) fn get_index(self) -> usize {
    self as usize
  }
}
