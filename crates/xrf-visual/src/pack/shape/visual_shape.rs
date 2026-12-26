use std::f32::consts::PI;

use crate::pack::visual::visual_mesh::VisualMesh;

/// Layout of a box face: the axes it runs across, runs down and faces; the signs of the first two; and its width,
/// height and the signed box size along the third.
type BoxFace = ([usize; 3], [f32; 2], [f32; 3]);

/// Builds simple shapes for previewing a texture.
pub struct VisualShape;

impl VisualShape {
  /// Creates a box around the origin, one mesh per face in the order `+x`, `-x`, `+y`, `-y`, `+z`, `-z`.
  ///
  /// The uvs of each face start at its top left corner, as X-Ray stores texture rows.
  pub fn create_box(width: f32, height: f32, depth: f32) -> [VisualMesh; 6] {
    let faces: [BoxFace; 6] = [
      ([2, 1, 0], [-1.0, -1.0], [depth, height, width]),
      ([2, 1, 0], [1.0, -1.0], [depth, height, -width]),
      ([0, 2, 1], [1.0, 1.0], [width, depth, height]),
      ([0, 2, 1], [1.0, -1.0], [width, depth, -height]),
      ([0, 1, 2], [1.0, -1.0], [width, height, depth]),
      ([0, 1, 2], [-1.0, -1.0], [width, height, -depth]),
    ];

    faces.map(
      |([across, down, out], [across_sign, down_sign], [face_width, face_height, face_depth])| {
        let mut mesh: VisualMesh = VisualMesh::default();
        let mut facing: [f32; 3] = [0.0; 3];

        facing[out] = face_depth.signum();

        for row in 0..2 {
          for column in 0..2 {
            let mut vertex: [f32; 3] = [0.0; 3];

            vertex[across] = (column as f32 - 0.5) * face_width * across_sign;
            vertex[down] = (row as f32 - 0.5) * face_height * down_sign;
            vertex[out] = face_depth / 2.0;

            mesh.positions.push(vertex);
            mesh.normals.push(facing);
            mesh.uvs.push([column as f32, row as f32]);
          }
        }

        mesh.indices = vec![0, 2, 1, 2, 3, 1];
        mesh
      },
    )
  }

  /// Creates a sphere around the origin whose uvs wrap once around and once from pole to pole.
  ///
  /// Returns `None` for fewer than 3 segments around or 2 down, or for more vertices than 16-bit indices address.
  pub fn create_sphere(radius: f32, width_segments: u16, height_segments: u16) -> Option<VisualMesh> {
    let vertices: usize = (usize::from(width_segments) + 1) * (usize::from(height_segments) + 1);

    if width_segments < 3 || height_segments < 2 || vertices > usize::from(u16::MAX) + 1 {
      return None;
    }

    let mut mesh: VisualMesh = VisualMesh::default();
    let mut grid: Vec<Vec<u16>> = Vec::with_capacity(usize::from(height_segments) + 1);
    let width: f32 = f32::from(width_segments);

    for row in 0..=height_segments {
      let v: f32 = f32::from(row) / f32::from(height_segments);
      // Uvs at the poles shift by half a segment, so each pole triangle samples the middle of its column.
      let offset: f32 = match row {
        0 => 0.5 / width,
        _ if row == height_segments => -0.5 / width,
        _ => 0.0,
      };

      grid.push(
        (0..=width_segments)
          .map(|column| {
            let u: f32 = f32::from(column) / width;
            let normal: [f32; 3] = [
              -(u * PI * 2.0).cos() * (v * PI).sin(),
              (v * PI).cos(),
              (u * PI * 2.0).sin() * (v * PI).sin(),
            ];
            let index: u16 =
              u16::try_from(mesh.positions.len()).expect("every vertex counted above fits a 16-bit index");

            mesh.positions.push(normal.map(|it| it * radius));
            mesh.normals.push(normal);
            mesh.uvs.push([u + offset, v]);

            index
          })
          .collect(),
      );
    }

    for row in 0..usize::from(height_segments) {
      for column in 0..usize::from(width_segments) {
        let (a, b, c, d) = (
          grid[row][column + 1],
          grid[row][column],
          grid[row + 1][column],
          grid[row + 1][column + 1],
        );

        if row != 0 {
          mesh.indices.extend([a, b, d]);
        }

        if row != usize::from(height_segments) - 1 {
          mesh.indices.extend([b, c, d]);
        }
      }
    }

    Some(mesh)
  }
}
