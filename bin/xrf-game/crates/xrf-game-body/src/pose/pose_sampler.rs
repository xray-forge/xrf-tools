use xrf_math::glam::Mat4;
use xrf_visual::{AnimatedSkeleton, AnimationClip, VisualTransform};

use crate::pose::pose_clip::PoseClip;

/// Pose of a skeleton at a recorded motion, sampled when needed instead of every frame. Hits and everything that must
/// agree with them pose through it.
///
/// Each clip is found by its name or its fallback, and is timed by the played time and its own speed, looped or held as
/// the clip says. The first clip that covers a bone's partition drives the bone, without blending. A bone without a
/// clip stays in its bind pose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoseSampler<'a> {
  pub clips: Vec<PoseClip<'a>>,
  /// Played time of the motion, in seconds at rate 1.
  pub played: f32,
}

impl PoseSampler<'_> {
  /// Returns the transform of every bone of `skeleton` in engine-space model terms, by bone index.
  pub fn sample(&self, skeleton: &AnimatedSkeleton) -> Vec<Mat4> {
    let clips: Vec<(AnimationClip, f32)> = self
      .clips
      .iter()
      .filter_map(|clip| {
        skeleton
          .find_clip(clip.name)
          .or_else(|| clip.fallback.and_then(|fallback| skeleton.find_clip(fallback)))
      })
      .map(|clip| {
        let time: f32 = clip.wrap(self.played * clip.get_speed());

        (clip, time)
      })
      .collect();
    let floats: Vec<f32> = skeleton.pose_partitions(|partition| {
      clips
        .iter()
        .find(|(clip, _)| clip.covers(partition))
        .map(|(clip, time)| (clip, *time))
    });

    floats
      .as_chunks::<{ VisualTransform::FLOATS }>()
      .0
      .iter()
      .map(|bone| Self::convert_to_engine(&VisualTransform::from_floats(bone)))
      .collect()
  }

  /// Converts a renderer-space transform to an engine-space matrix.
  pub fn convert_to_engine(transform: &VisualTransform) -> Mat4 {
    Mat4::from_cols_array(&transform.mirrored().to_matrix())
  }
}
