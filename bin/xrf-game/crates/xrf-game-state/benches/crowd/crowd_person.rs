use std::sync::Arc;

use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_ogf::{OgfBone, OgfBoneIkData};
use xray_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};
use xrf_math::glam::Vec3;
use xrf_math::{Obb, Vector3d};
use xrf_visual::AnimatedSkeleton;

/// Bone of [`CrowdPerson`], unrotated, with a box around its middle.
struct PersonBone {
  name: String,
  parent: String,
  /// Offset from the parent bone.
  position: Vector3d,
  /// Offset of the box's middle from the bone.
  center: Vector3d,
  half_extents: Vector3d,
  mass: f32,
}

/// Person of 80 kg and 1.8 m with a ragdoll of 11 jointed boxes, as many as a shipped stalker.
pub(crate) struct CrowdPerson;

impl CrowdPerson {
  /// Limit of each joint either way about each axis, in radians.
  const BEND: f32 = 0.7;

  pub(crate) fn render() -> Arc<AnimatedSkeleton> {
    let bones: Vec<PersonBone> = Self::list_bones();
    let names: Vec<OgfBone> = bones
      .iter()
      .map(|bone| OgfBone {
        name: bone.name.clone(),
        parent: bone.parent.clone(),
        obb: OgfSkeletonFixture::EMPTY_OBB,
      })
      .collect();
    let records: Vec<OgfBoneIkData> = bones.iter().map(Self::render_record).collect();

    Arc::new(AnimatedSkeleton::new(&names, &records, Vec::new()).expect("a person"))
  }

  fn list_bones() -> Vec<PersonBone> {
    let bone = |name: &str, parent: &str, [position, center, half_extents]: [[f32; 3]; 3], mass: f32| PersonBone {
      name: String::from(name),
      parent: String::from(parent),
      position: Vector3d::from(Vec3::from(position)),
      center: Vector3d::from(Vec3::from(center)),
      half_extents: Vector3d::from(Vec3::from(half_extents)),
      mass,
    };
    let mut bones: Vec<PersonBone> = vec![
      bone("pelvis", "", [[0.0, 0.98, 0.0], [0.0; 3], [0.16, 0.11, 0.1]], 14.0),
      bone(
        "spine",
        "pelvis",
        [[0.0, 0.15, 0.0], [0.0, 0.2, 0.0], [0.18, 0.2, 0.12]],
        28.0,
      ),
      bone(
        "head",
        "spine",
        [[0.0, 0.46, 0.0], [0.0, 0.08, 0.0], [0.09, 0.12, 0.1]],
        6.0,
      ),
    ];

    for (side, x) in [("l", -1.0), ("r", 1.0)] {
      let limb = |name: &str| format!("{side}_{name}");

      bones.extend([
        bone(
          &limb("upperarm"),
          "spine",
          [[0.24 * x, 0.38, 0.0], [0.0, -0.14, 0.0], [0.05, 0.14, 0.05]],
          2.5,
        ),
        bone(
          &limb("forearm"),
          &limb("upperarm"),
          [[0.0, -0.3, 0.0], [0.0, -0.2, 0.0], [0.04, 0.19, 0.04]],
          2.5,
        ),
        bone(
          &limb("thigh"),
          "pelvis",
          [[0.1 * x, -0.08, 0.0], [0.0, -0.2, 0.0], [0.07, 0.2, 0.07]],
          7.0,
        ),
        bone(
          &limb("calf"),
          &limb("thigh"),
          [[0.0, -0.42, 0.0], [0.0, -0.23, 0.0], [0.05, 0.23, 0.06]],
          4.0,
        ),
      ]);
    }

    bones
  }

  fn render_record(bone: &PersonBone) -> OgfBoneIkData {
    let mut record: OgfBoneIkData = OgfSkeletonFixture::render_bind(Vector3d::ZERO, bone.position);

    record.shape = SkeletonBoneShape {
      kind: SkeletonBoneShapeKind::Box,
      obb: Obb {
        rotation: [
          Vector3d::new(1.0, 0.0, 0.0),
          Vector3d::new(0.0, 1.0, 0.0),
          Vector3d::new(0.0, 0.0, 1.0),
        ],
        center: bone.center,
        half_extents: bone.half_extents,
      },
      ..record.shape
    };
    record.joint.kind = SkeletonJointKind::Joint;
    record.joint.limits = record.joint.limits.map(|limit| SkeletonJointLimit {
      min: -Self::BEND,
      max: Self::BEND,
      ..limit
    });
    record.mass = bone.mass;

    record
  }
}
