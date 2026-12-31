use std::sync::Arc;

use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_ogf::{OgfFile, OgfIkDataChunk, OgfVertexData};

use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::shape::visual_shape::VisualShape;
use crate::pack::tests::fixtures::{bones, skeleton, static_triangle_child, vector};
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_packer::VisualPacker;
use crate::pack::visual::visual_poser::VisualPoser;

fn skinned(child: OgfFile) -> VisualPackage {
  let file: OgfFile = OgfFile {
    bones: Some(bones(&[("root", ""), ("child", "root")])),
    ik_data: Some(OgfIkDataChunk {
      bones: vec![
        OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 0.0)),
        OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 1.0, 0.0)),
      ],
    }),
    ..skeleton(vec![child])
  };

  VisualPacker::pack(&file)
}

fn skinned_triangle() -> VisualPackage {
  skinned(static_triangle_child())
}

fn geometry(package: &VisualPackage) -> &VisualGeometry {
  package.description.submeshes[0]
    .geometry()
    .expect("the triangle to pack")
}

fn positions(package: &VisualPackage) -> &[[f32; 3]] {
  &package.meshes[0].as_ref().expect("the triangle to pack").positions
}

fn raised() -> VisualRestPose {
  let raised: VisualTransform = VisualTransform {
    i: vector(1.0, 0.0, 0.0),
    j: vector(0.0, 1.0, 0.0),
    k: vector(0.0, 0.0, 1.0),
    c: vector(0.0, 2.0, 0.0),
  };
  let child: VisualTransform = VisualTransform {
    c: vector(0.0, 1.0, 0.0),
    ..raised
  };

  VisualRestPose::new(vec![String::from("root"), String::from("child")], vec![raised, child])
    .expect("two transforms for two bones")
}

#[test]
fn moves_a_skinned_vertex_with_its_bone() {
  let package: VisualPackage = skinned_triangle();

  assert!(geometry(&package).is_skinned);

  let posed: VisualPackage = VisualPoser::pose(&package, Some(&raised()));
  let before: &[[f32; 3]] = positions(&package);
  let after: &[[f32; 3]] = positions(&posed);

  assert!(!geometry(&posed).is_skinned);
  assert_eq!(after.len(), before.len());

  for (moved, stored) in after.iter().zip(before) {
    assert!((moved[0] - stored[0]).abs() < 1e-6);
    assert!((moved[1] - stored[1] - 2.0).abs() < 1e-6);
    assert!((moved[2] - stored[2]).abs() < 1e-6);
  }
}

#[test]
fn stands_a_vertex_whose_links_weigh_nothing_where_it_is_stored() {
  // Summing over no bones would drop such a vertex on the origin.
  let mut child: OgfFile = static_triangle_child();

  if let Some(OgfVertexData::Skinned(vertices)) = child.geometry.as_mut().and_then(|it| it.vertices.as_mut()) {
    for vertex in vertices {
      vertex.links[0].weight = 0.0;
    }
  }

  let package: VisualPackage = skinned(child);

  assert!(
    geometry(&package).is_skinned,
    "expect the weightless links to be packed"
  );

  let posed: VisualPackage = VisualPoser::pose(&package, Some(&raised()));

  assert_eq!(positions(&posed), positions(&package));
}

#[test]
fn stands_a_visual_without_a_pose_as_stored() {
  let package: VisualPackage = skinned_triangle();
  let posed: VisualPackage = VisualPoser::pose(&package, None);

  assert_eq!(positions(&posed), positions(&package));
  assert!(!geometry(&posed).is_skinned);
}

#[test]
fn shares_the_mesh_of_a_rigid_part() {
  let package: VisualPackage = VisualPacker::pack_meshes(VisualShape::create_box(1.0, 1.0, 1.0).into());
  let posed: VisualPackage = VisualPoser::pose(&package, None);

  assert!(
    package
      .meshes
      .iter()
      .flatten()
      .zip(posed.meshes.iter().flatten())
      .all(|(stored, posed)| Arc::ptr_eq(stored, posed))
  );
}

#[test]
fn stands_a_visual_as_stored_for_a_pose_of_another_count_of_bones() {
  let package: VisualPackage = skinned_triangle();
  let short: VisualRestPose = VisualRestPose::new(vec![String::from("root")], vec![raised().transforms[0].clone()])
    .expect("one transform for one bone");
  let posed: VisualPackage = VisualPoser::pose(&package, Some(&short));

  assert_eq!(positions(&posed), positions(&package));
}
