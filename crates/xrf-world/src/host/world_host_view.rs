use crate::host::world_host_camera::WorldHostCamera;
use crate::host::world_host_clock::WorldHostClock;

/// Frame view from a [`crate::WorldViewProvider`]: the camera, the game clock when the host runs the day, which the
/// viewport's weather then follows, and whether the host holds the level's sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldHostView {
  pub camera: WorldHostCamera,
  pub clock: Option<WorldHostClock>,
  /// Whether the host holds the level's sound, as a paused game does (`pause_emitters`): its schedules stand still,
  /// what plays falls silent where it stands, and both go on from there once let go.
  pub is_sound_held: bool,
}
