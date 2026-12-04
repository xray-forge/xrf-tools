use crate::animation::animation_blend_state::AnimationBlendState;
use crate::animation::animation_clip::AnimationClip;

/// One motion playing on one partition, X-Ray's `CBlend`: where it is in its motion, how fast it plays, and its weight
/// and where that is heading.
#[derive(Clone, Debug)]
pub(crate) struct AnimationBlend {
  pub(crate) clip: AnimationClip,
  pub(crate) partition: Option<u16>,
  /// Seconds into its motion.
  pub(crate) time: f32,
  /// Seconds of motion a second plays.
  pub(crate) speed: f32,
  /// Its weight, from nothing to full.
  pub(crate) amount: f32,
  /// How fast it falls once falling, a share of full weight a second.
  pub(crate) falloff: f32,
  pub(crate) state: AnimationBlendState,
}

impl AnimationBlend {
  /// The weight a mixed-in blend starts at, `EPS_S`, so a motion playing alone shows whole at once.
  const START_AMOUNT: f32 = 0.000_000_1;

  /// `clip` starting on `partition` at `speed`, mixed in from nothing.
  pub(crate) fn new(clip: &AnimationClip, partition: Option<u16>, speed: f32) -> Self {
    Self {
      clip: clip.clone(),
      partition,
      time: 0.0,
      speed,
      amount: Self::START_AMOUNT,
      falloff: 0.0,
      state: AnimationBlendState::Accrue,
    }
  }

  /// Plays it on by `step` seconds, `CBlend::update`: its motion moves on at its speed, and its weight rises by its
  /// motion's accrue or falls by its falloff. Returns whether it has fallen to nothing.
  pub(crate) fn advance(&mut self, step: f32) -> bool {
    self.time = self.clip.wrap(self.time + step * self.speed);

    match self.state {
      AnimationBlendState::Accrue => {
        self.amount = (self.amount + step * self.clip.get_accrue()).clamp(0.0, 1.0);

        false
      }
      AnimationBlendState::Falloff => {
        self.amount -= step * self.falloff;

        let is_gone: bool = self.amount <= 0.0;

        self.amount = self.amount.clamp(0.0, 1.0);

        is_gone
      }
    }
  }

  /// Starts it falling at `falloff`, `LL_FadeCycle`.
  pub(crate) fn fade(&mut self, falloff: f32) {
    self.state = AnimationBlendState::Falloff;
    self.falloff = falloff;
  }

  /// Whether it plays on partitions `partition` covers: a blend or bone without a partition shares every one.
  pub(crate) fn covers(&self, partition: Option<u16>) -> bool {
    match (self.partition, partition) {
      (Some(own), Some(other)) => own == other,
      _ => true,
    }
  }
}
