use std::sync::Arc;
use std::time::Duration;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_visual::{AnimatedSkeleton, AnimationClip, VisualTransform};

use crate::hit::hit_box::HitBox;
use crate::motion::creature_motion::CreatureMotion;

/// The shapes of a creature's skeleton a shot can strike and the skeleton that poses them: `CCF_Skeleton` sampled on
/// demand at the motion the loop recorded, rather than every frame.
pub struct CreatureHitBoxes {
  skeleton: Arc<AnimatedSkeleton>,
  boxes: Vec<HitBox>,
  /// How far from the creature's place its shapes reach in the bind pose, in metres.
  reach: f32,
}

impl CreatureHitBoxes {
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
    let binds: Vec<Mat4> = Self::get_bones(&boxes, &skeleton.pose_clips(&[]));
    let reach: f32 = boxes
      .iter()
      .zip(&binds)
      .map(|(hit_box, bone)| bone.w_axis.truncate().length() + hit_box.get_reach())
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

  /// Each box's bone in engine-space world terms, in the order of [`Self::get_boxes`]: the skeleton posed by `motion`
  /// at the tick of `clock`, one clip a partition, and stood where the creature's `place` (engine-space position and
  /// spawn angles) puts it. A death motion the skeleton lacks gives way to its fallback; any other motion it lacks
  /// leaves its bones at their binds.
  pub fn pose(
    &self,
    motion: &CreatureMotion,
    clock: (u64, Duration),
    (position, direction): (Vec3, Vec3),
  ) -> Vec<Mat4> {
    let played: f32 = motion.get_played(clock);
    let clips: Vec<(AnimationClip, f32)> = motion
      .get_motions()
      .into_iter()
      .filter_map(|(name, fallback)| {
        self
          .skeleton
          .find_clip(name)
          .or_else(|| fallback.and_then(|fallback| self.skeleton.find_clip(fallback)))
      })
      .map(|clip| {
        let time: f32 = played * clip.get_speed();

        (clip, time)
      })
      .collect();
    let place: Mat4 = Self::convert_to_engine(&VisualTransform::of_spawn(
      &Vector3d::from(position),
      &Vector3d::from(direction),
    ));

    Self::get_bones(&self.boxes, &self.skeleton.pose_clips(&clips))
      .into_iter()
      .map(|bone| place * bone)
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

  /// Each of `boxes`' bones in engine-space model terms, from a pose's renderer-space `floats`.
  fn get_bones(boxes: &[HitBox], floats: &[f32]) -> Vec<Mat4> {
    boxes
      .iter()
      .map(|hit_box| {
        let floats: &[f32] =
          &floats[hit_box.bone * VisualTransform::FLOATS..(hit_box.bone + 1) * VisualTransform::FLOATS];
        let bone: VisualTransform =
          VisualTransform::from_floats(floats.try_into().expect("expect a bone to take its transform's floats"));

        Self::convert_to_engine(&bone)
      })
      .collect()
  }

  /// A renderer-space transform as an engine-space matrix.
  fn convert_to_engine(transform: &VisualTransform) -> Mat4 {
    Mat4::from_cols_array(&transform.mirrored().to_matrix())
  }
}
