use xrf_game_objects::ObjectId;

/// What one hit does to its creature as `ConditionHit` weighs it: the health it takes (`m_fHealthLost`), the stamina it
/// costs (`m_fDeltaPower`), the radiation it brings (`m_fDeltaRadiation`), the size of the wound it would open before the draw that widens or narrows it, none for a
/// kind opening none, and what it wears each outfit or helmet it met by.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CreatureHarm {
  pub lost: f32,
  pub power_lost: f32,
  pub radiation: f32,
  pub wound: f32,
  pub wear: Vec<(ObjectId, f32)>,
}
