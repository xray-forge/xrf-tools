use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};

use crate::obstacle::obstacle_part::ObstaclePart;

impl ObstaclePart {
  /// Least half size of a part, in metres: a flat box or bound stands as a sheet this thick rather than nothing.
  pub const LEAST_HALF: f32 = 0.005;

  /// Most a bone's turned box may stretch or shrink an axis and still stand as that box.
  const SCALE_TOLERANCE: f32 = 1e-3;

  /// The part a bone's `shape` gives in the space its bone stands in at `bind`, as X-Ray's shells take their elements
  /// from bones; `None` for a bone without one or marked `sfNoPhysics`, one of no size, or a box its bone turns out of
  /// shape.
  pub fn of_bone(shape: &SkeletonBoneShape, bind: &Mat4) -> Option<Self> {
    if shape.flags & SkeletonBoneShape::NO_PHYSICS_FLAG != 0 {
      return None;
    }

    match shape.kind {
      SkeletonBoneShapeKind::Box => {
        let obb = &shape.obb;
        let [i, j, k] = obb.rotation.map(Vec3::from);
        let local: Mat4 = Mat4::from_cols(
          i.extend(0.0),
          j.extend(0.0),
          k.extend(0.0),
          Vec3::from(obb.center).extend(1.0),
        );
        let (scale, rotation, center): (Vec3, Quat, Vec3) = (*bind * local).to_scale_rotation_translation();

        (scale.abs().abs_diff_eq(Vec3::ONE, Self::SCALE_TOLERANCE) && rotation.is_normalized()).then(|| Self::Box {
          center,
          rotation,
          half_extents: Vec3::from(obb.half_extents).max(Vec3::splat(Self::LEAST_HALF)),
        })
      }
      SkeletonBoneShapeKind::Sphere => (shape.sphere.radius > 0.0).then(|| Self::Sphere {
        center: bind.transform_point3(Vec3::from(shape.sphere.center)),
        radius: shape.sphere.radius,
      }),
      SkeletonBoneShapeKind::Cylinder => {
        let cylinder = &shape.cylinder;
        let axis: Vec3 = bind
          .transform_vector3(Vec3::from(cylinder.direction))
          .normalize_or_zero();

        (axis != Vec3::ZERO && cylinder.height > 0.0 && cylinder.radius > 0.0).then(|| Self::Cylinder {
          center: bind.transform_point3(Vec3::from(cylinder.center)),
          rotation: Quat::from_rotation_arc(Vec3::Y, axis),
          half_height: cylinder.height / 2.0,
          radius: cylinder.radius,
        })
      }
      // `build_FromKinematics` builds no element for a bone of no other shape.
      SkeletonBoneShapeKind::None | SkeletonBoneShapeKind::Unknown(_) => None,
    }
  }
}
