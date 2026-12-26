use xrf_game_objects::ObjectId;

/// Stamina that a hit took from a creature, the hit's power times the condition's `stamina_share` (`m_fDeltaPower`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaminaLoss {
  pub creature: ObjectId,
  pub amount: f32,
}
