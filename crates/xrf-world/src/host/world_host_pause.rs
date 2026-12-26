use std::time::Duration;

/// Pause of a host (`Device.Pause`), which holds a viewport's weather, wind, effects and sound in place until it ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldHostPause {
  /// Host time of the pause. A later value moves the world on by the difference, as stepping a paused game does.
  pub at: Duration,
}
