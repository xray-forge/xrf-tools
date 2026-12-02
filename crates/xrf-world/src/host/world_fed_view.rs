use crate::host::world_fed_camera::WorldFedCamera;
use crate::host::world_fed_clock::WorldFedClock;

/// Frame view from a [`crate::WorldViewFeed`]: the camera, and the game clock when the host runs the day, which the
/// viewport's weather then follows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldFedView {
  pub camera: WorldFedCamera,
  pub clock: Option<WorldFedClock>,
}
