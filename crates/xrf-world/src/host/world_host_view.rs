use crate::host::world_host_camera::WorldHostCamera;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_pause::WorldHostPause;

/// Frame view from a [`crate::WorldViewProvider`]: the camera, the game clock when the host runs the day, which the
/// viewport's weather then follows, and the host's pause.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldHostView {
  pub camera: WorldHostCamera,
  pub clock: Option<WorldHostClock>,
  /// The host's pause, which holds the world the view shows: its weather, wind, effects and sound stand still, what
  /// sounds falls silent where it stands (`pause_emitters`), and all go on from there once it ends. The camera still
  /// moves as the host places it. `None` while the host plays.
  pub pause: Option<WorldHostPause>,
}
