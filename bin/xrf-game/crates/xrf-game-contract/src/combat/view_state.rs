use xrf_game_serialization::StateSerialize;

/// Turn that weapon recoil gives a creature's view, beyond its controller's heading, as `CActor::update_camera` turns
/// the active camera with each shot.
///
/// It is game state, so a kick changes the aim without presentation, which only smooths it between ticks. The angles
/// are in radians: positive pitch lowers the view, and positive yaw turns it from `+z` toward `+x`.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct ViewState {
  pub pitch: f32,
  pub yaw: f32,
}

impl ViewState {
  /// Turns the view by a kick of `pitch` and `yaw` radians.
  pub fn kick(&mut self, pitch: f32, yaw: f32) {
    self.pitch += pitch;
    self.yaw += yaw;
  }

  /// Returns the view at `alpha` of the way from `self` to `next`, for drawing between two ticks.
  #[must_use]
  pub fn lerp(self, next: Self, alpha: f32) -> Self {
    Self {
      pitch: self.pitch + (next.pitch - self.pitch) * alpha,
      yaw: self.yaw + (next.yaw - self.yaw) * alpha,
    }
  }
}
