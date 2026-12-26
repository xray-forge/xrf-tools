use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_renderer_contract::{CameraFrame, CameraJump};

use crate::camera::fly_camera_controller::FlyCameraController;
use crate::camera::host_camera_controller::HostCameraController;
use crate::camera::orbit_camera_controller::OrbitCameraController;
use crate::contract::camera::world_camera::WorldCamera;
use crate::contract::camera::world_camera_command::WorldCameraCommand;
use crate::contract::camera::world_camera_pose::WorldCameraPose;
use crate::contract::camera::world_input_event::WorldInputEvent;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_pause::WorldHostPause;
use crate::host::world_view_provider::WorldViewProvider;

/// Source of a viewport camera's movement: a description and user input, or the host's provider.
#[derive(Clone, Debug)]
pub(crate) enum CameraDriver {
  Fly(FlyCameraController),
  Orbit(OrbitCameraController),
  Host(HostCameraController),
}

impl Default for CameraDriver {
  fn default() -> Self {
    Self::Fly(FlyCameraController::default())
  }
}

impl CameraDriver {
  /// Applies a description, switching the kind of controller if needed; a hosted camera returns to the world.
  ///
  /// Returns whether the camera jumped, to a new start or to another controller.
  pub(crate) fn describe(&mut self, description: WorldCamera) -> bool {
    match (self, description) {
      (Self::Fly(controller), WorldCamera::Fly { .. }) => controller.describe(description),
      (Self::Orbit(controller), WorldCamera::Orbit { .. }) => controller.describe(description),
      (this, WorldCamera::Fly { .. }) => {
        *this = Self::Fly(FlyCameraController::new(description));
        true
      }
      (this, WorldCamera::Orbit { .. }) => {
        *this = Self::Orbit(OrbitCameraController::new(description));
        true
      }
    }
  }

  /// Returns whether the driver declares every jump: always for the world's cameras, as the host says for a hosted one.
  pub(crate) fn declares_jumps(&self) -> bool {
    match self {
      Self::Fly(_) | Self::Orbit(_) => true,
      Self::Host(controller) => controller.declares_jumps(),
    }
  }

  /// Returns the host's number for the latest cut it declared; 0 for the world's own cameras.
  pub(crate) fn get_declared(&self) -> u64 {
    match self {
      Self::Fly(_) | Self::Orbit(_) => 0,
      Self::Host(controller) => controller.get_cut(),
    }
  }

  /// Hands the camera to the host's provider until a description takes it back.
  pub(crate) fn set_provider(&mut self, provider: Arc<dyn WorldViewProvider>) {
    *self = Self::Host(HostCameraController::new(provider));
  }

  /// Releases the host's provider in favour of the viewport's default camera; a world camera stays unchanged.
  ///
  /// Returns whether a provider was released.
  pub(crate) fn release_provider(&mut self) -> bool {
    let is_hosted: bool = matches!(self, Self::Host(_));

    if is_hosted {
      *self = Self::default();
    }

    is_hosted
  }

  /// Applies a command and returns whether it jumped the camera, as a reset does.
  pub(crate) fn command(&mut self, command: WorldCameraCommand) -> bool {
    match self {
      Self::Fly(controller) => controller.command(command),
      Self::Orbit(controller) => controller.command(command),
      Self::Host(_) => return false,
    }

    command == WorldCameraCommand::Reset
  }

  pub(crate) fn input(&mut self, event: &WorldInputEvent) {
    match self {
      Self::Fly(controller) => controller.input(event),
      Self::Orbit(controller) => controller.input(event),
      Self::Host(_) => {}
    }
  }

  /// Advances the camera to `now`, `delta` after the last frame; `height` is the viewport height in CSS pixels.
  ///
  /// Returns the jump the host declared since the last read; the world's own cameras never return one.
  pub(crate) fn update(&mut self, now: Instant, delta: Duration, height: f32) -> Option<CameraJump> {
    match self {
      Self::Fly(controller) => {
        controller.resize(height);
        controller.update(delta);
        None
      }
      Self::Orbit(controller) => {
        controller.resize(height);
        controller.update(delta);
        None
      }
      Self::Host(controller) => controller.update(now),
    }
  }

  /// Takes the wheel speed steps since the last call, positive for faster; only flying cameras have any.
  pub(crate) fn take_speed_steps(&mut self) -> i32 {
    match self {
      Self::Fly(controller) => controller.take_speed_steps(),
      Self::Orbit(_) | Self::Host(_) => 0,
    }
  }

  /// Returns the game clock of a hosted camera's host; `None` for the world's own cameras.
  pub(crate) fn get_clock(&self) -> Option<WorldHostClock> {
    match self {
      Self::Host(controller) => controller.get_clock(),
      Self::Fly(_) | Self::Orbit(_) => None,
    }
  }

  /// Returns the pause of a hosted camera's host; the world's own cameras never pause.
  pub(crate) fn get_pause(&self) -> Option<WorldHostPause> {
    match self {
      Self::Host(controller) => controller.get_pause(),
      Self::Fly(_) | Self::Orbit(_) => None,
    }
  }

  pub(crate) fn get_pose(&self) -> WorldCameraPose {
    match self {
      Self::Fly(controller) => controller.get_pose(),
      Self::Orbit(controller) => controller.get_pose(),
      Self::Host(controller) => controller.get_pose(),
    }
  }

  /// Returns the camera's position and lens this frame.
  pub(crate) fn get_frame(&self) -> CameraFrame {
    match self {
      Self::Fly(controller) => controller.get_frame(),
      Self::Orbit(controller) => controller.get_frame(),
      Self::Host(controller) => controller.get_frame(),
    }
  }
}
