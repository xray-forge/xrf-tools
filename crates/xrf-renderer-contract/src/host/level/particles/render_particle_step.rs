use std::time::Duration;

use xrf_math::glam::Vec3;

use crate::camera::camera_frustum::CameraFrustum;

/// Frame that a [`RenderParticleSimulation`](crate::RenderParticleSimulation) moves its particles to.
#[derive(Clone, Copy)]
pub struct RenderParticleStep<'a> {
  /// Time of the frame, as the world gave it in [`RenderSceneFrame::particle_time`](crate::RenderSceneFrame).
  pub time: Duration,
  /// Eye of the view that drives the scene, by whose distance effects that no view sees may be moved less often.
  pub eye: Vec3,
  /// Frustums of the views that draw the particles this frame.
  pub frustums: &'a [CameraFrustum],
  /// Whether the step runs on a worker of the frame's pool, so that it may spread over the pool.
  pub is_parallel: bool,
}
