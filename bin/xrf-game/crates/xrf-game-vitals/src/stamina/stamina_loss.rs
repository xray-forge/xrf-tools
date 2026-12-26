use xrf_game_objects::ObjectId;

/// Stamina a hit took from a creature, its power by the condition's `stamina_share` (`m_fDeltaPower`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaminaLoss {
  pub creature: ObjectId,
  pub amount: f32,
}
