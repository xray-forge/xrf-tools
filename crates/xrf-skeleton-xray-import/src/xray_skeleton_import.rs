use xray_ogf::{OgfBone, OgfBoneIkData, OgfJointIkData};
use xray_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Affine3d;
use xrf_skeleton::{Bone, BoneJoint, HitShape, JointLimit, Skeleton};

/// Reads the skeleton of an X-Ray visual.
pub struct XraySkeletonImport;

impl XraySkeletonImport {
  /// Reads `bones`, with one of `binds` for each.
  ///
  /// # Errors
  ///
  /// Returns an error when the number of `binds` differs from the number of `bones`.
  pub fn read(bones: &[OgfBone], binds: &[OgfBoneIkData]) -> XrfResult<Skeleton> {
    if binds.len() != bones.len() {
      return Err(XrfError::invalid(format!(
        "A skeleton of {} bones carries {} bind records",
        bones.len(),
        binds.len()
      )));
    }

    Ok(Skeleton {
      bones: bones
        .iter()
        .zip(binds)
        .zip(Self::resolve_parents(bones))
        .map(|((bone, bind), parent)| Bone {
          name: bone.name.clone(),
          parent,
          bind: Affine3d::from_xyz_inverse(&bind.bind_rotation).with_translation(bind.bind_position),
          surface: bind.game_material.clone(),
          shape: Self::read_shape(&bind.shape),
          ignores_rays: bind.shape.flags & SkeletonBoneShape::NO_PICKABLE_FLAG != 0,
          ignores_physics: bind.shape.flags & SkeletonBoneShape::NO_PHYSICS_FLAG != 0,
          mass: bind.mass,
          joint: Self::read_joint(&bind.joint),
        })
        .collect(),
    })
  }

  /// Returns the parent index of each bone, or `None` for a root or an unknown parent name.
  ///
  /// The engine lowers both names as it reads them (`SkeletonCustom.cpp`), so their case does not matter.
  pub fn resolve_parents(bones: &[OgfBone]) -> Vec<Option<usize>> {
    bones
      .iter()
      .map(|bone| {
        if bone.parent.is_empty() {
          return None;
        }

        bones.iter().position(|it| it.name.eq_ignore_ascii_case(&bone.parent))
      })
      .collect()
  }

  /// Reads a shape. A record of a kind the engine does not name has none, as nothing there meets it.
  fn read_shape(shape: &SkeletonBoneShape) -> Option<HitShape> {
    match shape.kind {
      SkeletonBoneShapeKind::Box => Some(HitShape::Box(shape.obb)),
      SkeletonBoneShapeKind::Sphere => Some(HitShape::Sphere(shape.sphere)),
      SkeletonBoneShapeKind::Cylinder => Some(HitShape::Cylinder(shape.cylinder)),
      SkeletonBoneShapeKind::None | SkeletonBoneShapeKind::Unknown(_) => None,
    }
  }

  /// Reads a joint by the limits that the engine takes for its kind (`BuildJoint`, `PHShellBuildJoint.h`): cloth takes
  /// none, a wheel the first, and a slider the first for its way and the second for its turn. The rest of a record of a
  /// kind the engine does not name is whatever was in memory, so its bone is welded.
  fn read_joint(joint: &OgfJointIkData) -> Option<BoneJoint> {
    let [first, second, third] = joint.limits.each_ref().map(Self::read_limit);

    match joint.kind {
      SkeletonJointKind::Rigid | SkeletonJointKind::Unknown(_) => None,
      SkeletonJointKind::Joint => Some(BoneJoint {
        limits: [first, second, third],
      }),
      SkeletonJointKind::Wheel => Some(BoneJoint::new_wheel(first)),
      SkeletonJointKind::Slider => Some(BoneJoint::new_slider(second)),
      SkeletonJointKind::Cloth | SkeletonJointKind::None => Some(BoneJoint::FREE),
    }
  }

  /// Reads a limit, which a visual stores negated, with the ends swapped. One with the greatest first, or that is no
  /// number, locks its axis.
  fn read_limit(limit: &SkeletonJointLimit) -> JointLimit {
    let read: JointLimit = JointLimit {
      minimum: -limit.max,
      maximum: -limit.min,
    };

    if read.minimum <= read.maximum {
      read
    } else {
      JointLimit::LOCKED
    }
  }
}
