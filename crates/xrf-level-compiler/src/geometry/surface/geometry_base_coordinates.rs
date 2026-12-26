use xrf_math::{EPS, Vector2d};

use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::geometry::surface::geometry_normals::GeometryNormals;

/// Base texture coordinates of each face after the tangent-basis pass (`fill_mender_input`), which every later phase
/// reads.
///
/// A corner takes the first coordinate already registered at its split vertex within `EPS` on both axes
/// (`find_same_vertex`), so coordinates that differ by rounding become equal.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryBaseCoordinates {
  /// Coordinates of each mesh face's three corners, in face order.
  pub faces: Vec<[Vector2d; 3]>,
}

impl GeometryBaseCoordinates {
  /// Returns the base coordinates of `mesh`'s faces over the split vertices of `normals`.
  pub fn of(mesh: &GeometryMesh, normals: &GeometryNormals) -> Self {
    let mut registered: Vec<Vec<Vector2d>> = vec![Vec::new(); normals.positions.len()];
    let faces: Vec<[Vector2d; 3]> = mesh
      .faces
      .iter()
      .zip(&normals.faces)
      .map(|(face, corners)| {
        std::array::from_fn(|corner| {
          let coordinate: Vector2d = face.texture_coordinates[corner];
          let at: &mut Vec<Vector2d> = &mut registered[corners[corner] as usize];

          match at.iter().find(|held| Self::is_similar(held, &coordinate)) {
            Some(held) => *held,
            None => {
              at.push(coordinate);
              coordinate
            }
          }
        })
      })
      .collect();

    Self { faces }
  }

  /// Returns whether both axes are strictly within `EPS` (`fsimilar` at its default).
  fn is_similar(first: &Vector2d, second: &Vector2d) -> bool {
    (first.x - second.x).abs() < EPS && (first.y - second.y).abs() < EPS
  }
}
