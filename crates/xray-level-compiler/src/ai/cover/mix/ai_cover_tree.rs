use xrf_math::{Aabb, Vector3d};

/// Quadtree of cover points that lists them in the order of xrAI's (`CQuadTree`, `xrAI/quadtree_inline.h`).
///
/// The mix sums in that order. A query prunes as the engine's does, so it can leave out a point within reach, as the
/// engine's mix does. A cell lying wholly within reach is listed without walking it.
pub(crate) struct AiCoverTree {
  center: Vector3d,
  radius: f32,
  max_depth: u32,
  /// Non-empty cells with the root first, or one empty cell when the tree has no points.
  cells: Vec<AiCoverTreeCell>,
  /// Points grouped by cell, each child's in turn and a leaf's last inserted first, as the engine lists a whole cell.
  points: Vec<AiCoverTreePoint>,
}

/// Cell of the tree, a quarter of its parent.
#[derive(Clone, Copy, Debug, Default)]
struct AiCoverTreeCell {
  /// Child cell indices, 0 for a quarter with no point.
  children: [u32; 4],
  first_point: u32,
  point_count: u32,
}

/// Point with its horizontal position.
#[derive(Clone, Copy, Debug)]
struct AiCoverTreePoint {
  point: u32,
  x: f32,
  z: f32,
}

/// Query for the points within `radius` of `position`, measured horizontally.
struct AiCoverTreeSearch<'a> {
  position: &'a Vector3d,
  radius: f32,
}

impl AiCoverTree {
  /// Margin in metres by which a cell's farthest corner must lie within reach for the cell to be listed whole.
  ///
  /// It is far above the rounding of level coordinates, so no point of such a cell would fail the test alone.
  const REACH_MARGIN: f32 = 0.01;

  /// Creates a tree of `points` over `bounds`, indexed in their order, with leaves about `min_cell_size` across, half
  /// the patch size.
  pub(crate) fn new(bounds: &Aabb, min_cell_size: f32, points: impl IntoIterator<Item = Vector3d>) -> Self {
    let radius: f32 = (bounds.max.x - bounds.min.x).max(bounds.max.z - bounds.min.z) * 0.5;
    let center: Vector3d = bounds.min.midpoint(&bounds.max);
    let depth: f32 = ((2.0 * radius / min_cell_size).ln() / 2.0f32.ln() + 0.5).floor();
    // The engine inserts at the front of a leaf's list.
    let mut points: Vec<AiCoverTreePoint> = points
      .into_iter()
      .zip(0..)
      .map(|(at, point)| AiCoverTreePoint {
        point,
        x: at.x,
        z: at.z,
      })
      .collect();

    points.reverse();

    let mut tree: Self = Self {
      center,
      radius,
      max_depth: depth.max(0.0) as u32,
      cells: Vec::new(),
      points: Vec::with_capacity(points.len()),
    };

    tree.add_cell(points, center, radius, 0);

    tree
  }

  /// Adds the cell of `points` around `center` with the cells below it, `distance` being half its width, and returns
  /// its index.
  fn add_cell(&mut self, points: Vec<AiCoverTreePoint>, center: Vector3d, distance: f32, depth: u32) -> u32 {
    let cell: usize = self.cells.len();
    let first_point: u32 = self.points.len() as u32;
    let point_count: u32 = points.len() as u32;
    let mut children: [u32; 4] = [0; 4];

    self.cells.push(AiCoverTreeCell::default());

    if depth == self.max_depth {
      self.points.extend(points);
    } else {
      let distance: f32 = distance * 0.5;
      let mut quarters: [Vec<AiCoverTreePoint>; 4] = Default::default();

      for point in points {
        quarters[Self::get_quarter(point.x, point.z, &center)].push(point);
      }

      for ((quarter, points), child) in quarters.into_iter().enumerate().zip(&mut children) {
        if !points.is_empty() {
          *child = self.add_cell(
            points,
            Self::get_middle(&center, quarter, distance),
            distance,
            depth + 1,
          );
        }
      }
    }

    self.cells[cell] = AiCoverTreeCell {
      children,
      first_point,
      point_count,
    };

    cell as u32
  }

