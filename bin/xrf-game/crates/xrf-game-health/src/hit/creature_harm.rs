use xrf_game_objects::ObjectId;

/// Effect of one hit before it is applied, as X-Ray's `ConditionHit` weighs it: the health (`m_fHealthLost`), stamina
/// (`m_fDeltaPower`), radiation (`m_fDeltaRadiation`), wound and wear of the worn armour.
///
/// The wound size is the one before the random draw, 0 for a kind that opens none.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CreatureHarm {
  pub lost: f32,
  pub power_lost: f32,
  pub radiation: f32,
  pub wound: f32,
  pub wear: Vec<(ObjectId, f32)>,
}
