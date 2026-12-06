use xrf_game_objects::{StateDigest, StateHasher};

/// A creature's look as game state beyond where its controller faces it: the turn its weapon's recoil gave the eye, as
/// `CActor::update_camera` turns the active camera with each shot. The eye faces the controller's heading turned by
/// it, so a kick changes aim with no presentation running; presentation only smooths it between ticks. Radians of
/// pitch, positive lowering the view, and of yaw, positive turning from `+z` toward `+x`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewState {
  pub pitch: f32,
  pub yaw: f32,
}

impl ViewState {
  /// Turns the look by a kick of `pitch` and `yaw` radians.
  pub fn kick(&mut self, (pitch, yaw): (f32, f32)) {
    self.pitch += pitch;
    self.yaw += yaw;
  }

  /// The look `alpha` of the way from `self` to `next`, as presentation draws it between two ticks.
  #[must_use]
  pub fn lerp(self, next: Self, alpha: f32) -> Self {
    Self {
      pitch: self.pitch + (next.pitch - self.pitch) * alpha,
      yaw: self.yaw + (next.yaw - self.yaw) * alpha,
    }
  }
}

impl StateDigest for ViewState {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { pitch, yaw } = self;

    pitch.digest(hasher);
    yaw.digest(hasher);
  }
}
