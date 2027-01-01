/// Line width and label height of annotations, in map pixels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AnnotationPen {
  pub stroke: f32,
  pub label: f32,
}

impl AnnotationPen {
  /// Longer map side, in pixels, at which the sizes below apply.
  ///
  /// A larger map is viewed zoomed in, so marks grow with the square root of its size: twice as large at four times the
  /// side.
  const BASE_SIDE: f32 = 4096.0;

  /// Label height at the base side, in pixels, and its minimum on a smaller map.
  const LABEL_AT_BASE: f32 = 9.0;
  const LABEL_LEAST: f32 = 7.0;

  /// Line width at the base side, in pixels, and its minimum on a smaller map.
  const STROKE_AT_BASE: f32 = 0.6;
  const STROKE_LEAST: f32 = 0.35;

  /// Creates the pen of a map whose longer side is `long_side` pixels.
  pub(crate) fn of_size(long_side: u32) -> Self {
    let growth: f32 = (long_side as f32 / Self::BASE_SIDE).sqrt();

    Self {
      stroke: (Self::STROKE_AT_BASE * growth).max(Self::STROKE_LEAST),
      label: (Self::LABEL_AT_BASE * growth).max(Self::LABEL_LEAST),
    }
  }

  /// Returns the radius of a dot.
  pub(crate) fn get_dot_radius(self) -> f32 {
    (self.stroke * 2.5).max(1.0)
  }
}
