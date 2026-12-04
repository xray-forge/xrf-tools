use std::sync::Arc;
use std::time::Duration;

use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_ogf::OgfBoneIkData;
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_visual::{AnimatedSkeleton, AnimationClip, VisualTransform};

use crate::hit::hit_box::HitBox;
use crate::motion::creature_motion::CreatureMotion;

/// The shapes of a creature's skeleton a shot can strike and the skeleton that poses them: `CCF_Skeleton` sampled on
/// demand at the motion the loop recorded, rather than every frame.
pub struct CreatureHitBoxes {
  skeleton: Arc<AnimatedSkeleton>,
  boxes: Vec<HitBox>,
}

impl CreatureHitBoxes {
  /// The shapes of `skeleton` its bone records give, by bone; a bone without a shape or marked not pickable carries
  /// none, as `CCF_Skeleton::BuildState` leaves it out.
  pub fn new(skeleton: Arc<AnimatedSkeleton>, records: &[OgfBoneIkData]) -> Self {
    let boxes: Vec<HitBox> = records
      .iter()
      .take(skeleton.count_bones())
      .enumerate()
      .filter(|(_, record)| Self::is_pickable(&record.shape))
      .map(|(bone, record)| HitBox {
        bone,
        shape: record.shape.clone(),
        material: record.game_material.clone(),
      })
      .collect();

    Self { skeleton, boxes }
  }

  pub fn get_boxes(&self) -> &[HitBox] {
    &self.boxes
  }

  /// Each box's bone in engine-space world terms, in the order of [`Self::get_boxes`]: the skeleton posed by `motion`
  /// at the tick of `clock`, one clip a partition, and stood where the creature's `place` (engine-space position and
  /// spawn angles) puts it. A motion the skeleton lacks leaves its bones at their binds.
  pub fn pose(
    &self,
    motion: &CreatureMotion,
    clock: (u64, Duration),
    (position, direction): (Vec3, Vec3),
  ) -> Vec<Mat4> {
    let played: f32 = motion.get_played(clock);
    let clips: Vec<(AnimationClip, f32)> = motion
      .kind
      .get_motions(motion.cycle)
      .iter()
      .filter_map(|name| self.skeleton.find_clip(name))
      .map(|clip| {
        let time: f32 = played * clip.get_speed();

        (clip, time)
      })
      .collect();
    let bones: Vec<f32> = self.skeleton.pose_clips(&clips);
    let place: Mat4 = Self::convert_to_engine(&VisualTransform::of_spawn(
      &Vector3d::from(position),
      &Vector3d::from(direction),
    ));

    self
      .boxes
      .iter()
      .map(|hit_box| {
        let floats: &[f32] =
          &bones[hit_box.bone * VisualTransform::FLOATS..(hit_box.bone + 1) * VisualTransform::FLOATS];
        let bone: VisualTransform =
          VisualTransform::from_floats(floats.try_into().expect("expect a bone to take its transform's floats"));

        place * Self::convert_to_engine(&bone)
      })
      .collect()
  }

  /// Whether a shot can strike `shape`: it has one, and is not marked `sfNoPickable`.
  fn is_pickable(shape: &SkeletonBoneShape) -> bool {
    shape.kind != SkeletonBoneShapeKind::None && shape.flags & SkeletonBoneShape::NO_PICKABLE_FLAG == 0
  }

  /// A renderer-space transform as an engine-space matrix.
  fn convert_to_engine(transform: &VisualTransform) -> Mat4 {
    Mat4::from_cols_array(&transform.mirrored().to_matrix())
  }
}
