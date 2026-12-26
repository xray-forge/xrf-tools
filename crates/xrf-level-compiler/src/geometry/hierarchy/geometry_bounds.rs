use xrf_math::{Aabb, EPS_L, Vector3d};

/// Header bounds of a visual or node (`OGF_Base::CalcBounds`): its geometry's box grown by `EPS_L`, and a sphere.
///
/// The box equals xrLC's. The sphere is the smaller of the box-centred one and Ritter's; xrLC also tries two minimal
/// spheres, so its radius may be smaller. A larger sphere only culls later.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometryBounds {
  pub bounds: Aabb,
  pub center: Vector3d,
  pub radius: f32,
}

impl GeometryBounds {
  /// Returns the bounds of `points`, which must hold at least one; each pass walks a clone of the iterator.
  #[expect(
    clippy::manual_midpoint,
    reason = "`Fbox::getcenter` sums and halves in single precision, which `f32::midpoint` does not"
  )]
  pub(crate) fn of<'a>(mut points: impl Iterator<Item = &'a Vector3d> + Clone) -> Self {
    let mut min: Vector3d = points.clone().next().copied().unwrap_or(Vector3d::ZERO);
    let mut max: Vector3d = min;

    for point in points.clone() {
      min = Vector3d::new(min.x.min(point.x), min.y.min(point.y), min.z.min(point.z));
      max = Vector3d::new(max.x.max(point.x), max.y.max(point.y), max.z.max(point.z));
    }

    let bounds: Aabb = Aabb {
      min: Vector3d::new(min.x - EPS_L, min.y - EPS_L, min.z - EPS_L),
      max: Vector3d::new(max.x + EPS_L, max.y + EPS_L, max.z + EPS_L),
    };
    let box_center: Vector3d = Vector3d::new(
      (bounds.min.x + bounds.max.x) * 0.5,
      (bounds.min.y + bounds.max.y) * 0.5,
      (bounds.min.z + bounds.max.z) * 0.5,
    );
    let box_radius: f32 = points
      .clone()
      .map(|point| box_center.distance_squared(point))
      .fold(-1.0, f32::max)
      .abs()
      .sqrt();
    let ritter: Self = Self::get_ritter(points.clone(), bounds);

    if ritter.radius < box_radius && points.all(|point| ritter.center.distance(point) <= ritter.radius + EPS_L) {
      ritter
    } else {
      Self {
        bounds,
        center: box_center,
        radius: box_radius,
      }
    }
  }

  /// Returns `bounds` with Ritter's sphere.
  ///
  /// It spans the point farthest from the first and the point farthest from that one, then grows to take in each point
  /// outside it.
  #[expect(
    clippy::manual_midpoint,
    reason = "kept in the same single-precision form as the box's centre beside it"
  )]
  fn get_ritter<'a>(points: impl Iterator<Item = &'a Vector3d> + Clone, bounds: Aabb) -> Self {
    let farthest_from = |from: &Vector3d| {
      points
        .clone()
        .copied()
        .max_by(|first, second| from.distance_squared(first).total_cmp(&from.distance_squared(second)))
        .unwrap_or(*from)
    };
    let start: Vector3d = points.clone().next().copied().unwrap_or(Vector3d::ZERO);
    let first: Vector3d = farthest_from(&start);
    let second: Vector3d = farthest_from(&first);
    let mut center: Vector3d = Vector3d::new(
      (first.x + second.x) * 0.5,
      (first.y + second.y) * 0.5,
      (first.z + second.z) * 0.5,
    );
    let mut radius: f32 = first.distance(&second) * 0.5;

    for point in points {
      let distance: f32 = center.distance(point);

      if distance > radius {
        let grown: f32 = (radius + distance) * 0.5;
        let step: f32 = (distance - grown) / distance;

        center = Vector3d::new(
          center.x + (point.x - center.x) * step,
          center.y + (point.y - center.y) * step,
          center.z + (point.z - center.z) * step,
        );
        radius = grown;
      }
    }

    Self { bounds, center, radius }
  }
}
