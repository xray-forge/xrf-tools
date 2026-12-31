use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Upright body a blast may reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlastTarget {
  pub object: ObjectId,
  /// Engine space.
  pub feet: Vec3,
  /// Feet to top of head, in metres.
  pub height: f32,
  pub radius: f32,
}

impl BlastTarget {
  /// Share of the half height and the radius at which the outer traced points lie.
  const SPREAD: f32 = 0.8;

  /// Returns the middle of the body.
  pub(crate) fn get_center(&self) -> Vec3 {
    self.feet + Vec3::Y * (self.height / 2.0)
  }

  /// Returns the points a blast from `source` is traced to: the middle, near the head and the feet, and near both sides
  /// as seen from the blast.
  pub(crate) fn find_points(&self, source: Vec3) -> [Vec3; 5] {
    let center: Vec3 = self.get_center();
    let up: Vec3 = Vec3::Y * (self.height / 2.0 * Self::SPREAD);
    let side: Vec3 = (center - source).cross(Vec3::Y).normalize_or(Vec3::X) * (self.radius * Self::SPREAD);

    [center, center + up, center - up, center + side, center - side]
  }

  /// Returns whether `point` is inside the body's box.
  pub(crate) fn contains(&self, point: Vec3) -> bool {
    let offset: Vec3 = (point - self.get_center()).abs();

    offset.x <= self.radius && offset.z <= self.radius && offset.y <= self.height / 2.0
  }

  /// Returns the share of its broadest side the body shows along the unit `direction`, as the square root of the area
  /// share (`CExplosive::ExplosionEffect`).
  pub(crate) fn get_shown_share(&self, direction: Vec3) -> f32 {
    let half_height: f32 = self.height / 2.0;
    let shown: f32 = direction.with_y(0.0).length() / self.radius + direction.y.abs() / half_height;

    (shown * self.radius.min(half_height)).sqrt()
  }
}
