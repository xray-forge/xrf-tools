use xrf_renderer_contract::CameraJump;

use crate::host::world_host_camera::WorldHostCamera;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_pause::WorldHostPause;

/// View of one frame from a [`crate::WorldViewProvider`]: the camera, and the host's clock, pause and camera jump.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldHostView {
  pub camera: WorldHostCamera,
  pub clock: Option<WorldHostClock>,
  /// Pause of the host, which holds the world's weather, wind, effects and sound; playing sounds fall silent in place
  /// (`pause_emitters`) and continue after it. The camera still moves. `None` while the host plays.
  pub pause: Option<WorldHostPause>,
  /// Jump of the camera since the host's last read, as the host declares it. `None` for a move, and for a host that
  /// declares no jumps, which the renderer then has to guess.
  pub jump: Option<CameraJump>,
  /// Host's number for its latest declared cut, counting from 1, and 0 before any.
  ///
  /// The renderer reports it once a frame has fully drawn it (`RenderSettleReport::settled`), so the host can wait for
  /// that very cut.
  pub cut: u64,
  /// Fade to black of the frame drawing this camera, from 0 for none to 1 for full (`CameraFrame::fade`). It is read
  /// with the camera, so a jump the host covers is never drawn uncovered.
  pub fade: f32,
}
