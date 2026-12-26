use std::f32::consts::{PI, TAU};

use xrf_math::glam::Vec3;

/// Positions of a new squad's members around its point, so they never overlap: an even ring at the point's height with
/// [`Self::SPACING`] between neighbours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingFormation {
  /// Number of members on the ring.
  pub count: usize,
  // todo: drop the ring once online AI places a squad's members where they stand.
}

impl RingFormation {
  /// Distance between neighbours in metres, wider than a stalker in bind pose (about 1.8 m) or a dog.
  pub const SPACING: f32 = 2.0;

  /// Returns the engine-space offset of the member at `index` from the ring's centre, the commander first; zero for a
  /// ring of one.
  pub fn get_offset(self, index: usize) -> Vec3 {
    if self.count < 2 {
      return Vec3::ZERO;
    }

    let radius: f32 = Self::SPACING / (2.0 * (PI / self.count as f32).sin());
    let angle: f32 = TAU * index as f32 / self.count as f32;

    Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin())
  }
}
