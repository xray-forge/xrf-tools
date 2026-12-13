use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::time::Instant;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{CameraFrame, CameraJump, CameraJumps, EngineSpace};

use crate::contract::camera::world_camera_pose::WorldCameraPose;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_host_pause::WorldHostPause;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_view_provider::WorldViewProvider;

/// Camera placed by its host through a [`WorldViewProvider`], read once per frame. Input and commands do not move it; a
/// camera description takes the viewport back.
#[derive(Clone)]
pub(crate) struct HostCameraController {
  provider: Arc<dyn WorldViewProvider>,
  view: WorldHostView,
}

impl Debug for HostCameraController {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("HostCameraController")
      .field("view", &self.view)
      .finish_non_exhaustive()
  }
}

impl HostCameraController {
  pub(crate) fn new(provider: Arc<dyn WorldViewProvider>) -> Self {
    Self {
      view: provider.read(Instant::now()),
      provider,
    }
  }

  /// Whether its host declares every jump of the camera.
  pub(crate) fn declares_jumps(&self) -> bool {
    self.provider.declares_jumps()
  }

  /// Reads the view to draw at `now`, answering the jump its host declared since the last read.
  pub(crate) fn update(&mut self, now: Instant) -> Option<CameraJump> {
    self.view = self.provider.read(now);
    self.view.jump
  }

  /// Returns the host's number for the latest cut it declared, as last read.
  pub(crate) fn get_cut(&self) -> u64 {
    self.view.cut
  }

  /// Returns the host's last game clock; `None` when the host leaves the day to the viewport.
  pub(crate) fn get_clock(&self) -> Option<WorldHostClock> {
    self.view.clock
  }

  /// Returns the host's last pause; `None` while it plays.
  pub(crate) fn get_pause(&self) -> Option<WorldHostPause> {
    self.view.pause
  }

  /// Returns the position and the point one metre ahead, in renderer space.
  pub(crate) fn get_pose(&self) -> WorldCameraPose {
    let position: Vec3 = EngineSpace::mirror(self.view.camera.position);

    WorldCameraPose {
      position: position.to_array(),
      target: (position + EngineSpace::mirror(self.view.camera.forward)).to_array(),
    }
  }

  pub(crate) fn get_frame(&self) -> CameraFrame {
    let camera = self.view.camera;
    let position: Vec3 = EngineSpace::mirror(camera.position);
    let forward: Vec3 = EngineSpace::mirror(camera.forward).normalize_or(Vec3::NEG_Z);
    // The renderer's camera looks down its `-z`, `+x` to its right.
    let right: Vec3 = forward.cross(EngineSpace::mirror(camera.up)).normalize_or(Vec3::X);
    let up: Vec3 = right.cross(forward);
    let world: Mat4 = Mat4::from_cols(
      right.extend(0.0),
      up.extend(0.0),
      (-forward).extend(0.0),
      position.extend(1.0),
    );

    CameraFrame {
      position,
      view: world.inverse(),
      field_of_view: camera.field_of_view,
      near: camera.near,
      far: camera.far,
      first_person_field_of_view: camera.first_person_field_of_view,
      jumps: CameraJumps::default(),
      fade: self.view.fade,
    }
  }
}
