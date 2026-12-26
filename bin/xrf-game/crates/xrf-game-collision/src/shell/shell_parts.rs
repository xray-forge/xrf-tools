use xrf_math::Aabb;
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::ObstaclePart;
use xrf_visual::{AnimatedSkeleton, VisualTransform};

/// Shell of a visual as X-Ray builds it for a physics object: bone shapes in the bind pose
/// (`CPhysicsShell::build_FromKinematics`), or a box around a rigid visual (`P_build_SimpleShell`).
pub struct ShellParts;

impl ShellParts {
  /// Returns the box, sphere and cylinder shapes of `skeleton`'s bones in its bind pose, in engine-space model terms.
  ///
  /// Leaves out bones marked `sfNoPhysics`, parts without size, and boxes whose bone turns them out of shape.
  pub fn of_skeleton(skeleton: &AnimatedSkeleton) -> Vec<ObstaclePart> {
    let binds: Vec<Mat4> = Self::find_binds(skeleton);

    skeleton
      .get_records()
      .iter()
      .zip(&binds)
      .filter_map(|(record, bind)| ObstaclePart::of_bone(&record.shape, bind))
      .collect()
  }

  /// Returns the box of `bounds` for a rigid visual, each half extent at least [`ObstaclePart::LEAST_HALF`].
  pub fn of_bounds(bounds: &Aabb) -> ObstaclePart {
    let min: Vec3 = Vec3::from(bounds.min);
    let max: Vec3 = Vec3::from(bounds.max);

    ObstaclePart::Box {
      center: (min + max) / 2.0,
      rotation: Quat::IDENTITY,
      half_extents: ((max - min) / 2.0).max(Vec3::splat(ObstaclePart::LEAST_HALF)),
    }
  }

  /// Returns the bind transform of every bone in engine-space model terms, from the skeleton posed by no clip.
  fn find_binds(skeleton: &AnimatedSkeleton) -> Vec<Mat4> {
    skeleton
      .pose_partitions(|_| None)
      .as_chunks::<{ VisualTransform::FLOATS }>()
      .0
      .iter()
      .map(|bone| Mat4::from_cols_array(&VisualTransform::from_floats(bone).mirrored().to_matrix()))
      .collect()
  }
}
