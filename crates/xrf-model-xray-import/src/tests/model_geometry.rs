use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_visual::{VisualDrawRange, VisualMesh};

use crate::mesh::model_geometry::ModelGeometry;

#[test]
fn weighs_the_triangles_around_a_vertex_without_a_normal_by_their_area() -> XrfResult {
  let mesh: VisualMesh = VisualMesh {
    // One triangle faces +Z and one +Y, with areas of 3 to 4.
    positions: vec![
      [0.0; 3],
      [3.0, 0.0, 0.0],
      [0.0, 1.0, 0.0],
      [0.0, 0.0, 2.0],
      [2.0, 0.0, 0.0],
    ],
    normals: vec![[0.0; 3]; 5],
    uvs: vec![[0.0; 2]; 5],
    indices: vec![0, 1, 2, 0, 3, 4],
    ..VisualMesh::default()
  };
  let geometry: ModelGeometry = ModelGeometry::read(VisualDrawRange { start: 0, count: 6 }, &mesh)?;
  let shared: Vec3 = Vec3::from(geometry.vertices[0].normal);

  // The front of the written model is the other way.
  assert!(shared.abs_diff_eq(Vec3::new(0.0, 0.8, -0.6), 1e-6), "{shared}");

  Ok(())
}

#[test]
fn points_a_vertex_up_when_neither_it_nor_its_triangles_have_a_direction() -> XrfResult {
  let mesh: VisualMesh = VisualMesh {
    positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
    normals: vec![[0.0; 3], [2.0, 0.0, 0.0], [f32::NAN, 0.0, 0.0]],
    uvs: vec![[0.0; 2], [0.0; 2], [f32::NAN, 0.0]],
    indices: vec![0, 1, 2],
    ..VisualMesh::default()
  };
  let geometry: ModelGeometry = ModelGeometry::read(VisualDrawRange { start: 0, count: 3 }, &mesh)?;
  let normals: Vec<[f32; 3]> = geometry.vertices.iter().map(|it| it.normal).collect();

  assert_eq!(normals, [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
  // A vertex with two faults is one vertex.
  assert_eq!(geometry.repaired, 2);

  Ok(())
}
