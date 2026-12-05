/// What one hit does to its creature as `ConditionHit` weighs it: the health it takes (`m_fHealthLost`) and the size of
/// the wound it would open before the draw that widens or narrows it, none for a kind opening none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CreatureHarm {
  pub lost: f32,
  pub wound: f32,
}
