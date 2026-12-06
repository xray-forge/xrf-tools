use xrf_math::glam::Mat4;
use xrf_visual::{AnimatedSkeleton, AnimationClip, VisualTransform};

use crate::pose::pose_clip::PoseClip;

/// The game's rule for where a skeleton's bones stand at a recorded motion, sampled on demand rather than every frame:
/// each clip found by name or its fallback, timed by how far the motion has played at rate 1 times the clip's own
/// speed and wrapped as the clip loops or holds, the first clip covering a bone's partition driving it and no blend, as
/// a stalker's legs, torso and head play apart. A bone no clip drives stands at its bind. Hits and anything else that
/// must agree with them on every run pose through it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoseSampler<'a> {
  pub clips: Vec<PoseClip<'a>>,
  /// How far the motion has played, in seconds at rate 1.
  pub played: f32,
}

impl PoseSampler<'_> {
  /// Every bone of `skeleton` in engine-space model terms, by bone index.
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

  /// A renderer-space transform as an engine-space matrix.
  pub fn convert_to_engine(transform: &VisualTransform) -> Mat4 {
    Mat4::from_cols_array(&transform.mirrored().to_matrix())
  }
}
