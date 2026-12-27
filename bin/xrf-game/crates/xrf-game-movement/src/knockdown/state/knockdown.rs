use xrf_game_serialization::StateSerialize;
use xrf_physics::RigidBodyState;

use crate::knockdown::state::fallen_part::FallenPart;
use crate::knockdown::state::knockdown_stage::KnockdownStage;

/// Body of a creature off its feet: the parts of its ragdoll and its stage.
///
/// The living lose the row once they stand or go offline. The dead keep it, offline too.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct Knockdown {
  /// Parts in the order of the body's ragdoll.
  #[state(required)]
  pub(crate) parts: Vec<FallenPart>,
  #[state(required)]
  pub(crate) stage: KnockdownStage,
  /// Whether a blast threw the body again while it was down, which the living take once before they get up.
  pub(crate) is_rethrown: bool,
}

impl Knockdown {
  pub fn get_stage(&self) -> &KnockdownStage {
    &self.stage
  }

  /// Returns the parts of the ragdoll as the last step left them.
  pub fn list_parts(&self) -> Vec<RigidBodyState> {
    self.parts.iter().map(|part| part.to_state()).collect()
  }

  pub fn is_falling(&self) -> bool {
    matches!(self.stage, KnockdownStage::Falling(_))
  }

  /// Returns whether the body gets up, and so is an obstacle to others again.
  pub fn is_rising(&self) -> bool {
    matches!(self.stage, KnockdownStage::Rising(_))
  }
}
