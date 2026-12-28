use xrf_math::glam::Vec2;

use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Opening a leg leads through, both ends an x and z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LegOpening {
  pub(crate) left: Vec2,
  pub(crate) right: Vec2,
  /// Polygon behind it.
  pub(crate) polygon: NavigationPolygonId,
}

impl LegOpening {
  /// Metres beside an opening that count as in it.
  const SLACK: f32 = 1e-3;

  /// Creates the opening at a single place.
  pub(crate) fn at(place: Vec2, polygon: NavigationPolygonId) -> Self {
    Self {
      left: place,
      right: place,
      polygon,
    }
  }

  /// Returns whether `place` lies in the opening.
  pub(crate) fn is_at(self, place: Vec2) -> bool {
    self.find_crossing(place, place).distance(place) <= Self::SLACK
  }

  /// Returns the place of the opening on the shortest way from `from` to `to` through it, both an x and z.
  ///
  /// It is where a straight line crosses, with `to` mirrored to the far side when both are on one, or the nearer end.
  pub(crate) fn find_crossing(self, from: Vec2, to: Vec2) -> Vec2 {
    let edge: Vec2 = self.left - self.right;
    let [near, far]: [f32; 2] = [from, to].map(|place| edge.perp_dot(place - self.right).abs());
    let [from_along, to_along]: [f32; 2] = [from, to].map(|place| edge.dot(place - self.right));
    let whole: f32 = (near + far) * edge.length_squared();
    // Without a width, or between two places in line with it, the place nearest the start will do.
    let share: f32 = if whole > 0.0 {
      (from_along * far + to_along * near) / whole
    } else {
      from_along / edge.length_squared().max(f32::MIN_POSITIVE)
    };

    self.right + edge * share.clamp(0.0, 1.0)
  }

  /// Moves the ends that are a wall's corner, the left and the right, `radius` metres in, or to the middle at most.
  pub(crate) fn narrow(self, [is_left_corner, is_right_corner]: [bool; 2], radius: f32) -> Self {
    let width: f32 = self.left.distance(self.right);
    let most: f32 = if is_left_corner && is_right_corner { 0.5 } else { 1.0 };
    // An opening is never without width, as both its ends are corners of cells.
    let share: f32 = (radius / width).min(most);

    Self {
      left: if is_left_corner {
        self.left.lerp(self.right, share)
      } else {
        self.left
      },
      right: if is_right_corner {
        self.right.lerp(self.left, share)
      } else {
        self.right
      },
      ..self
    }
  }
}
