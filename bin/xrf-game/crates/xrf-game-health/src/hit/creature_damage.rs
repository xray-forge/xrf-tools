use xrf_game_contract::Hit;

/// Effect of a hit on a creature.
///
/// The health lost (`m_fHealthLost`) and the stamina cost (`m_fDeltaPower`) are those of this hit. The wound is the
/// size it opened or added (`AddWound`), 0 for a creature already dead. The health is the creature's after the whole
/// step, which its last chance or a time without harm may have spared.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureDamage {
  pub hit: Hit,
  pub lost: f32,
  pub power_lost: f32,
  pub wound: f32,
  pub health: f32,
}
