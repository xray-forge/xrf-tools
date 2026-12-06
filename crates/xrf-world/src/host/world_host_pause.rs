use std::time::Duration;

/// A host's pause, as a paused game's (`Device.Pause`): the viewport's world stands still where it was, its weather,
/// wind, effects and sound, until the pause ends, and goes on from there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldHostPause {
  /// The host's own time the pause stands at. A later one moves the world on by the difference, as a step of a paused
  /// game moves it by its tick.
  pub at: Duration,
}
