use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_visual::{AnimatedSkeleton, VisualTransform};

use crate::hit_box::body_ray::BodyRay;
use crate::hit_box::hit_box::HitBox;
use crate::pose::pose_sampler::PoseSampler;
use crate::ragdoll::body_ragdoll::BodyRagdoll;

/// One visual's body, shared by every creature wearing it: the skeleton that poses it, the shapes on it a shot can
/// strike (`CCF_Skeleton`) and the ragdoll it falls as (`CPhysicsShell`), all built from the visual's bone records.
pub struct BodyModel {
  skeleton: Arc<AnimatedSkeleton>,
  boxes: Vec<HitBox>,
  /// The body it falls as, or why its bones make none.
  ragdoll: Result<BodyRagdoll, String>,
  /// How far from the creature's place its shapes reach in the bind pose, in metres.
  reach: f32,
}

impl BodyModel {
  /// The resource kind a saved body finds its model again by, keyed by the visual.
  pub const KIND: &'static str = "body_model";

  /// The body of `skeleton`: the shapes its bone records give, by bone, one without a shape or marked not pickable
  /// carrying none, as `CCF_Skeleton::BuildState` leaves it out, and its ragdoll.
  pub fn new(skeleton: Arc<AnimatedSkeleton>) -> Self {
    let boxes: Vec<HitBox> = skeleton
      .get_records()
      .iter()
      .enumerate()
      .filter(|(_, record)| Self::is_pickable(&record.shape))
      .map(|(bone, record)| HitBox {
        bone,
        shape: record.shape.clone(),
        material: record.game_material.clone(),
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

  /// The body it falls as.
  ///
  /// # Errors
  ///
  /// Returns why its bones make none.
  pub fn get_ragdoll(&self) -> Result<&BodyRagdoll, &str> {
    self.ragdoll.as_ref().map_err(String::as_str)
  }

  /// The part of the ragdoll the bone of `name` is of; `None` for a bone it lacks or a skeleton making no ragdoll.
  pub fn find_part(&self, name: &str) -> Option<usize> {
    Some(self.ragdoll.as_ref().ok()?.get_part(self.skeleton.find_bone(name)?))
  }

  /// Seconds the motion of `name` plays for at rate 1; `None` for one it lacks.
  pub fn find_motion_length(&self, name: &str) -> Option<f32> {
    self
      .skeleton
      .find_clip_info(name)
      .map(|clip| clip.length / clip.speed.max(f32::EPSILON))
  }

  /// The ini text the skeleton's visual carries (`LL_UserData`), which names a creature's immunities and bone
  /// protection; `None` for a visual carrying none.
  pub fn get_user_data(&self) -> Option<&str> {
    self.skeleton.get_user_data()
  }

  /// The name of skeleton bone `bone`, which a hit names the bone it struck by; `None` past its bones.
  pub fn get_bone_name(&self, bone: usize) -> Option<&str> {
    self.skeleton.get_bone_name(bone)
  }

  /// How far from the creature's place its shapes reach in the bind pose, in metres: the broad test a ray passes before
  /// the skeleton is posed, as `CCF_Skeleton` tests its bounding sphere first.
  pub fn get_reach(&self) -> f32 {
    self.reach
  }

  /// Every bone in engine-space world terms, by bone index: the skeleton posed by `sampler` and stood where the
  /// creature's place (engine-space `position` and spawn angles `direction`) puts it.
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

  /// `CCF_Skeleton::_RayQuery` over the boxes stood on `bones` (as [`Self::pose`] gives them): each box `ray` meets
  /// nearer than its range, by its index in [`Self::get_boxes`], with the distance along the ray, in box order.
  pub fn cast_ray(&self, bones: &[Mat4], ray: BodyRay) -> Vec<(usize, f32)> {
    self
      .boxes
      .iter()
      .enumerate()
      .filter_map(|(index, hit_box)| Some((index, hit_box.cast_ray(bones.get(hit_box.bone)?, ray)?)))
      .collect()
  }

  /// Whether a shot can strike `shape`: it has one, and is not marked `sfNoPickable`.
  fn is_pickable(shape: &SkeletonBoneShape) -> bool {
    shape.kind != SkeletonBoneShapeKind::None && shape.flags & SkeletonBoneShape::NO_PICKABLE_FLAG == 0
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
