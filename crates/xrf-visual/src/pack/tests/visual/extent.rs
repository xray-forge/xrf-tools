use xrf_math::Sphere;
use xrf_ogf::fixtures::OgfSkeletonFixture;
use xrf_ogf::{OgfFile, OgfIkDataChunk};

use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::tests::fixtures::{bones, skeleton, static_triangle_child, vector};
use crate::pack::visual::visual_extent::VisualExtent;
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_packer::VisualPacker;

/// A triangle hanging from the first of two bones, both bound where the model stands.
fn skinned_triangle() -> VisualPackage {
  let bind = || OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 0.0, 0.0));
  let file: OgfFile = OgfFile {
    bones: Some(bones(&[("root", ""), ("child", "root")])),
    ik_data: Some(OgfIkDataChunk {
      bones: vec![bind(), bind()],
    }),
    ..skeleton(vec![static_triangle_child()])
  };

  VisualPacker::pack(&file)
}

/// Both bones raised by two metres.
fn raised() -> VisualRestPose {
  let transform: VisualTransform = VisualTransform {
    i: vector(1.0, 0.0, 0.0),
    j: vector(0.0, 1.0, 0.0),
    k: vector(0.0, 0.0, 1.0),
    c: vector(0.0, 2.0, 0.0),
  };

  VisualRestPose::new(
    vec![String::from("root"), String::from("child")],
    vec![transform.clone(), transform],
  )
  .expect("two transforms for two bones")
}

#[test]
fn holds_what_is_drawn_and_follows_its_pose() {
  let package: VisualPackage = skinned_triangle();
  let bound: Sphere = VisualExtent::measure(&package, None, &[]).expect("a triangle is drawn");
  let posed: Sphere = VisualExtent::measure(&package, Some(&raised()), &[]).expect("a triangle is drawn");

  assert!(bound.radius > 0.0);
  assert!((posed.radius - bound.radius).abs() < 1e-6);
  assert!((posed.center.x - bound.center.x).abs() < 1e-6);
  assert!((posed.center.y - bound.center.y - 2.0).abs() < 1e-6);
}

#[test]
fn leaves_out_what_hangs_from_a_hidden_bone() {
  let package: VisualPackage = skinned_triangle();

  assert_eq!(
    VisualExtent::measure(&package, None, &[1]),
    VisualExtent::measure(&package, None, &[]),
    "nothing hangs from the second bone"
  );
  assert_eq!(VisualExtent::measure(&package, None, &[0]), None);
}
