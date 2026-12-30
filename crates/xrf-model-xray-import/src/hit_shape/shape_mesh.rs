use std::f32::consts::TAU;

/// Mesh of a hit shape around its own centre: positions and triangles alone, facing outwards.
///
/// Its bounds are the shape's own, whatever the number of segments, so that a reader finds the size again.
#[derive(Debug, Default)]
pub(crate) struct ShapeMesh {
  pub(crate) positions: Vec<[f32; 3]>,
  pub(crate) indices: Vec<u16>,
}

impl ShapeMesh {
  /// Points of a circle. A multiple of four puts one on each end of both axes.
  const SEGMENTS: u16 = 12;
  /// Circles of a sphere between its poles. An odd number puts one on the equator.
  const RINGS: u16 = 5;

  /// Creates a box from half its size along each axis.
  pub(crate) fn create_box([x, y, z]: [f32; 3]) -> Self {
    Self {
      positions: vec![
        [-x, -y, -z],
        [x, -y, -z],
        [x, -y, z],
        [-x, -y, z],
        [-x, y, -z],
        [x, y, -z],
        [x, y, z],
        [-x, y, z],
      ],
      indices: vec![
        0, 1, 2, 0, 2, 3, // Bottom.
        4, 6, 5, 4, 7, 6, // Top.
        0, 4, 5, 0, 5, 1, // Back.
        3, 2, 6, 3, 6, 7, // Front.
        0, 3, 7, 0, 7, 4, // Left.
        1, 5, 6, 1, 6, 2, // Right.
      ],
    }
  }

  /// Creates a sphere.
  pub(crate) fn create_sphere(radius: f32) -> Self {
    let mut mesh: Self = Self::default();
    let top: u16 = mesh.push_point([0.0, radius, 0.0]);
    let rings: Vec<u16> = (1..=Self::RINGS)
      .map(|ring| {
        let (across, up) = (TAU / 2.0 * f32::from(ring) / f32::from(Self::RINGS + 1)).sin_cos();

        mesh.push_ring(radius * across, radius * up)
      })
      .collect();
    let bottom: u16 = mesh.push_point([0.0, -radius, 0.0]);

    for pair in rings.windows(2) {
      mesh.push_band(pair[0], pair[1]);
    }

    for (near, next) in Self::list_sides() {
      mesh.indices.extend([top, rings[0] + next, rings[0] + near]);
      mesh
        .indices
        .extend([bottom, rings[rings.len() - 1] + near, rings[rings.len() - 1] + next]);
    }

    mesh
  }

  /// Creates a cylinder along Y.
  pub(crate) fn create_cylinder(radius: f32, height: f32) -> Self {
    let mut mesh: Self = Self::default();
    let top: u16 = mesh.push_ring(radius, height / 2.0);
    let bottom: u16 = mesh.push_ring(radius, height / -2.0);

    mesh.push_band(top, bottom);

    for side in 1..Self::SEGMENTS - 1 {
      mesh.indices.extend([top, top + side + 1, top + side]);
      mesh.indices.extend([bottom, bottom + side, bottom + side + 1]);
    }

    mesh
  }

  fn push_point(&mut self, position: [f32; 3]) -> u16 {
    self.positions.push(position);

    self.positions.len() as u16 - 1
  }

  /// Adds a circle about Y, and returns its first point.
  fn push_ring(&mut self, radius: f32, height: f32) -> u16 {
    let first: u16 = self.positions.len() as u16;

    for segment in 0..Self::SEGMENTS {
      let (z, x) = (TAU * f32::from(segment) / f32::from(Self::SEGMENTS)).sin_cos();

      self.push_point([radius * x, height, radius * z]);
    }

    first
  }

  /// Adds the wall between a circle and the one below it.
  fn push_band(&mut self, upper: u16, lower: u16) {
    for (near, next) in Self::list_sides() {
      self.indices.extend([upper + near, upper + next, lower + near]);
      self.indices.extend([upper + next, lower + next, lower + near]);
    }
  }

  /// Returns the two points of each side of a circle.
  fn list_sides() -> impl Iterator<Item = (u16, u16)> {
    (0..Self::SEGMENTS).map(|near| (near, (near + 1) % Self::SEGMENTS))
  }
}
