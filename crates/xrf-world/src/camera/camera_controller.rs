use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{CameraFrame, CameraJump, CameraJumps};

use crate::camera::camera_driver::CameraDriver;
use crate::contract::camera::world_camera::WorldCamera;
use crate::contract::camera::world_camera_command::WorldCameraCommand;
use crate::contract::camera::world_camera_pose::WorldCameraPose;
use crate::contract::camera::world_input_event::WorldInputEvent;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_pause::WorldHostPause;
use crate::host::world_view_provider::WorldViewProvider;

/// A viewport's camera: what drives it, and every jump it made since the viewport was made, which its frames carry.
///
/// The counts outlive a change of driver, which is itself a cut, so no reader takes a new driver's first frame for a
/// move from the last one's.
#[derive(Clone, Debug, Default)]
pub(crate) struct CameraController {
  pub(crate) driver: CameraDriver,
  jumps: CameraJumps,
}

impl CameraController {
  /// Applies a description; a new start or kind of camera, or a hosted camera returning to the world, is a cut.
  pub(crate) fn describe(&mut self, description: WorldCamera) {
    if self.driver.describe(description) {
      self.jumps.count(CameraJump::Cut);
    }
  }

  /// Hands the camera to the host's provider, a cut, until a description takes it back.
  pub(crate) fn set_provider(&mut self, provider: Arc<dyn WorldViewProvider>) {
    self.driver.set_provider(provider);
    self.jumps.count(CameraJump::Cut);
  }

  /// Lets go of the host's provider, the viewport's own default camera taking over with a cut; a world camera stays as
  /// it is.
  pub(crate) fn release_provider(&mut self) {
    if self.driver.release_provider() {
      self.jumps.count(CameraJump::Cut);
    }
  }

  /// Applies a command; a reset to the camera's start is a cut.
  pub(crate) fn command(&mut self, command: WorldCameraCommand) {
    if self.driver.command(command) {
      self.jumps.count(CameraJump::Cut);
    }
  }

  pub(crate) fn input(&mut self, event: &WorldInputEvent) {
    self.driver.input(event);
  }

  /// Advances the camera to `now`, `delta` after the last frame, counting the jump its host declared; `height` is the
  /// viewport height in CSS pixels.
  pub(crate) fn update(&mut self, now: Instant, delta: Duration, height: f32) {
    if let Some(jump) = self.driver.update(now, delta, height) {
      self.jumps.count(jump);
    }
  }

  /// Takes the wheel speed steps since the last call, positive for faster; only flying cameras have any.
  pub(crate) fn take_speed_steps(&mut self) -> i32 {
    self.driver.take_speed_steps()
  }

  /// Returns the game clock of a hosted camera's host; `None` for the world's own cameras.
  pub(crate) fn get_clock(&self) -> Option<WorldHostClock> {
    self.driver.get_clock()
  }

  /// Returns the pause of a hosted camera's host; the world's own cameras never pause.
  pub(crate) fn get_pause(&self) -> Option<WorldHostPause> {
    self.driver.get_pause()
  }

  pub(crate) fn get_pose(&self) -> WorldCameraPose {
    self.driver.get_pose()
  }

  /// Every jump it made since the viewport was made, the number its driver gave the latest cut, and whether its driver
  /// declares them all.
  pub(crate) fn get_jumps(&self) -> CameraJumps {
    CameraJumps {
      declared: self.driver.get_declared(),
      is_complete: self.driver.declares_jumps(),
      ..self.jumps
    }
  }

  /// Where it stands, what its lens is and the jumps it made to stand there this frame.
  pub(crate) fn get_frame(&self) -> CameraFrame {
    CameraFrame {
      jumps: self.get_jumps(),
      ..self.driver.get_frame()
    }
  }
}
