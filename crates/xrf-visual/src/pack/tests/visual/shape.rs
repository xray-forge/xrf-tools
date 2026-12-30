//! Tests of shapes and meshes built in code.

use xrf_math::{Affine3d, Vector3d};
use xrf_mesh::{Mesh, MeshDetailLevel, MeshSkin};
use xrf_skeleton::{Bone, Skeleton};

use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;
use crate::pack::shape::visual_shape::VisualShape;
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_packer::VisualPacker;

fn list_vectors(values: &[f32]) -> Vec<Vector3d> {
  values.as_chunks::<3>().0.iter().map(|it| Vector3d::from(*it)).collect()
}

fn list_triangles(package: &VisualPackage, geometry: &VisualGeometry) -> Vec<([Vector3d; 3], Vector3d)> {
  let positions: Vec<Vector3d> = list_vectors(&package.read_f32_section(geometry.positions));
  let normals: Vec<Vector3d> = list_vectors(&package.read_f32_section(geometry.normals));
  let indices: Vec<u16> = package.read_u16_section(geometry.indices);

  indices
    .as_chunks::<3>()
    .0
    .iter()
    .map(|triangle| {
      (
        triangle.map(|it| positions[usize::from(it)]),
        normals[usize::from(triangle[0])],
      )
    })
    .collect()
}

#[test]
fn a_box_packs_a_face_a_submesh_each_wound_to_face_out() {
  let package: VisualPackage = VisualPacker::pack_meshes(VisualShape::create_box(2.0, 1.0, 0.5).into());
  let outward: [Vector3d; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
  ]
  .map(Vector3d::from);

  assert_eq!(package.description.submeshes.len(), 6);

  for (submesh, outward) in package.description.submeshes.iter().zip(outward) {
    let geometry: &VisualGeometry = submesh.geometry().expect("expect every face to pack");

    for ([a, b, c], normal) in list_triangles(&package, geometry) {
      assert_eq!(normal, outward);
      // Counter-clockwise from outside is the front face of a packed visual.
      assert!((&b - &a).cross(&(&c - &a)).dot(&outward) > 0.0);
    }
  }
}

#[test]
fn a_sphere_runs_its_tangent_along_u_at_right_angles_to_its_normal() {
  let package: VisualPackage = VisualPacker::pack_meshes(vec![
    VisualShape::create_sphere(1.0, 16, 8).expect("16 by 8 to make a sphere"),
  ]);
  let geometry: &VisualGeometry = package.description.submeshes[0]
    .geometry()
    .expect("expect the sphere to pack");
  let normals: Vec<Vector3d> = list_vectors(&package.read_f32_section(geometry.normals));
  let tangents: Vec<Vector3d> = list_vectors(&package.read_f32_section(geometry.tangents));
  let binormals: Vec<Vector3d> = list_vectors(&package.read_f32_section(geometry.binormals));

  for ((normal, tangent), binormal) in normals.iter().zip(&tangents).zip(&binormals) {
    assert!(normal.dot(tangent).abs() < 1e-4);
    assert!(normal.dot(binormal).abs() < 1e-4);
    assert!((tangent.length() - 1.0).abs() < 1e-4);
  }

  // On the equator at `u` zero the surface faces `-x`, and a growing `u` turns it toward `+z`.
  let equator: usize = 4 * 17;

  assert!(tangents[equator].z > 0.9);
  assert!(binormals[equator].y < -0.9);
}

#[test]
fn a_mesh_without_whole_triangles_is_skipped_with_a_reason() {
  let mut mesh: Mesh = VisualShape::create_sphere(1.0, 4, 4).expect("4 by 4 to make a sphere");

  mesh.indices.pop();

  let package: VisualPackage = VisualPacker::pack_meshes(vec![mesh]);

  assert_eq!(
    package.description.submeshes[0].skipped_reason(),
    Some("Index count 71 is not a whole number of triangles")
  );
}

