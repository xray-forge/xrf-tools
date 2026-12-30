use xrf_math::glam::Vec3;

use crate::hit_shape::shape_mesh::ShapeMesh;

/// Returns half the size of a mesh along each axis, having checked that it is centred, closed and faces outwards.
fn measure(mesh: &ShapeMesh) -> Vec3 {
  let points: Vec<Vec3> = mesh.positions.iter().map(|it| Vec3::from(*it)).collect();
  let low: Vec3 = points.iter().copied().reduce(Vec3::min).expect("expect points");
  let high: Vec3 = points.iter().copied().reduce(Vec3::max).expect("expect points");
  let mut edges: Vec<(u16, u16)> = Vec::new();

  assert!((low + high).abs_diff_eq(Vec3::ZERO, 1e-6), "{low} {high}");

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let [a, b, c]: [Vec3; 3] = triangle.map(|it| points[usize::from(it)]);

    assert!((b - a).cross(c - a).dot(a + b + c) > 0.0, "{triangle:?} faces inwards");
    edges.extend([
      (triangle[0], triangle[1]),
      (triangle[1], triangle[2]),
      (triangle[2], triangle[0]),
    ]);
  }

  assert!(
    edges.iter().all(|(from, to)| edges.contains(&(*to, *from))),
    "expect every edge to have a triangle on both sides"
  );

  high
}

#[test]
fn encloses_each_shape_at_its_exact_size() {
  assert_eq!(
    measure(&ShapeMesh::create_box([0.1, 0.2, 0.3])),
    Vec3::new(0.1, 0.2, 0.3)
  );
  assert!(measure(&ShapeMesh::create_sphere(0.4)).abs_diff_eq(Vec3::splat(0.4), 1e-7));
  assert!(measure(&ShapeMesh::create_cylinder(0.1, 0.8)).abs_diff_eq(Vec3::new(0.1, 0.4, 0.1), 1e-7));
}
