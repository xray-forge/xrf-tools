use crate::hit::hit_stage::HitStage;
use crate::hit::hit_step::HitStep;

/// Power of a hit on its way through the stages, with the steps it took.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HitPower {
  /// Power left now.
  pub(crate) left: f32,
  /// Stages that changed it, in order.
  pub(crate) steps: Vec<HitStep>,
}

impl HitPower {
  /// Creates the power of a hit that no stage has changed.
  pub(crate) const fn new(power: f32) -> Self {
    Self {
      left: power,
      steps: Vec::new(),
    }
  }

  /// Leaves `power` after the stage that `get_stage` returns. A stage that changes nothing takes no step.
  pub(crate) fn pass(&mut self, power: f32, get_stage: impl FnOnce() -> HitStage) {
    if power == self.left {
      return;
    }

    self.left = power;
    self.steps.push(HitStep {
      stage: get_stage(),
      power,
    });
  }
}
