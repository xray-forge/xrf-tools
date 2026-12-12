use xrf_game_objects::ObjectId;

/// Stamina taken from a creature on `m_fDeltaPower`: a hit's power by the condition's `power_hit_part`, or, below 0, what
/// a medicine gave (`ChangePower`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaminaLoss {
  pub creature: ObjectId,
  pub amount: f32,
}
