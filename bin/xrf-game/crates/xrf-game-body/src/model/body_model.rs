use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_visual::{AnimatedSkeleton, VisualTransform};

use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;
use crate::pose::pose_sampler::PoseSampler;
use crate::ragdoll::body_ragdoll::BodyRagdoll;

/// Body of one visual, shared by every creature wearing it: the skeleton that poses it, the shapes a shot can strike
/// (`CCF_Skeleton`) and the ragdoll (`CPhysicsShell`). All are built from the bones of the visual.
pub struct BodyModel {
  skeleton: Arc<AnimatedSkeleton>,
  boxes: Vec<HitBox>,
  /// Ragdoll of the body, or the reason why its bones make none.
  ragdoll: Result<BodyRagdoll, String>,
  /// Greatest distance of the shapes from the creature's place in the bind pose, in metres.
  reach: f32,
}

impl BodyModel {
  /// Resource kind by which a saved body finds its model again. The key is the visual.
  pub const KIND: &'static str = "body_model";

  /// Creates the body of `skeleton`: its shapes by bone, and its ragdoll. A bone that has no shape or ignores rays has
  /// none, as X-Ray's `CCF_Skeleton::BuildState` leaves it out.
  pub fn new(skeleton: Arc<AnimatedSkeleton>) -> Self {
    let boxes: Vec<HitBox> = skeleton
      .get_bones()
      .iter()
      .enumerate()
      .filter(|(_, bone)| !bone.ignores_rays)
      .filter_map(|(index, bone)| {
        Some(HitBox {
          bone: index,
          shape: bone.shape.clone()?,
          material: bone.surface.clone(),
        })
      })
      .collect();
    let binds: Vec<Mat4> = PoseSampler::default().sample(&skeleton);
    let reach: f32 = boxes
      .iter()
      .map(|hit_box| {
        binds
          .get(hit_box.bone)
          .map_or(0.0, |bind| bind.w_axis.truncate().length())
          + hit_box.get_reach()
      })
      .fold(0.0, f32::max);

    Self {
      ragdoll: BodyRagdoll::new(&skeleton).map_err(|error| error.to_string()),
      skeleton,
      boxes,
      reach,
    }
  }

  pub fn get_boxes(&self) -> &[HitBox] {
    &self.boxes
  }

  /// Returns the ragdoll of the body.
  ///
  /// # Errors
  ///
  /// Returns the reason why its bones make none.
  pub fn get_ragdoll(&self) -> Result<&BodyRagdoll, &str> {
    self.ragdoll.as_ref().map_err(String::as_str)
  }

  /// Returns the ragdoll part of the bone named `name`, or `None` for an unknown bone or a skeleton without a ragdoll.
  pub fn find_part(&self, name: &str) -> Option<usize> {
    Some(self.ragdoll.as_ref().ok()?.get_part(self.skeleton.find_bone(name)?))
  }

  /// Returns the length of the motion named `name` at rate 1, in seconds, or `None` for an unknown motion.
  pub fn find_motion_length(&self, name: &str) -> Option<f32> {
    self
      .skeleton
      .find_clip_info(name)
      .map(|clip| clip.length / clip.speed.max(f32::EPSILON))
  }

  /// Returns the name of skeleton bone `bone`, by which a hit names it, or `None` past the last bone.
  pub fn get_bone_name(&self, bone: usize) -> Option<&str> {
    self.skeleton.get_bone_name(bone)
  }

  /// Returns the greatest distance of the shapes from the creature's place in the bind pose, in metres. A ray must pass
  /// this test before the skeleton is posed, as X-Ray's `CCF_Skeleton` tests its bounding sphere first.
  pub fn get_reach(&self) -> f32 {
    self.reach
  }

  /// Returns the world transform of every bone in engine space, by bone index, for the pose of `sampler` at the
  /// creature's `position` and spawn angles `direction`.
  pub fn pose(&self, sampler: &PoseSampler<'_>, position: Vec3, direction: Vec3) -> Vec<Mat4> {
    let place: Mat4 = PoseSampler::convert_to_engine(&VisualTransform::of_spawn(
      &Vector3d::from(position),
      &Vector3d::from(direction),
    ));

    sampler
      .sample(&self.skeleton)
      .into_iter()
      .map(|bone| place * bone)
      .collect()
  }

  /// Returns every box that `ray` meets within its range, in box order (`CCF_Skeleton::_RayQuery`). Each has its index
  /// in [`Self::get_boxes`] and the distance along the ray. `bones` come from [`Self::pose`].
  pub fn cast_ray(&self, bones: &[Mat4], ray: BodyRay) -> Vec<(usize, f32)> {
    self
      .boxes
      .iter()
      .enumerate()
      .filter_map(|(index, hit_box)| Some((index, hit_box.cast_ray(bones.get(hit_box.bone)?, ray)?)))
      .collect()
  }

  /// Returns the distance that a sphere of `radius` metres moves along `ray` before it touches the first of the boxes,
  /// and the normal of that face ([`HitBox::sweep_sphere`]). `bones` come from [`Self::pose`].
  pub fn sweep_sphere(&self, bones: &[Mat4], ray: BodyRay, radius: f32) -> Option<(f32, Vec3)> {
    self
      .boxes
      .iter()
      .filter_map(|hit_box| hit_box.sweep_sphere(bones.get(hit_box.bone)?, ray, radius))
      .min_by(|(distance, _), (other, _)| distance.total_cmp(other))
  }
}

impl Debug for BodyModel {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("BodyModel")
      .field("boxes", &self.boxes.len())
      .field("ragdoll", &self.ragdoll)
      .field("reach", &self.reach)
      .finish()
  }
}
