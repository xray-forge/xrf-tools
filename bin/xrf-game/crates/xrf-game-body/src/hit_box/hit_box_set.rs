use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_visual::{AnimatedSkeleton, VisualTransform};

use crate::hit_box::hit_box::HitBox;
use crate::pose::pose_sampler::PoseSampler;

/// The shapes of one visual's skeleton a shot can strike and the skeleton that poses them, a hitbox set: `CCF_Skeleton`
/// built from the visual's bone records, shared by every creature wearing it.
pub struct HitBoxSet {
  skeleton: Arc<AnimatedSkeleton>,
  boxes: Vec<HitBox>,
  /// How far from the creature's place its shapes reach in the bind pose, in metres.
  reach: f32,
}

impl HitBoxSet {
  /// The resource kind a saved body finds its set again by, keyed by the visual.
  pub const KIND: &'static str = "hit_boxes";

  /// The shapes of `skeleton` its bone records give, by bone; a bone without a shape or marked not pickable carries
  /// none, as `CCF_Skeleton::BuildState` leaves it out.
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

    Self { skeleton, boxes, reach }
  }

  pub fn get_boxes(&self) -> &[HitBox] {
    &self.boxes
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

  /// Each box's bone in engine-space world terms, in the order of [`Self::get_boxes`]: the skeleton posed by `sampler`
  /// and stood where the creature's `place` (engine-space position and spawn angles) puts it.
  pub fn pose(&self, sampler: &PoseSampler<'_>, (position, direction): (Vec3, Vec3)) -> Vec<Mat4> {
    let place: Mat4 = PoseSampler::convert_to_engine(&VisualTransform::of_spawn(
      &Vector3d::from(position),
      &Vector3d::from(direction),
    ));
    let bones: Vec<Mat4> = sampler.sample(&self.skeleton);

    self
      .boxes
      .iter()
      .map(|hit_box| bones.get(hit_box.bone).map_or(place, |bone| place * *bone))
      .collect()
  }

  /// `CCF_Skeleton::_RayQuery` over the boxes stood on `bones` (as [`Self::pose`] gives them): each box the ray from
  /// `start` heading unit `direction` meets nearer than `range`, by its index in [`Self::get_boxes`], with the
  /// distance along the ray, in box order.
  pub fn cast_ray(&self, bones: &[Mat4], ray: (Vec3, Vec3, f32)) -> Vec<(usize, f32)> {
    self
      .boxes
      .iter()
      .zip(bones)
      .enumerate()
      .filter_map(|(index, (hit_box, bone))| Some((index, hit_box.cast_ray(bone, ray)?)))
      .collect()
  }

  /// Whether a shot can strike `shape`: it has one, and is not marked `sfNoPickable`.
  fn is_pickable(shape: &SkeletonBoneShape) -> bool {
    shape.kind != SkeletonBoneShapeKind::None && shape.flags & SkeletonBoneShape::NO_PICKABLE_FLAG == 0
  }
}

impl Debug for HitBoxSet {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("HitBoxSet")
      .field("boxes", &self.boxes.len())
      .field("reach", &self.reach)
      .finish()
  }
}
