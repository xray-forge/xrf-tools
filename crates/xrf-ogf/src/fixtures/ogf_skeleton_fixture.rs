use std::array::from_fn;

use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_skeleton::fixtures::SkeletonMotionFixture;
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};

use crate::{OgfBone, OgfBoneIkData, OgfJointIkData};

/// The bones [`SkeletonMotionFixture`] moves: a tree in which the children of bone `n` are `2n + 1` and `2n + 2`, each
/// standing a tenth of a metre above its parent.
#[derive(Clone, Copy)]
pub struct OgfSkeletonFixture {
  pub bones: usize,
}

impl OgfSkeletonFixture {
  /// A box of no size, for a bone whose shape nothing reads.
  pub const EMPTY_OBB: Obb = Obb {
    rotation: [Vector3d::ZERO; 3],
    center: Vector3d::ZERO,
    half_extents: Vector3d::ZERO,
  };

  pub fn render_bones(&self) -> Vec<OgfBone> {
    (0..self.bones)
      .map(|bone| OgfBone {
        name: SkeletonMotionFixture::render_bone_name(bone),
        parent: bone.checked_sub(1).map_or_else(String::new, |before| {
          SkeletonMotionFixture::render_bone_name(before / 2)
        }),
        obb: Self::EMPTY_OBB,
      })
      .collect()
  }

  pub fn render_binds(&self) -> Vec<OgfBoneIkData> {
    (0..self.bones)
      .map(|bone| Self::render_bind(Vector3d::new(0.1 * bone as f32, 0.0, 0.0), Vector3d::new(0.0, 0.1, 0.0)))
      .collect()
  }

  /// A bind record carrying nothing but the transform a pose is composed from.
  pub fn render_bind(rotation: Vector3d, position: Vector3d) -> OgfBoneIkData {
    OgfBoneIkData {
      version: 1,
      game_material: String::from("default"),
      shape: SkeletonBoneShape {
        kind: SkeletonBoneShapeKind::None,
        flags: 0,
        obb: Self::EMPTY_OBB,
        sphere: Sphere {
          center: Vector3d::ZERO,
          radius: 0.0,
        },
        cylinder: Cylinder {
          center: Vector3d::ZERO,
          direction: Vector3d::ZERO,
          height: 0.0,
          radius: 0.0,
        },
      },
      joint: OgfJointIkData {
        kind: SkeletonJointKind::None,
        limits: from_fn(|_| SkeletonJointLimit {
          min: 0.0,
          max: 0.0,
          spring_factor: 0.0,
          damping_factor: 0.0,
        }),
        spring_factor: 0.0,
        damping_factor: 0.0,
        ik_flags: 0,
        break_force: 0.0,
        break_torque: 0.0,
        friction: Some(0.0),
      },
      bind_rotation: rotation,
      bind_position: position,
      mass: 0.0,
      center_of_mass: Vector3d::ZERO,
    }
  }
}
