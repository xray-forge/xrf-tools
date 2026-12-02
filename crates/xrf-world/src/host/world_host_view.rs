use crate::host::world_host_camera::WorldHostCamera;
use crate::host::world_host_clock::WorldHostClock;

/// Frame view from a [`crate::WorldViewProvider`]: the camera, and the game clock when the host runs the day, which the
/// viewport's weather then follows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldHostView {
  pub camera: WorldHostCamera,
  pub clock: Option<WorldHostClock>,
}
