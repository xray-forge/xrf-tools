//! Bones of a visual read as a skeleton.

use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_ogf::{OgfBone, OgfBoneIkData};
use xray_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};
use xrf_math::{Affine3d, Vector3d};
use xrf_skeleton::{Bone, BoneJoint, HitShape, JointLimit, Skeleton};

use crate::xray_skeleton_import::XraySkeletonImport;

fn bone(name: &str, parent: &str) -> OgfBone {
  OgfBone {
    name: String::from(name),
    parent: String::from(parent),
    obb: OgfSkeletonFixture::EMPTY_OBB,
  }
}

fn bind() -> OgfBoneIkData {
  OgfSkeletonFixture::render_bind(Vector3d::new(0.3, 0.2, 0.1), Vector3d::new(1.0, 2.0, 3.0))
}

fn read(bind: OgfBoneIkData) -> Bone {
  let skeleton: Skeleton = XraySkeletonImport::read(&[bone("root", "")], &[bind]).expect("a skeleton");

  skeleton.bones.into_iter().next().expect("the bone")
}

#[test]
fn hangs_each_bone_from_the_one_it_names_whatever_the_case_and_the_order() {
  let bones: [OgfBone; 4] = [
    bone("head", "SPINE"),
    bone("Spine", "root"),
    bone("root", ""),
    bone("tail", "missing"),
  ];

  assert_eq!(
    XraySkeletonImport::resolve_parents(&bones),
    [Some(1), Some(2), None, None]
  );
}

#[test]
fn refuses_records_that_do_not_pair_with_the_bones() {
  assert!(XraySkeletonImport::read(&[bone("root", "")], &[]).is_err());
}

#[test]
fn reads_the_bind_the_surface_and_the_mass() {
  let read: Bone = read(OgfBoneIkData {
    mass: 4.0,
    game_material: String::from("creatures\\human"),
    ..bind()
  });

  assert_eq!(
    read.bind,
    Affine3d::from_xyz_inverse(&Vector3d::new(0.3, 0.2, 0.1)).with_translation(Vector3d::new(1.0, 2.0, 3.0))
  );
  assert_eq!((read.surface.as_str(), read.mass), ("creatures\\human", 4.0));
}

#[test]
fn reads_the_shape_that_its_kind_selects_and_none_of_an_unknown_kind() {
  let shape = |kind: SkeletonBoneShapeKind| {
    let mut bind: OgfBoneIkData = bind();

    bind.shape.kind = kind;
    bind.shape.sphere.radius = 0.5;

    read(bind).shape
  };

  assert!(matches!(shape(SkeletonBoneShapeKind::Box), Some(HitShape::Box(_))));
  assert!(matches!(shape(SkeletonBoneShapeKind::Sphere), Some(HitShape::Sphere(sphere)) if sphere.radius == 0.5));
  assert!(matches!(
    shape(SkeletonBoneShapeKind::Cylinder),
    Some(HitShape::Cylinder(_))
  ));
  assert_eq!(shape(SkeletonBoneShapeKind::None), None);
  assert_eq!(shape(SkeletonBoneShapeKind::Unknown(62)), None);
}

#[test]
fn reads_each_flag_as_what_passes_through_the_shape() {
  let passes = |flags: u16| {
    let mut bind: OgfBoneIkData = bind();

    bind.shape.flags = flags;

    let read: Bone = read(bind);

    (read.ignores_rays, read.ignores_physics)
  };

  assert_eq!(passes(SkeletonBoneShape::NO_PICKABLE_FLAG), (true, false));
  assert_eq!(passes(SkeletonBoneShape::NO_PHYSICS_FLAG), (false, true));
  assert_eq!(passes(SkeletonBoneShape::NO_FOG_COLLIDER_FLAG), (false, false));
}

#[test]
fn reads_the_limits_that_each_kind_of_joint_takes() {
  let limit = |minimum: f32, maximum: f32| JointLimit { minimum, maximum };
  // Each negated, with the ends swapped, and the last with its greatest first.
  let stored: [(f32, f32); 3] = [(-0.5, 0.0), (-0.25, 1.0), (1.0, -1.0)];
  let joint = |kind: SkeletonJointKind| {
    let mut bind: OgfBoneIkData = bind();

    bind.joint.kind = kind;
    bind.joint.limits = stored.map(|(min, max)| SkeletonJointLimit {
      min,
      max,
      spring_factor: 0.0,
      damping_factor: 0.0,
    });

    read(bind).joint
  };

  for (kind, limits) in [
    (
      SkeletonJointKind::Joint,
      [limit(0.0, 0.5), limit(-1.0, 0.25), JointLimit::LOCKED],
    ),
    (
      SkeletonJointKind::Wheel,
      [limit(0.0, 0.5), JointLimit::LOCKED, JointLimit::FREE],
    ),
    (
      SkeletonJointKind::Slider,
      [JointLimit::LOCKED, JointLimit::LOCKED, limit(-1.0, 0.25)],
    ),
    (SkeletonJointKind::Cloth, [JointLimit::FREE; 3]),
    (SkeletonJointKind::None, [JointLimit::FREE; 3]),
  ] {
    assert_eq!(joint(kind), Some(BoneJoint { limits }), "{kind:?}");
  }

  assert_eq!(joint(SkeletonJointKind::Rigid), None);
  assert_eq!(joint(SkeletonJointKind::Unknown(7)), None);
}
