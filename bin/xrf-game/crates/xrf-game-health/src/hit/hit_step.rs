use crate::hit::hit_stage::HitStage;

/// Stage that changed the power of a hit, and the power it left.
#[derive(Clone, Debug, PartialEq)]
pub struct HitStep {
  pub stage: HitStage,
  pub power: f32,
}