  /// Returns the quarter around `center` that holds the point at `x` and `z` (`neighbour_index`).
  fn get_quarter(x: f32, z: f32, center: &Vector3d) -> usize {
    match (x <= center.x, z <= center.z) {
      (true, true) => 0,
      (true, false) => 1,
      (false, true) => 2,
      (false, false) => 3,
    }
  }

  /// Returns the middle of a quarter of the cell around `center`, `distance` being half the quarter's width.
  fn get_middle(center: &Vector3d, quarter: usize, distance: f32) -> Vector3d {
    Vector3d::new(
      center.x + if quarter < 2 { -distance } else { distance },
      center.y,
      center.z + if quarter & 1 == 0 { -distance } else { distance },
    )
  }

  /// Replaces `found` with the points within `radius` of `position`, measured horizontally, in the order of the
  /// engine's `nearest`.
  pub(crate) fn find_nearest(&self, position: &Vector3d, radius: f32, found: &mut Vec<u32>) {
    found.clear();
    self.visit(
      &AiCoverTreeSearch { position, radius },
      found,
      0,
      self.center,
      self.radius,
      0,
    );
  }

  /// Visits one cell of `nearest` (`xrAI/quadtree_inline.h`), its children in the engine's order.
  fn visit(
    &self,
    search: &AiCoverTreeSearch<'_>,
    found: &mut Vec<u32>,
    node: u32,
    center: Vector3d,
    distance: f32,
    depth: u32,
  ) {
    let (position, radius): (&Vector3d, f32) = (search.position, search.radius);
    let cell: &AiCoverTreeCell = &self.cells[node as usize];
    let points: &[AiCoverTreePoint] =
      &self.points[cell.first_point as usize..(cell.first_point + cell.point_count) as usize];
    let (far_x, far_z): (f32, f32) = (
      (position.x - center.x).abs() + distance + Self::REACH_MARGIN,
      (position.z - center.z).abs() + distance + Self::REACH_MARGIN,
    );

    // The engine walks the four quarters of such a cell in turn, down to each leaf, so listing it whole keeps its
    // order.
    if far_x * far_x + far_z * far_z <= radius * radius {
      found.extend(points.iter().map(|point| point.point));

      return;
    }

    if depth == self.max_depth {
      found.extend(
        points
          .iter()
          .filter(|point| {
            let (x, z) = (point.x - position.x, point.z - position.z);

            x * x + z * z <= radius * radius
          })
          .map(|point| point.point),
      );

      return;
    }

    let distance: f32 = distance * 0.5;
    let index: usize = Self::get_quarter(position.x, position.z, &center);
    let walk = |quarter: usize, found: &mut Vec<u32>| {
      let child: u32 = cell.children[quarter];

      if child != 0 {
        let middle: Vector3d = Self::get_middle(&center, quarter, distance);

        self.visit(search, found, child, middle, distance, depth + 1);
      }
    };
    // Quarters beside the position's own, across z and across x.
    let across_z: usize = index ^ 1;
    let across_x: usize = index ^ 2;
    let is_z_ahead: bool = position.z > center.z;
    let is_x_ahead: bool = position.x > center.x;
    let wants_z = |index: usize| if is_z_ahead { index & 1 == 1 } else { index & 1 == 0 };
    let wants_x = |index: usize| if is_x_ahead { index > 1 } else { index < 2 };

    if (position.z - center.z).abs() < radius {
      if (position.x - center.x).abs() < radius {
        let (dz, dx) = (position.z - center.z, position.x - center.x);

        if dz * dz + dx * dx < radius * radius {
          for quarter in 0..4 {
            walk(quarter, found);
          }

          return;
        }

        walk(index, found);

        if wants_z(index) {
          walk(across_z, found);
        }

        if wants_x(index) {
          walk(across_x, found);
        }

        return;
      }

      walk(index, found);

      if wants_z(index) {
        walk(across_z, found);
      }

      return;
    }

    walk(index, found);

    if (position.x - center.x).abs() < radius && wants_x(index) {
      walk(across_x, found);
    }
  }
}
