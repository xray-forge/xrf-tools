use crate::animation::animation_blend_state::AnimationBlendState;
use crate::animation::animation_clip::AnimationClip;

/// One motion playing on one partition, X-Ray's `CBlend`.
#[derive(Clone, Debug)]
pub(crate) struct AnimationBlend {
  pub(crate) clip: AnimationClip,
  pub(crate) partition: Option<u16>,
  /// Position in the motion, in seconds.
  pub(crate) time: f32,
  /// Seconds of motion played per second.
  pub(crate) speed: f32,
  /// Weight, in `[0, 1]`.
  pub(crate) amount: f32,
  /// Weight lost per second while falling off.
  pub(crate) falloff: f32,
  pub(crate) state: AnimationBlendState,
}

impl AnimationBlend {
  /// Starting weight of a new blend, `EPS_S`: above zero, so a motion playing alone shows in full at once.
  const START_AMOUNT: f32 = 0.000_000_1;

  /// Creates a blend of `clip` from its start, rising from almost no weight.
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

  /// Advances the motion and the weight by `step` seconds (`CBlend::update`) and returns whether the weight has fallen
  /// to zero.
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

  /// Starts the falloff, losing `falloff` of the weight per second (`LL_FadeCycle`).
  pub(crate) fn fade(&mut self, falloff: f32) {
    self.state = AnimationBlendState::Falloff;
    self.falloff = falloff;
  }

  /// Returns whether the blend plays on `partition`; a blend or bone without a partition matches every one.
  pub(crate) fn covers(&self, partition: Option<u16>) -> bool {
    match (self.partition, partition) {
      (Some(own), Some(other)) => own == other,
      _ => true,
    }
  }
}
