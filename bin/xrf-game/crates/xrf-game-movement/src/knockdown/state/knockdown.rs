use xrf_game_archive::Archived;
use xrf_physics::RigidBodyState;

use crate::knockdown::state::fallen_part::FallenPart;
use crate::knockdown::state::knockdown_stage::KnockdownStage;

/// A creature's body off its feet, a row only one knocked down or dead has: where each part of its ragdoll is and what
/// the body does. The living lose it once they stand or go offline; the dead keep it while they lie, offline too.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct Knockdown {
  /// The parts by the order of the body's ragdoll.
  #[archived(required)]
  pub(crate) parts: Vec<FallenPart>,
  #[archived(required)]
  pub(crate) stage: KnockdownStage,
  /// Whether a blast threw it again while it was down, which one living takes once before it gets up.
  pub(crate) is_rethrown: bool,
}

impl Knockdown {
  pub fn get_stage(&self) -> &KnockdownStage {
    &self.stage
  }

  /// Returns the parts of its ragdoll where the last step left them.
  pub fn list_parts(&self) -> Vec<RigidBodyState> {
    self.parts.iter().map(|part| part.to_state()).collect()
  }

  pub fn is_falling(&self) -> bool {
    matches!(self.stage, KnockdownStage::Falling(_))
  }

  /// Whether it gets up, standing as an obstacle to others again.
  pub fn is_rising(&self) -> bool {
    matches!(self.stage, KnockdownStage::Rising(_))
  }
}
