use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_blend::AnimationBlend;
use crate::animation::animation_blend_state::AnimationBlendState;
use crate::animation::animation_clip::AnimationClip;
use crate::animation::bone_key::BoneKey;

/// Motions playing on one skinned object, blended per partition as X-Ray's animated kinematics blend cycles.
///
/// On each partition the newest motion blends in while those it replaced blend out.
#[derive(Clone, Debug, Default)]
pub struct AnimationMixer {
  blends: Vec<AnimationBlend>,
  /// Whether the root bones stay at the model's origin.
  is_root_locked: bool,
}

impl AnimationMixer {
  /// Highest number of blends per partition of a clip, `MAX_BLENDED`; starting a clip drops the oldest beyond it.
  pub const MAX_BLENDS: usize = 16;

  /// Plays `clip` as a cycle on each of its partitions at `rate` times its own speed, as a mixing `PlayCycle` does.
  ///
  /// Other motions there fall off at the clip's falloff. If the clip already plays there and has not been replaced,
  /// only its rate changes.
  pub fn play(&mut self, clip: &AnimationClip, rate: f32) {
    let speed: f32 = clip.get_speed() * rate;

    for partition in clip.get_partitions() {
      let current: Option<&mut AnimationBlend> = self.blends.iter_mut().find(|blend| {
        blend.partition == *partition && blend.state == AnimationBlendState::Accrue && blend.clip.is_same(clip)
      });

      if let Some(current) = current {
        current.speed = speed;

        continue;
      }

      self.mix_in(clip, *partition, speed);
    }

    self.drop_oldest(clip);
  }

  /// Plays `clip` from its start at `rate` times its own speed, blending over whatever plays on its partitions, itself
  /// included.
  pub fn restart(&mut self, clip: &AnimationClip, rate: f32) {
    let speed: f32 = clip.get_speed() * rate;

    for partition in clip.get_partitions() {
      self.mix_in(clip, *partition, speed);
    }

    self.drop_oldest(clip);
  }

  /// Starts `clip` on `partition` and makes every other motion there fall off.
  fn mix_in(&mut self, clip: &AnimationClip, partition: Option<u16>, speed: f32) {
    for blend in self.blends.iter_mut().filter(|blend| blend.partition == partition) {
      blend.fade(clip.get_falloff());
    }

    self.blends.push(AnimationBlend::new(clip, partition, speed));
  }

  /// Drops the oldest blends beyond [`Self::MAX_BLENDS`] for each partition of `clip`.
  fn drop_oldest(&mut self, clip: &AnimationClip) {
    while self.blends.len() > Self::MAX_BLENDS * clip.get_partitions().len().max(1) {
      self.blends.remove(0);
    }
  }

  /// Advances every blend by `step` seconds and drops those that have faded out.
  pub fn advance(&mut self, step: f32) {
    self.blends.retain_mut(|blend| !blend.advance(step));
  }

  /// Returns every blend, oldest first.
  #[cfg(test)]
  pub(crate) fn list_blends(&self) -> &[AnimationBlend] {
    &self.blends
  }

  /// Returns whether nothing plays.
  pub fn is_empty(&self) -> bool {
    self.blends.is_empty()
  }

  /// Sets whether the root bones stay at the model's origin, as a hud item's root callback keeps them.
  pub fn set_root_locked(&mut self, is_locked: bool) {
    self.is_root_locked = is_locked;
  }

  /// Returns the pose of `skeleton` mixed by the weights of the blends; a bone no blend drives keeps its bind.
  pub fn pose(&self, skeleton: &AnimatedSkeleton) -> Vec<f32> {
    let mut keys: Vec<(BoneKey, f32)> = Vec::with_capacity(self.blends.len());
    let locals: Vec<Option<BoneKey>> = (0..skeleton.count_bones())
      .map(|bone| {
        if self.is_root_locked && skeleton.is_root(bone) {
          return Some(BoneKey::IDENTITY);
        }

        let partition: Option<u16> = skeleton.get_partition(bone);

        keys.clear();
        keys.extend(
          self
            .blends
            .iter()
            .filter(|blend| blend.covers(partition))
            .filter_map(|blend| Some((blend.clip.sample(bone, blend.time)?, blend.amount))),
        );

        BoneKey::mix(&mut keys)
      })
      .collect();

    skeleton.compose(&locals)
  }
}