#[test]
fn a_mesh_whose_lists_disagree_or_whose_indices_pass_16_bits_is_skipped() {
  let whole: Mesh = VisualShape::create_sphere(1.0, 4, 4).expect("4 by 4 to make a sphere");
  let mut uneven: Mesh = whole.clone();
  let mut long: Mesh = whole;

  uneven.uvs.pop();
  long.indices[0] = 65_536;

  let package: VisualPackage = VisualPacker::pack_meshes(vec![uneven, long]);

  assert_eq!(
    package.description.submeshes[0].skipped(),
    Some((
      VisualSkipCause::Malformed,
      "Its attributes disagree on the number of vertices"
    ))
  );
  assert_eq!(
    package.description.submeshes[1].skipped(),
    Some((
      VisualSkipCause::Unsupported,
      "Names a vertex past 65535, the last a 16-bit index reaches"
    ))
  );
}

#[test]
fn derives_tangents_past_a_dropped_level_that_names_a_missing_vertex() {
  let whole: Mesh = VisualShape::create_sphere(1.0, 4, 4).expect("4 by 4 to make a sphere");
  let mut leveled: Mesh = whole.clone();
  let count: u32 = whole.indices.len() as u32;

  leveled.indices.extend([0, 1, 9_999]);
  leveled.detail_levels = vec![
    MeshDetailLevel { start: 0, count },
    MeshDetailLevel { start: count, count: 3 },
  ];

  let package: VisualPackage = VisualPacker::pack_meshes(vec![whole, leveled]);
  let [whole, leveled]: [&VisualGeometry; 2] = [0, 1].map(|index: usize| {
    package.description.submeshes[index]
      .geometry()
      .expect("the sphere packs")
  });

  assert_eq!(leveled.detail_levels, whole.detail_levels);
  assert_eq!(
    package.read_f32_section(leveled.tangents),
    package.read_f32_section(whole.tangents)
  );
}

#[test]
fn a_submesh_names_the_texture_and_shader_of_its_meshs_material() {
  let named = |material: Option<&str>| Mesh {
    material: material.map(String::from),
    ..Mesh::default()
  };
  let package: VisualPackage = VisualPacker::pack_meshes(vec![
    named(Some("act\\act_coat\\models.model")),
    named(Some("ui\\ui_logo\\")),
    named(None),
  ]);

  assert_eq!(
    package
      .description
      .submeshes
      .iter()
      .map(|it| (it.texture_name.as_deref(), it.shader_name.as_deref()))
      .collect::<Vec<_>>(),
    [
      (Some("act\\act_coat"), Some("models\\model")),
      (Some("ui\\ui_logo"), None),
      (None, None),
    ]
  );
}

#[test]
fn makes_no_sphere_of_too_few_or_too_many_segments() {
  assert!(VisualShape::create_sphere(1.0, 2, 8).is_none());
  assert!(VisualShape::create_sphere(1.0, 16, 1).is_none());
  assert!(VisualShape::create_sphere(1.0, 256, 256).is_none());
  assert!(VisualShape::create_sphere(1.0, 255, 255).is_some());
}

#[test]
fn packs_a_model_with_its_bones_and_skips_a_part_that_names_another() {
  let lid: Affine3d = Affine3d::IDENTITY.with_translation(Vector3d::new(0.0, 1.0, 2.0));
  let skeleton: Skeleton = Skeleton {
    bones: vec![Bone::new("body", None, lid), Bone::new("lid", Some(0), lid)],
  };
  let bind = |bone: u16| -> Mesh {
    let sides: Vec<Mesh> = VisualShape::create_box(2.0, 1.0, 0.5).into();
    let mut mesh: Mesh = sides[0].clone();

    mesh.skin = Some(MeshSkin {
      bones: vec![[bone, 0, 0, 0]; mesh.positions.len()],
      weights: vec![[1.0, 0.0, 0.0, 0.0]; mesh.positions.len()],
    });

    mesh
  };
  let package: VisualPackage = VisualPacker::pack_model(vec![bind(1), bind(2)], &skeleton);
  let [body, lid] = &package.description.bones[..] else {
    panic!("{:?}", package.description.bones);
  };

  assert_eq!((body.parent.as_str(), body.parent_index), ("", None));
  assert_eq!((lid.parent.as_str(), lid.parent_index), ("body", Some(0)));
  assert_eq!(
    lid.bind_transform.as_ref().map(|it| it.c),
    Some(Vector3d::new(0.0, 2.0, -4.0))
  );
  assert!(
    package.description.submeshes[0]
      .geometry()
      .is_some_and(|it| it.skin.is_some())
  );
  assert!(
    package.description.submeshes[1]
      .skipped()
      .is_some_and(|(_, reason)| reason.contains("bone 2"))
  );
}
