use xrf_math::Aabb;
use xrf_math::glam::{Mat4, Quat, Vec3};
use xrf_physics::ObstaclePart;
use xrf_visual::{AnimatedSkeleton, VisualTransform};

/// A visual's shell as X-Ray builds it for a physics object: the shapes of a kinematic visual's bones stood in its
/// bind pose (`CPhysicsShell::build_FromKinematics`), or a box around a rigid one (`P_build_SimpleShell`).
pub struct ShellParts;

impl ShellParts {
  /// The parts of `skeleton`'s bones in its bind pose, in engine-space model terms: each bone with a box, sphere or
  /// cylinder not marked `sfNoPhysics`. A part of no size, or a box whose bone turns it out of shape, is left out.
  pub fn of_skeleton(skeleton: &AnimatedSkeleton) -> Vec<ObstaclePart> {
    let binds: Vec<Mat4> = Self::find_binds(skeleton);

    skeleton
      .get_records()
      .iter()
      .zip(&binds)
      .filter_map(|(record, bind)| ObstaclePart::of_bone(&record.shape, bind))
      .collect()
  }

  /// The box `bounds` spans, as a rigid visual's shell is, each half at least [`ObstaclePart::LEAST_HALF`].
  pub fn of_bounds(bounds: &Aabb) -> ObstaclePart {
    let min: Vec3 = Vec3::from(bounds.min);
    let max: Vec3 = Vec3::from(bounds.max);

    ObstaclePart::Box {
      center: (min + max) / 2.0,
      rotation: Quat::IDENTITY,
      half_extents: ((max - min) / 2.0).max(Vec3::splat(ObstaclePart::LEAST_HALF)),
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
}
