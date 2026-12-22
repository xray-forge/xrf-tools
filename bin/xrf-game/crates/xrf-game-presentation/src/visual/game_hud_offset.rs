use xrf_math::glam::Vec3;

/// How far aiming or a fall has moved the first-person hands, eased toward where the weapon's hud section stands them
/// as `CWeapon::UpdateHudAdditional` eases its `m_hud_offset`: a position in metres, and turns about `x`, `y` and `z`
/// in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameHudOffset {
  pub(crate) position: Vec3,
  pub(crate) rotation: Vec3,
}

impl GameHudOffset {
  /// The share of the way left a second of `zoom_rotate_time` takes, `InterpolateOffset`'s `factor * 2.5`.
  const RATE: f32 = 2.5;

  /// Where the hands of a player off their feet are: dropped below the view.
  pub(crate) const LOWERED: Self = Self {
    position: Vec3::new(0.0, -0.4, 0.0),
    rotation: Vec3::ZERO,
  };

  /// Within this of its target, an offset lands on it (`EPS`).
  const EPSILON: f32 = 1e-7;

  /// This offset moved `step` seconds toward `target` over a weapon turning in `rotate_time` seconds, never past it.
  pub(crate) fn eased(self, target: Self, step: f32, rotate_time: f32) -> Self {
    let share: f32 = if rotate_time > 0.0 {
      (step / rotate_time * Self::RATE).clamp(0.0, 1.0)
    } else {
      1.0
    };

    Self {
      position: Self::ease(self.position, target.position, share),
      rotation: Self::ease(self.rotation, target.rotation, share),
    }
  }

  fn ease(current: Vec3, target: Vec3, share: f32) -> Vec3 {
    if current.abs_diff_eq(target, Self::EPSILON) {
      target
    } else {
      current + (target - current) * share
    }
  }
}
