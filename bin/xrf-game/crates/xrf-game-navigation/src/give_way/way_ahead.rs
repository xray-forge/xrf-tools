use xrf_math::glam::Vec3;

/// The next stretch of a creature's way, and how wide the creature is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WayAhead {
  /// Where the creature stands, then where its way turns and where the stretch ends.
  pub(crate) points: Vec<Vec3>,
  pub(crate) radius: f32,
}

impl WayAhead {
  /// Whether a body of `radius` at `position` leaves `gap` metres or more to the creature all along the way.
  pub(crate) fn is_clear_of(&self, position: Vec3, radius: f32, gap: f32) -> bool {
    let reach: f32 = self.radius + radius + gap;

    self
      .points
      .windows(2)
      .all(|ends| Self::measure_to_line(position, ends[0], ends[1]) > reach)
  }

  /// Returns the distance in the level's plane from `position` to the line between `from` and `to`.
  fn measure_to_line(position: Vec3, from: Vec3, to: Vec3) -> f32 {
    let line: Vec3 = (to - from).with_y(0.0);
    let way: Vec3 = (position - from).with_y(0.0);
    let length: f32 = line.length_squared();
    let share: f32 = if length > 0.0 {
      (way.dot(line) / length).clamp(0.0, 1.0)
    } else {
      0.0
    };

    (way - line * share).length()
  }
}
