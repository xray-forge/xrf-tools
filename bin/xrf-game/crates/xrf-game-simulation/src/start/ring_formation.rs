use std::f32::consts::{PI, TAU};

use xrf_math::glam::Vec3;

/// Where a new squad's members stand around the point it is created at: evenly on a ring with [`Self::SPACING`]
/// between neighbours, at the point's height, so members created together never stand inside each other.
// todo: drop the ring once online AI places a squad's members where they stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingFormation {
  /// How many members the ring holds.
  pub count: usize,
}

impl RingFormation {
  /// Spacing between ring neighbours in metres, wider than a bind-pose stalker (about 1.8 m) or a dog.
  pub const SPACING: f32 = 2.0;

  /// The engine-space offset from the ring's centre of the member at `index`, commander first; zero for a ring of one.
  pub fn get_offset(self, index: usize) -> Vec3 {
    if self.count < 2 {
      return Vec3::ZERO;
    }

    let radius: f32 = Self::SPACING / (2.0 * (PI / self.count as f32).sin());
    let angle: f32 = TAU * index as f32 / self.count as f32;

    Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin())
  }
}
