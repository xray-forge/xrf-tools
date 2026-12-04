use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_blend::AnimationBlend;
use crate::animation::animation_blend_state::AnimationBlendState;
use crate::animation::animation_clip::AnimationClip;
use crate::animation::bone_key::BoneKey;

/// The motions one skinned object plays, as X-Ray's animated kinematics hold its cycles: per partition, the motion
/// playing now blending in over those it replaced as they blend out, every bone mixed from the blends on its partition.
#[derive(Clone, Debug, Default)]
pub struct AnimationMixer {
  blends: Vec<AnimationBlend>,
  /// Whether the skeleton's roots stand at the model's origin whatever the blends key there.
  is_root_locked: bool,
}

impl AnimationMixer {
  /// Blends one bone mixes at most, `MAX_BLENDED`; the oldest beyond it are dropped.
  pub const MAX_BLENDS: usize = 16;

  /// Plays `clip` as a cycle at `rate` times its own speed on each of its partitions, `PlayCycle` mixing in: whatever
  /// else plays there falls off by the clip's falloff while it blends in. Where it already plays and has not been
  /// replaced, only its rate changes.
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

  /// Plays `clip` from its start at `rate` times its own speed on each of its partitions, mixing in over whatever plays
  /// there, itself included: `PlayCycle` as a hud item plays each motion it starts, a shot after a shot.
  pub fn restart(&mut self, clip: &AnimationClip, rate: f32) {
    let speed: f32 = clip.get_speed() * rate;

    for partition in clip.get_partitions() {
      self.mix_in(clip, *partition, speed);
    }

    self.drop_oldest(clip);
  }

  /// Starts `clip` on `partition` at `speed`, whatever else plays there falling off by the clip's falloff.
  fn mix_in(&mut self, clip: &AnimationClip, partition: Option<u16>, speed: f32) {
    for blend in self.blends.iter_mut().filter(|blend| blend.partition == partition) {
      blend.fade(clip.get_falloff());
    }

    self.blends.push(AnimationBlend::new(clip, partition, speed));
  }

  /// Drops the oldest blends past what `clip`'s partitions may mix.
  fn drop_oldest(&mut self, clip: &AnimationClip) {
    while self.blends.len() > Self::MAX_BLENDS * clip.get_partitions().len().max(1) {
      self.blends.remove(0);
    }
  }

  /// Plays every blend on by `step` seconds, dropping those fallen to nothing.
  pub fn advance(&mut self, step: f32) {
    self.blends.retain_mut(|blend| !blend.advance(step));
  }

  /// Every blend playing, oldest first.
  #[cfg(test)]
  pub(crate) fn list_blends(&self) -> &[AnimationBlend] {
    &self.blends
  }

  /// Whether nothing plays.
  pub fn is_empty(&self) -> bool {
    self.blends.is_empty()
  }

  /// Holds the skeleton's roots at the model's origin from the next pose on, or lets the blends move them again: a hud
  /// item's root callback overwriting its root with the identity, so the item stands where it is hung.
  pub fn set_root_locked(&mut self, is_locked: bool) {
    self.is_root_locked = is_locked;
  }

  /// Every bone of `skeleton` where the blends on its partition stand it, mixed by their weights; a bone none drives
  /// stands at its bind, and a root at the origin while roots are locked.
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
