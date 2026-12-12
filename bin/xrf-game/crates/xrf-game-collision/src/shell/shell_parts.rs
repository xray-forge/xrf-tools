use xrf_math::Aabb;
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::ObstaclePart;
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_visual::{AnimatedSkeleton, VisualTransform};

/// A visual's shell as X-Ray builds it for a physics object: the shapes of a kinematic visual's bones stood in its
/// bind pose (`CPhysicsShell::build_FromKinematics`), or a box around a rigid one (`P_build_SimpleShell`).
pub struct ShellParts;

impl ShellParts {
  /// Least half size of a part, in metres: a flat box or bound stands as a sheet this thick rather than nothing.
  const LEAST_HALF: f32 = 0.005;

  /// Most a bone's turned box may stretch or shrink an axis and still stand as that box.
  const SCALE_TOLERANCE: f32 = 1e-3;

  /// The parts of `skeleton`'s bones in its bind pose, in engine-space model terms: each bone with a box, sphere or
  /// cylinder not marked `sfNoPhysics`. A part of no size, or a box whose bone turns it out of shape, is left out.
  pub fn of_skeleton(skeleton: &AnimatedSkeleton) -> Vec<ObstaclePart> {
    let binds: Vec<Mat4> = Self::find_binds(skeleton);

    skeleton
      .get_records()
      .iter()
      .zip(&binds)
      .filter(|(record, _)| record.shape.flags & SkeletonBoneShape::NO_PHYSICS_FLAG == 0)
      .filter_map(|(record, bind)| Self::create_part(&record.shape, bind))
      .collect()
  }

  /// The box `bounds` spans, as a rigid visual's shell is, each half at least [`Self::LEAST_HALF`].
  pub fn of_bounds(bounds: &Aabb) -> ObstaclePart {
    let min: Vec3 = Vec3::from(bounds.min);
    let max: Vec3 = Vec3::from(bounds.max);

    ObstaclePart::Box {
      center: (min + max) / 2.0,
      rotation: Quat::IDENTITY,
      half_extents: ((max - min) / 2.0).max(Vec3::splat(Self::LEAST_HALF)),
    }
  }

  /// Every bone's bind in engine-space model terms: the skeleton posed by no clip.
  fn find_binds(skeleton: &AnimatedSkeleton) -> Vec<Mat4> {
    skeleton
      .pose_partitions(|_| None)
      .as_chunks::<{ VisualTransform::FLOATS }>()
      .0
      .iter()
      .map(|bone| Mat4::from_cols_array(&VisualTransform::from_floats(bone).mirrored().to_matrix()))
      .collect()
  }

  /// The part `shape` gives stood on `bind`; `None` for a bone without one, or one of no size.
  fn create_part(shape: &SkeletonBoneShape, bind: &Mat4) -> Option<ObstaclePart> {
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

        (scale.abs().abs_diff_eq(Vec3::ONE, Self::SCALE_TOLERANCE) && rotation.is_normalized()).then(|| {
          ObstaclePart::Box {
            center,
            rotation,
            half_extents: Vec3::from(obb.half_extents).max(Vec3::splat(Self::LEAST_HALF)),
          }
        })
      }
      SkeletonBoneShapeKind::Sphere => (shape.sphere.radius > 0.0).then(|| ObstaclePart::Sphere {
        center: bind.transform_point3(Vec3::from(shape.sphere.center)),
        radius: shape.sphere.radius,
      }),
      SkeletonBoneShapeKind::Cylinder => {
        let cylinder = &shape.cylinder;
        let axis: Vec3 = bind
          .transform_vector3(Vec3::from(cylinder.direction))
          .normalize_or_zero();

        (axis != Vec3::ZERO && cylinder.height > 0.0 && cylinder.radius > 0.0).then(|| ObstaclePart::Cylinder {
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
