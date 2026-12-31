use xrf_math::glam::DVec3;
use xrf_model_definition::HitShapeKind;

/// Form that a hit shape should have by its name: its kind, as large as its mesh.
pub(crate) struct HitShapeForm {
  kind: HitShapeKind,
  /// Half the size of the mesh along each axis of the shape.
  pub(crate) half: DVec3,
  /// Largest distance of a point from the middle of a sphere, or from the axis of a cylinder.
  pub(crate) radius: f64,
}

impl HitShapeForm {
  /// Largest distance of a point from where the shape has it, as a part of the shape's longest side.
  const TOLERANCE: f64 = 0.01;

  /// Measures the mesh of a shape by its `points` from the middle of it.
  pub(crate) fn measure(kind: HitShapeKind, points: &[DVec3]) -> Self {
    Self {
      kind,
      half: points.iter().fold(DVec3::ZERO, |half, it| half.max(it.abs())),
      // The bounds would not do: few of the points of a round mesh may be on an axis.
      radius: points
        .iter()
        .map(|it| Self::get_distance(kind, *it))
        .fold(0.0, f64::max),
    }
  }

  /// Returns whether the shape takes up any room. A box may be flat.
  pub(crate) fn has_size(&self) -> bool {
    match self.kind {
      HitShapeKind::Box => self.half.max_element() as f32 > 0.0,
      HitShapeKind::Sphere => self.radius as f32 > 0.0,
      HitShapeKind::Cylinder => self.radius as f32 > 0.0 && self.half.y as f32 > 0.0,
    }
  }

  /// Checks that a mesh still is the shape its name tells, by the same `points`. An error is phrased with the shape as
  /// the subject.
  pub(crate) fn check(&self, points: &[DVec3]) -> Result<(), String> {
    if points.iter().all(|it| self.is_on(*it)) {
      return Ok(());
    }

    Err(String::from(match self.kind {
      HitShapeKind::Box => "is no box any more: move, turn and scale it as an object, and leave its points alone",
      HitShapeKind::Sphere => "is no sphere any more: scale it evenly, as an object",
      HitShapeKind::Cylinder => {
        "is no cylinder along its own Y any more: scale it as an object, X and Z alike, and give a new one an even \
         number of sides"
      }
    }))
  }

  fn is_on(&self, point: DVec3) -> bool {
    match self.kind {
      HitShapeKind::Box => point
        .abs()
        .abs_diff_eq(self.half, self.half.max_element() * Self::TOLERANCE),
      HitShapeKind::Sphere => self.is_near(point.length(), self.radius),
      HitShapeKind::Cylinder => {
        let across: f64 = Self::get_distance(self.kind, point);

        // An editor may close the ends with a point in the middle.
        self.is_near(point.y.abs(), self.half.y) && (self.is_near(across, self.radius) || self.is_near(across, 0.0))
      }
    }
  }

  fn is_near(&self, first: f64, second: f64) -> bool {
    (first - second).abs() <= self.half.max_element() * Self::TOLERANCE
  }

  /// Returns the distance of a point from the axis of a cylinder, or else from the middle.
  fn get_distance(kind: HitShapeKind, point: DVec3) -> f64 {
    match kind {
      HitShapeKind::Cylinder => point.x.hypot(point.z),
      HitShapeKind::Box | HitShapeKind::Sphere => point.length(),
    }
  }
}
