use xrf_math::glam::Vec3;

/// Offset of the first-person hands while aiming or fallen, eased as `m_hud_offset` in `CWeapon::UpdateHudAdditional`.
///
/// It is a position in metres and turns about `x`, `y` and `z` in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameHudOffset {
  pub(crate) position: Vec3,
  pub(crate) rotation: Vec3,
}

impl GameHudOffset {
  /// Easing rate, the 2.5 in `InterpolateOffset`: a step covers `step / rotate_time * RATE` of the remaining way.
  const RATE: f32 = 2.5;

  /// Offset of a player off their feet, which drops the hands below the view.
  pub(crate) const LOWERED: Self = Self {
    position: Vec3::new(0.0, -0.4, 0.0),
    rotation: Vec3::ZERO,
  };

  /// Distance to its target at which an offset snaps to it (`EPS`).
  const EPSILON: f32 = 1e-7;

  /// Returns this offset moved toward `target` by `step` seconds, for a weapon with the turn time `rotate_time` in
  /// seconds.
  ///
  /// It never passes the target.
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
